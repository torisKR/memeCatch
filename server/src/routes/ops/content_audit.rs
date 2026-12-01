//! Read-only publication audit over the same depth inputs used by public lists.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use axum::Json;
use axum::extract::State;
use axum::http::{StatusCode, header::CACHE_CONTROL};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, PgConnection, Row, postgres::PgRow};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use unicode_normalization::UnicodeNormalization;

use crate::AppState;
use crate::auth::CronAuthorized;
use crate::db::{DbIdentity, IdentityOptions};
use crate::oembed::target::is_youtube_id;
use crate::pages::content_depth::{
    DEPTH_COLUMNS, RowDepthInput, content_depth, has_two_sources, has_verified_video,
    is_listing_alias, merge_winner,
};
use crate::routes::public::localized::{TRANSLATION_COLUMNS, Translation};
use crate::routes::public::meme_delivery::normalize_source_url;

const PUBLIC: &str = "m.moderation_status in ('approved','limited')";
const CANDIDATE_COLUMNS: &str = "
    m.id::text as id, m.short_id, m.title, m.aliases, m.description as candidate_description,
    (select json_build_object('platform', c.platform, 'url', c.url, 'content_id', c.content_id)::text
       from public.meme_contents c
      where c.meme_id = m.id and c.is_representative and c.moderation_status = 'approved'
        and c.type in ('video', 'embed')
      order by c.id limit 1) as representative_video";

#[derive(Deserialize)]
struct Sensitive {
    short_id: String,
}

static SENSITIVE: LazyLock<HashSet<String>> = LazyLock::new(|| {
    serde_json::from_str::<Vec<Sensitive>>(include_str!(
        "../../../../data/editorial/2026-12-renewal/sensitive.json"
    ))
    .expect("valid renewal sensitivity decisions")
    .into_iter()
    .map(|row| row.short_id)
    .collect()
});

#[derive(Serialize)]
struct Audit<'a> {
    generated_at: String,
    video_audit_sha256: String,
    public_total: usize,
    memes: Vec<Meme>,
    duplicate_candidates: Vec<Duplicate<'a>>,
    localized: Vec<Localized>,
}

#[derive(Serialize)]
struct Meme {
    id: String,
    short_id: String,
    title: String,
    status: String,
    origin_kind: Option<String>,
    doc_class: String,
    safety_level: String,
    #[serde(rename = "G")]
    depth_passes: bool,
    #[serde(rename = "V")]
    has_video: bool,
    #[serde(rename = "S")]
    has_sources: bool,
    prose_chars: usize,
    score: u32,
    source_count: usize,
    published_at: Option<String>,
    content_reviewed_at: Option<String>,
    action: &'static str,
}

impl Meme {
    fn action(&self) -> &'static str {
        if self.origin_kind.as_deref() == Some("house_original") {
            "H"
        } else if merge_winner(&self.short_id).is_some() {
            "B5"
        } else if self.doc_class == "event" {
            "B3"
        } else if self.status == "limited" || SENSITIVE.contains(&self.short_id) {
            "B4"
        } else if !self.has_video {
            "B1"
        } else if !self.depth_passes || !self.has_sources {
            "B2"
        } else {
            "keep"
        }
    }
}

#[derive(Serialize)]
struct Localized {
    short_id: String,
    locale: String,
    prose_chars: usize,
    passes: bool,
}

#[derive(Serialize)]
struct Duplicate<'a> {
    a: &'a str,
    b: &'a str,
    rule: &'static str,
    score: f64,
}

struct Candidate {
    short_id: String,
    titles: Vec<Vec<char>>,
    grams: HashSet<[char; 3]>,
    video: Option<String>,
}

#[derive(Deserialize)]
struct Video {
    platform: Option<String>,
    url: Option<String>,
    content_id: Option<String>,
}

impl Video {
    fn youtube_id(self) -> Option<String> {
        self.url
            .as_deref()
            .and_then(normalize_source_url)
            .filter(|url| matches!(url.platform, "youtube" | "youtube_shorts"))
            .map(|url| url.external_id)
            .or_else(|| {
                let platform = self.platform?.to_ascii_lowercase();
                self.content_id.filter(|id| {
                    matches!(
                        platform.as_str(),
                        "youtube" | "youtube_shorts" | "youtube shorts"
                    ) && is_youtube_id(id)
                })
            })
    }
}

fn normalize_title(text: &str) -> Vec<char> {
    const SUFFIXES: [&str; 6] = ["챌린지", "밈", "명대사", "신드롬", "열풍", "현상"];
    let mut nesting = 0usize;
    let mut normalized = String::new();
    for ch in text.nfkc().flat_map(char::to_lowercase) {
        match ch {
            '(' | '[' | '{' | '【' | '「' => nesting += 1,
            ')' | ']' | '}' | '】' | '」' => nesting = nesting.saturating_sub(1),
            ch if nesting == 0 && ch.is_alphanumeric() => normalized.push(ch),
            _ => {}
        }
    }
    while let Some(prefix) = SUFFIXES
        .iter()
        .find_map(|suffix| normalized.strip_suffix(suffix))
    {
        normalized.truncate(prefix.len());
    }
    normalized.chars().collect()
}

fn similar_title(a: &[char], b: &[char]) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    short == long
        || (short.len() >= 5
            && 100 * short.len() >= 59 * long.len()
            && long.windows(short.len()).any(|window| window == short))
}

fn grams(text: &str) -> HashSet<[char; 3]> {
    let chars: Vec<_> = text.trim().chars().collect();
    chars
        .windows(3)
        .map(|chars| [chars[0], chars[1], chars[2]])
        .collect()
}

fn jaccard(a: &HashSet<[char; 3]>, b: &HashSet<[char; 3]>) -> Option<f64> {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if short.is_empty() || short.len() * 100 < long.len() * 55 {
        return None;
    }
    let common = short.intersection(long).count();
    let union = a.len() + b.len() - common;
    (common * 100 >= union * 55).then(|| common as f64 / union as f64)
}

impl Candidate {
    fn read(row: &PgRow) -> sqlx::Result<Self> {
        let title: String = row.try_get("title")?;
        let aliases: Vec<Option<String>> = row.try_get("aliases")?;
        let video: Option<String> = row.try_get("representative_video")?;
        let video = video.as_deref().map(decode::<Video>).transpose()?;
        let description: String = row.try_get("candidate_description")?;
        let mut titles: Vec<_> = std::iter::once(title)
            .chain(aliases.into_iter().flatten())
            .map(|title| normalize_title(&title))
            .filter(|title| !title.is_empty())
            .collect();
        titles.sort_unstable();
        titles.dedup();
        Ok(Self {
            short_id: row.try_get("short_id")?,
            titles,
            grams: grams(&description),
            video: video.and_then(Video::youtube_id),
        })
    }

    fn title_match(&self, other: &Self) -> bool {
        self.titles
            .iter()
            .any(|a| other.titles.iter().any(|b| similar_title(a, b)))
    }

    fn video_match(&self, other: &Self) -> bool {
        self.video.is_some() && self.video == other.video
    }
}

/// Candidate pairs that clear 0.55 Jaccard must share at least one token in
/// their prefixes when both sets use the same token order. Rarer grams first
/// keep the index small for repeated catalog prose.
fn similar_descriptions(candidates: &[Candidate]) -> BTreeMap<(usize, usize), f64> {
    let mut frequency = HashMap::<[char; 3], usize>::new();
    for candidate in candidates {
        for gram in &candidate.grams {
            *frequency.entry(*gram).or_default() += 1;
        }
    }
    let mut index = HashMap::<[char; 3], Vec<usize>>::new();
    let mut result = BTreeMap::new();
    let mut seen = HashSet::new();
    for (i, candidate) in candidates.iter().enumerate() {
        if candidate.grams.is_empty() {
            continue;
        }
        let mut sorted: Vec<_> = candidate.grams.iter().copied().collect();
        sorted.sort_unstable_by_key(|gram| (frequency[gram], *gram));
        let prefix = sorted.len() - (sorted.len() * 55).div_ceil(100) + 1;
        seen.clear();
        for gram in &sorted[..prefix] {
            let previous = index.entry(*gram).or_default();
            for &j in previous.iter() {
                if seen.insert(j)
                    && let Some(score) = jaccard(&candidate.grams, &candidates[j].grams)
                {
                    result.insert((j, i), score);
                }
            }
            previous.push(i);
        }
    }
    result
}

fn duplicates(candidates: &[Candidate]) -> Vec<Duplicate<'_>> {
    let mut jaccards = similar_descriptions(candidates);
    let mut result = Vec::new();
    for (i, a) in candidates.iter().enumerate() {
        for (j, b) in candidates.iter().enumerate().skip(i + 1) {
            let mut push = |rule, score| {
                result.push(Duplicate {
                    a: &a.short_id,
                    b: &b.short_id,
                    rule,
                    score,
                })
            };
            if a.title_match(b) {
                push("title", 1.0);
            }
            if let Some(score) = jaccards.remove(&(i, j)) {
                push("jaccard", score);
            }
            if a.video_match(b) {
                push("video", 1.0);
            }
        }
    }
    result
}

/// The editor uses the audit's candidate rules to warn about a prospective public row.
pub(crate) async fn possible_duplicates(
    tx: &mut PgConnection,
    id: &str,
) -> sqlx::Result<Vec<String>> {
    let sql =
        format!("select {CANDIDATE_COLUMNS} from public.memes m where {PUBLIC} or m.id = $1::uuid");
    let rows = sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .fetch_all(tx)
        .await?;
    let selected = rows
        .iter()
        .find(|row| row.get::<&str, _>("id").eq_ignore_ascii_case(id));
    let Some(target) = selected.map(Candidate::read).transpose()? else {
        return Ok(Vec::new());
    };
    let mut matches = Vec::new();
    for row in &rows {
        if row.try_get::<&str, _>("id")?.eq_ignore_ascii_case(id) {
            continue;
        }
        let candidate = Candidate::read(row)?;
        if !is_listing_alias(&candidate.short_id)
            && (target.title_match(&candidate)
                || target.video_match(&candidate)
                || jaccard(&target.grams, &candidate.grams).is_some())
        {
            matches.push(candidate.short_id);
        }
    }
    matches.sort_unstable();
    Ok(matches)
}

fn decode<T: serde::de::DeserializeOwned>(text: &str) -> sqlx::Result<T> {
    serde_json::from_str(text).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

async fn read(state: &AppState) -> sqlx::Result<Vec<PgRow>> {
    let sql = format!(
        "select {CANDIDATE_COLUMNS}, m.moderation_status::text as status,
            m.origin_kind, m.doc_class::text, m.safety_level::text, m.published_at::text,
            m.content_reviewed_at::text,
            floor(extract(epoch from m.updated_at) * 1000)::bigint as updated_ms,
            {DEPTH_COLUMNS}, {TRANSLATION_COLUMNS}
         from public.memes m where {PUBLIC} order by m.short_id"
    );
    state
        .db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query("set transaction read only")
                    .execute(&mut *tx)
                    .await?;
                sqlx::query(AssertSqlSafe(sql)).fetch_all(tx).await
            })
        })
        .await
}

fn report(rows: &[PgRow]) -> sqlx::Result<serde_json::Value> {
    let mut candidates = Vec::new();
    let mut memes = Vec::new();
    let mut localized = Vec::new();
    for row in rows {
        let short_id: String = row.try_get("short_id")?;
        let depth_input = RowDepthInput::read(row)?;
        let depth_input = depth_input.input();
        let depth = content_depth(&depth_input);
        let mut meme = Meme {
            id: row.try_get("id")?,
            short_id: short_id.clone(),
            title: row.try_get("title")?,
            status: row.try_get("status")?,
            origin_kind: row.try_get("origin_kind")?,
            doc_class: row.try_get("doc_class")?,
            safety_level: row.try_get("safety_level")?,
            depth_passes: depth.is_indexable(),
            has_video: has_verified_video(depth_input.contents),
            has_sources: has_two_sources(depth_input.sources),
            prose_chars: depth.prose_chars,
            score: depth.score,
            source_count: depth.source_count,
            published_at: row.try_get("published_at")?,
            content_reviewed_at: row.try_get("content_reviewed_at")?,
            action: "",
        };
        meme.action = meme.action();
        let original_passes =
            meme.depth_passes && meme.has_video && meme.has_sources && !is_listing_alias(&short_id);
        let updated_ms: Option<i64> = row.try_get("updated_ms")?;
        for translation in decode::<Vec<Translation>>(row.try_get("translations")?)? {
            localized.push(Localized {
                short_id: short_id.clone(),
                prose_chars: translation.prose_chars(),
                passes: original_passes
                    && updated_ms.is_some_and(|ms| translation.is_indexable(ms)),
                locale: translation.locale,
            });
        }
        memes.push(meme);
        candidates.push(Candidate::read(row)?);
    }
    let audit = Audit {
        generated_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .expect("current UTC timestamp"),
        video_audit_sha256: {
            use sha2::{Digest, Sha256};
            hex::encode(Sha256::digest(crate::pages::video_audit::JSON))
        },
        public_total: memes.len(),
        memes,
        duplicate_candidates: duplicates(&candidates),
        localized,
    };
    serde_json::to_value(audit).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

pub(super) async fn run(_: CronAuthorized, State(state): State<AppState>) -> Response {
    let result = match read(&state).await {
        Ok(rows) => tokio::task::spawn_blocking(move || report(&rows))
            .await
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))
            .and_then(|result| result),
        Err(error) => Err(error),
    };
    let headers = [(CACHE_CONTROL, "no-store")];
    match result {
        Ok(body) => (headers, Json(body)).into_response(),
        Err(error) => {
            tracing::warn!(%error, "content audit read failed");
            (StatusCode::SERVICE_UNAVAILABLE, headers).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lone_excluded_video_is_a_b1_candidate() {
        use crate::pages::content_depth::{ContentRow, has_verified_video_with};
        let audit = crate::pages::video_audit::fixture();
        let videos = [ContentRow {
            kind: Some("embed".into()),
            platform: Some("YouTube Shorts".into()),
            url: Some("https://www.youtube.com/shorts/abcdefghijk".into()),
            availability: Some("live".into()),
            moderation_status: Some("approved".into()),
            ..ContentRow::default()
        }];
        let mut meme = Meme {
            id: String::new(),
            short_id: "q2audit1".into(),
            title: String::new(),
            status: "approved".into(),
            origin_kind: None,
            doc_class: "meme".into(),
            safety_level: "green".into(),
            depth_passes: true,
            has_video: has_verified_video_with(&videos, &audit),
            has_sources: true,
            prose_chars: 300,
            score: 5,
            source_count: 2,
            published_at: None,
            content_reviewed_at: None,
            action: "",
        };
        assert!(!meme.has_video);
        assert_eq!(meme.action(), "B1");
        let alternate = ContentRow {
            url: Some("https://youtu.be/q2valid0001".into()),
            ..videos[0].clone()
        };
        meme.has_video = has_verified_video_with(&[videos[0].clone(), alternate], &audit);
        assert_eq!(meme.action(), "keep");
    }

    #[test]
    fn duplicate_rules_normalize_titles_and_find_all_jaccard_pairs() {
        assert_eq!(
            normalize_title(" ＭＥＭＥ (보조 제목) 챌린지 "),
            normalize_title("meme")
        );
        assert!(similar_title(
            &normalize_title("abcde밈"),
            &normalize_title("abcde678")
        ));
        assert!(!similar_title(
            &normalize_title("abc밈"),
            &normalize_title("abcde678")
        ));

        let candidates: Vec<_> = [
            "abcdefghi",
            "Xabcdefghi",
            "abcdefYZ",
            "CDEF",
            "abcdefghij",
            "abcxyz",
        ]
        .iter()
        .map(|text| Candidate {
            short_id: (*text).to_string(),
            titles: Vec::new(),
            grams: grams(text),
            video: None,
        })
        .collect();
        for (i, left) in candidates.iter().enumerate() {
            let found = similar_descriptions(&candidates);
            for (j, right) in candidates.iter().enumerate().skip(i + 1) {
                assert_eq!(
                    found.get(&(i, j)).copied(),
                    jaccard(&left.grams, &right.grams)
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn repository_sensitive_decisions_parse_and_name_valid_short_ids() {
    assert!(!SENSITIVE.is_empty());
    assert!(SENSITIVE.iter().all(|id| {
        id.len() == 8
            && id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    }));
}
