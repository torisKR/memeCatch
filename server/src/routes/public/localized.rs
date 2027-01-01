//! `getLocalizedFeaturedMemes` of `lib/meme-translations.ts`: the reviewed,
//! current translations of indexable Korean-origin memes that the localized
//! llms exports list. Read as the anonymous visitor (`createStaticClient`).
//!
//! Two things in the TypeScript are kept as they are:
//!
//! - Its `ORDER BY trend_score` lands on the embedded `memes` row, which is a
//!   single row, so the translations come back in whatever order Postgres
//!   reads them. The statement here is the one `lib/db/execute.ts` compiles,
//!   sent unprepared as node-pg sends it.
//! - A limited meme is listed when its translation is reviewed.
//!
//! The set of indexable meme ids (`loadDiscoveryIndex`) is read on every
//! request, and every listed meme is checked against its current row.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use super::content_depth::SourceRef;
use super::publication_export::{PUBLIC_STATUSES, depth_embeds, parse_rows};
use super::{js, js_date};
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::content_depth::{self, ContentRow, DepthInput, LocalizedText, SourceRow};
use crate::pages::i18n::{edition_display_text, edition_display_title};
use crate::pages::labels::SafetyLevel;
use crate::pages::meme_card::CardMeme;

pub(crate) const EXPLORE_ITEMS: usize = 24;
pub(crate) fn explore_is_indexable(eligible: usize) -> bool {
    eligible >= EXPLORE_ITEMS
}

const DISCOVERY_PAGE: i32 = 1_000;
const DISCOVERY_MAX_ROWS: i32 = 50_000;
/// `MEME_COUNTRIES` in lib/meme-country.ts.
const MEME_COUNTRIES: [&str; 10] = ["KR", "US", "JP", "GB", "BR", "MX", "CN", "TW", "DE", "FR"];

/// `FEATURED_SELECT` filtered by locale, status and the meme's status, as
/// `lib/db/execute.ts` compiles it. No top-level `ORDER BY`: see the module
/// comment.
const FEATURED_SQL: &str = r#"WITH __q AS (SELECT r1."meme_id", r1."locale", r1."status", r1."localized_slug", r1."title", r1."summary", r1."description", r1."origin", r1."usage_note", r1."caution", r1."aliases", r1."usage_examples", r1."source_updated_at", r1."provider", r1."model", r1."prompt_version", r1."translated_at", r1."reviewed_at", r1."reviewed_by", r1."created_at", r1."updated_at", (SELECT row_to_json(e) FROM (SELECT r2.*, (SELECT COALESCE(json_agg(row_to_json(e)), '[]'::json) FROM (SELECT r3.* FROM public."meme_contents" r3 WHERE r3."meme_id" = r2."id" AND TRUE) e) AS "meme_contents", (SELECT COALESCE(json_agg(row_to_json(e)), '[]'::json) FROM (SELECT r4.* FROM public."meme_sources" r4 WHERE r4."meme_id" = r2."id" AND TRUE) e) AS "meme_sources", (SELECT COALESCE(json_agg(row_to_json(e)), '[]'::json) FROM (SELECT r5."tag_id", (SELECT row_to_json(e) FROM (SELECT r6."name" FROM public."tags" r6 WHERE r6."id" = r5."tag_id" AND TRUE) e) AS "tags" FROM public."meme_tags_map" r5 WHERE r5."meme_id" = r2."id" AND TRUE) e) AS "meme_tags_map", (SELECT COALESCE(json_agg(row_to_json(e)), '[]'::json) FROM (SELECT r7."market_code", r7."role", r7."review_state" FROM public."meme_market_profiles" r7 WHERE r7."meme_id" = r2."id" AND TRUE) e) AS "meme_market_profiles" FROM public."memes" r2 WHERE r2."id" = r1."meme_id" AND r2."moderation_status"::text = ANY($1::text[]) ORDER BY r2."trend_score" DESC) e) AS "memes" FROM public."meme_translations" r1 WHERE r1."locale" = $2 AND r1."status" = $3 AND EXISTS (SELECT 1 FROM public."memes" r8 WHERE r8."id" = r1."meme_id" AND r8."moderation_status"::text = ANY($4::text[])) LIMIT $5::int) SELECT row_to_json(__q)::text FROM __q"#;

/// The page of `loadCachedDiscoveryIds` in lib/index-gate.server.ts.
const DISCOVERY_SQL: &str = concat!(
    r#"WITH __q AS (SELECT r1."id", r1."short_id", r1."category", r1."origin_year", r1."description", r1."origin", r1."usage_note", r1."caution", r1."usage_examples", "#,
    depth_embeds!(),
    r#" FROM public."memes" r1 WHERE r1."moderation_status"::text = ANY($1::text[]) ORDER BY r1."id" ASC LIMIT $2::int OFFSET $3::int) SELECT row_to_json(__q)::text FROM __q"#
);

#[derive(Deserialize)]
pub(crate) struct Translation {
    pub(crate) locale: String,
    status: String,
    localized_slug: Option<String>,
    source_updated_at: String,
    pub(crate) updated_at: String,
    title: String,
    summary: String,
    description: String,
    origin: String,
    usage_note: Option<String>,
    caution: Option<String>,
    usage_examples: Value,
}

impl Translation {
    /// `publishedLocalizedSlug`.
    pub(crate) fn slug<'a>(&'a self, korean: &'a str) -> &'a str {
        let trimmed = self
            .localized_slug
            .as_deref()
            .map(js::trim)
            .unwrap_or_default();
        if trimmed.is_empty() { korean } else { trimmed }
    }

    pub(crate) fn prose_chars(&self) -> usize {
        content_depth::localized_prose_chars(&LocalizedText {
            description: &self.description,
            origin: &self.origin,
            usage_note: self.usage_note.as_deref(),
            caution: self.caution.as_deref(),
            usage_examples: &self.usage_examples,
        })
    }

    /// `isIndexableLocalizedMeme` for a meme already in the discovery index.
    pub(crate) fn is_indexable(&self, meme_updated_ms: i64) -> bool {
        translation_is_indexable(
            &self.status,
            &self.source_updated_at,
            Some(meme_updated_ms),
            &[&self.title, &self.summary, &self.description, &self.origin],
            self.prose_chars(),
        )
    }
}

pub(crate) const TRANSLATION_COLUMNS: &str = "
    (select coalesce(json_agg(json_build_object('locale', t.locale,
        'status', t.status, 'localized_slug', t.localized_slug,
        'source_updated_at', t.source_updated_at, 'updated_at', t.updated_at,
        'title', t.title, 'summary', t.summary, 'description', t.description, 'origin', t.origin,
        'usage_note', t.usage_note, 'caution', t.caution, 'usage_examples', t.usage_examples
    )), '[]'::json)::text from public.meme_translations t where t.meme_id = m.id) as translations";

#[derive(Deserialize)]
struct MarketProfile {
    market_code: String,
    role: String,
    review_state: String,
}

/// The Korean meme a translation belongs to, with its relations.
#[derive(Deserialize)]
struct SourceMeme {
    id: String,
    short_id: String,
    slug: String,
    title: String,
    description: String,
    origin: String,
    usage_note: Option<String>,
    caution: Option<String>,
    usage_examples: Option<Value>,
    updated_at: String,
    #[serde(default)]
    category: String,
    safety_level: Option<String>,
    origin_year: Option<i32>,
    year_precision: String,
    trend_score: Option<f64>,
    meme_sources: Vec<SourceRow>,
    meme_contents: Vec<ContentRow>,
    meme_tags_map: Vec<IgnoredAny>,
    meme_market_profiles: Vec<MarketProfile>,
}

impl SourceMeme {
    fn depth(&self) -> DepthInput<'_> {
        DepthInput {
            description: &self.description,
            origin: &self.origin,
            usage_note: self.usage_note.as_deref(),
            caution: self.caution.as_deref(),
            usage_examples: self.usage_examples.as_ref().unwrap_or(&Value::Null),
            sources: &self.meme_sources,
            contents: &self.meme_contents,
            tag_count: self.meme_tags_map.len(),
        }
    }

    /// `originCountryCode(profiles) === "KR"`: the first reviewed origin
    /// profile whose code is a known country decides.
    fn is_korean_origin(&self) -> bool {
        self.meme_market_profiles
            .iter()
            .filter(|profile| profile.role == "origin" && profile.review_state == "reviewed")
            .map(|profile| js::trim(&profile.market_code).to_uppercase())
            .find(|code| MEME_COUNTRIES.contains(&code.as_str()))
            .is_some_and(|code| code == "KR")
    }
}

/// One `meme_translations` row with its meme. A translation whose meme is
/// missing fails the read, as the `TypeError` does in the TypeScript.
#[derive(Deserialize)]
struct TranslationRow {
    meme_id: String,
    locale: String,
    status: String,
    localized_slug: Option<String>,
    title: String,
    summary: String,
    description: String,
    origin: String,
    usage_note: Option<String>,
    caution: Option<String>,
    usage_examples: Option<Value>,
    source_updated_at: String,
    updated_at: String,
    memes: SourceMeme,
}

/// `LocalizedMemeListItem`, with the fields the two exports print.
#[derive(Debug)]
pub struct LocalizedMeme {
    pub short_id: String,
    /// The localized slug, or the Korean one when that is blank.
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub description: String,
    pub origin: String,
    pub usage_note: Option<String>,
    pub caution: Option<String>,
    pub original_title: String,
    pub sources: Vec<SourceRef>,
    /// `translation.updatedAt`: the text Postgres wrote, printed as it is.
    pub translation_updated_at: String,
    /// The meme as a card shows it (`MemeCardModel`), with the translated
    /// title and summary and the localized slug: the localized home's deck.
    pub card: CardMeme,
}

impl LocalizedMeme {
    /// Reviewed storage remains unchanged; the English presentation does not
    /// repeat the Korean title or expose unresolved Korean wording.
    pub(crate) fn display_title(&self, code: &str) -> &str {
        edition_display_title(code, &self.title, &self.original_title)
    }

    pub(crate) fn display_summary(&self, code: &str) -> &str {
        edition_display_text(code, &self.summary)
    }
}

fn translation_is_indexable(
    status: &str,
    source_revision: &str,
    current_revision: Option<i64>,
    required: &[&String],
    prose_chars: usize,
) -> bool {
    status == "reviewed"
        && current_revision.is_some_and(|ms| js_date::parse_ms(source_revision) == Some(ms))
        && required.iter().all(|text| !js::trim(text).is_empty())
        && prose_chars >= content_depth::MIN_PROSE_CHARS_INDEX
}

impl TranslationRow {
    /// `overlayMemeTranslation` when the row passes the checks of the loop in
    /// `getLocalizedFeaturedMemes`, the discovery index aside.
    fn into_listed(self, locale: &str) -> Option<LocalizedMeme> {
        if !self.memes.is_korean_origin() {
            return None;
        }
        self.into_overlaid(locale)
    }

    /// `overlayMemeTranslation` and `isIndexableLocalizedMeme`, whatever the
    /// meme's origin (the explore list's checks).
    fn into_overlaid(self, locale: &str) -> Option<LocalizedMeme> {
        self.into_checked(locale, false)
    }

    /// `overlayMemeTranslation` and `isIndexableLocalizedMeme`, or with
    /// `related` `isRelatedLocalizedMeme`, which lets the summary be blank.
    fn into_checked(self, locale: &str, related: bool) -> Option<LocalizedMeme> {
        let meme = &self.memes;
        let overlays = self.meme_id == meme.id && self.locale == locale;
        let required: &[&String] = if related {
            &[&self.title, &self.description, &self.origin]
        } else {
            &[&self.title, &self.summary, &self.description, &self.origin]
        };
        let indexable = translation_is_indexable(
            &self.status,
            &self.source_updated_at,
            js_date::parse_ms(&meme.updated_at),
            required,
            content_depth::localized_prose_chars(&LocalizedText {
                description: &self.description,
                origin: &self.origin,
                usage_note: self.usage_note.as_deref(),
                caution: self.caution.as_deref(),
                usage_examples: self.usage_examples.as_ref().unwrap_or(&Value::Null),
            }),
        ) && !content_depth::is_listing_alias(&meme.short_id)
            && content_depth::is_publishable(&meme.depth());
        if !(overlays && indexable) {
            return None;
        }
        let localized_slug = self
            .localized_slug
            .as_deref()
            .map(js::trim)
            .unwrap_or_default();
        let display_title = edition_display_title(locale, &self.title, &meme.title).to_owned();
        let display_summary = edition_display_text(locale, &self.summary).to_owned();
        Some(LocalizedMeme {
            slug: if localized_slug.is_empty() {
                self.memes.slug
            } else {
                localized_slug.to_owned()
            },
            short_id: self.memes.short_id.clone(),
            title: self.title,
            summary: self.summary,
            description: self.description,
            origin: self.origin,
            usage_note: self.usage_note,
            caution: self.caution,
            card: CardMeme {
                id: self.memes.id,
                category: self.memes.category,
                short_id: self.memes.short_id.clone(),
                slug: String::new(),
                title: display_title,
                summary: display_summary,
                safety_level: self
                    .memes
                    .safety_level
                    .as_deref()
                    .and_then(SafetyLevel::parse_known),
                origin_year: self.memes.origin_year,
                definite_year: crate::pages::meme_detail::definite_year(
                    self.memes.origin_year,
                    &self.memes.year_precision,
                ),
                trend_score: self.memes.trend_score,
                contents: Vec::new(),
            },
            original_title: self.memes.title,
            sources: self
                .memes
                .meme_sources
                .into_iter()
                .map(|source| SourceRef {
                    source_url: source.source_url,
                    hidden_from_public: source.hidden_from_public,
                    title: source.title,
                    platform: source.platform,
                })
                .collect(),
            translation_updated_at: self.updated_at,
        })
    }
}

async fn load_translations(
    db: &Db,
    locale: &'static str,
    limit: i32,
) -> Result<Vec<String>, sqlx::Error> {
    db.with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
        Box::pin(async move {
            let statuses = PUBLIC_STATUSES.map(str::to_owned).to_vec();
            sqlx::query_scalar(FEATURED_SQL)
                .persistent(false)
                .bind(statuses.clone())
                .bind(locale)
                .bind("reviewed")
                .bind(statuses)
                .bind(limit)
                .fetch_all(tx)
                .await
        })
    })
    .await
}

#[derive(Deserialize)]
struct DiscoveryRow {
    id: String,
    short_id: String,
    description: String,
    origin: String,
    usage_note: Option<String>,
    caution: Option<String>,
    usage_examples: Option<Value>,
    meme_sources: Vec<SourceRow>,
    meme_contents: Vec<ContentRow>,
    meme_tags_map: Vec<IgnoredAny>,
}

impl DiscoveryRow {
    fn is_publishable(&self) -> bool {
        !self.id.is_empty()
            && !content_depth::is_listing_alias(&self.short_id)
            && content_depth::is_publishable(&DepthInput {
                description: &self.description,
                origin: &self.origin,
                usage_note: self.usage_note.as_deref(),
                caution: self.caution.as_deref(),
                usage_examples: self.usage_examples.as_ref().unwrap_or(&Value::Null),
                sources: &self.meme_sources,
                contents: &self.meme_contents,
                tag_count: self.meme_tags_map.len(),
            })
    }
}

/// `loadCachedDiscoveryIds` without the cache: the ids of the public memes
/// that pass `isIndexableMeme`. It stops after 50,000 rows without an error,
/// as the TypeScript does.
pub(crate) async fn load_discovery_ids(db: &Db) -> Result<HashSet<String>, sqlx::Error> {
    let mut ids = HashSet::new();
    let mut offset = 0;
    while offset < DISCOVERY_MAX_ROWS {
        let page: Vec<DiscoveryRow> = db
            .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
                Box::pin(async move {
                    let rows = sqlx::query_scalar(DISCOVERY_SQL)
                        .persistent(false)
                        .bind(PUBLIC_STATUSES.map(str::to_owned).to_vec())
                        .bind(DISCOVERY_PAGE)
                        .bind(offset)
                        .fetch_all(tx)
                        .await?;
                    parse_rows(rows)
                })
            })
            .await?;
        let page_len = page.len();
        ids.extend(
            page.into_iter()
                .filter(DiscoveryRow::is_publishable)
                .map(|row| row.id),
        );
        if page_len < DISCOVERY_PAGE as usize {
            break;
        }
        offset += DISCOVERY_PAGE;
    }
    Ok(ids)
}

/// `getLocalizedExploreMemes(locale, sort)`: the explore list's candidates
/// in the order the planner compiles (the trend order lands on the embedded
/// row, so the rows come by `meme_id`, or by `updated_at` first for
/// `?sort=recent`), returning one page of eligible entries plus a lookahead. `Err` is the
/// "unavailable" status.
pub(crate) async fn explored(
    db: &Db,
    locale: &'static str,
    recent: bool,
    page: usize,
    category: Option<&str>,
) -> Result<Vec<LocalizedMeme>, sqlx::Error> {
    const CANDIDATES: i32 = 400;
    let category = category.map(str::to_owned);
    let order = if recent {
        r#"ORDER BY r1."updated_at" DESC NULLS LAST, r1."meme_id" DESC "#
    } else {
        r#"ORDER BY r1."meme_id" DESC "#
    };
    let sql = FEATURED_SQL.replacen(
        "LIMIT $5::int)",
        &format!("{order}LIMIT $5::int OFFSET $6::int)"),
        1,
    );
    db.with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
        Box::pin(async move {
            let matches_category = |cat: &str| match category.as_deref() {
                None | Some("") | Some("all") => true,
                Some("challenge") => matches!(cat, "dance" | "challenge"),
                Some(target) => cat == target,
            };
            let statuses = PUBLIC_STATUSES.map(str::to_owned).to_vec();
            let mut listed = Vec::new();
            let mut offset = 0;
            let mut skip = page.saturating_sub(1).saturating_mul(EXPLORE_ITEMS);
            loop {
                let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.as_str()))
                    .persistent(false)
                    .bind(&statuses)
                    .bind(locale)
                    .bind("reviewed")
                    .bind(&statuses)
                    .bind(CANDIDATES)
                    .bind(offset)
                    .fetch_all(&mut *tx)
                    .await?;
                for row in &rows {
                    let parsed: TranslationRow = serde_json::from_str(row)
                        .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
                    if let Some(mut meme) = parsed.into_overlaid(locale)
                        && matches_category(&meme.card.category)
                    {
                        if skip > 0 {
                            skip -= 1;
                            continue;
                        }
                        with_card_contents(&mut meme, row);
                        listed.push(meme);
                        if listed.len() > EXPLORE_ITEMS {
                            return Ok(listed);
                        }
                    }
                }
                if rows.len() < CANDIDATES as usize {
                    return Ok(listed);
                }
                offset += CANDIDATES;
            }
        })
    })
    .await
}

/// The card reads `meme_contents` whole, the depth test only a part.
fn with_card_contents(meme: &mut LocalizedMeme, row: &str) {
    let raw: Value = serde_json::from_str(row).unwrap_or(Value::Null);
    meme.card.contents =
        serde_json::from_value(raw["memes"]["meme_contents"].clone()).unwrap_or_default();
    meme.card.slug.clone_from(&meme.slug);
}

pub(crate) async fn featured(
    db: &Db,
    locale: &'static str,
    limit: usize,
    recommendations: bool,
) -> Result<Vec<LocalizedMeme>, sqlx::Error> {
    // `Math.min(Math.max(safeLimit * 8, 96), 1_200)`.
    let candidate_limit = (limit * 8).clamp(96, 1_200);
    let rows = load_translations(db, locale, candidate_limit as i32).await?;
    if rows.is_empty() {
        // The discovery index can only remove rows, and a failed read of it
        // answers with the same empty list.
        return Ok(Vec::new());
    }
    let discovery = load_discovery_ids(db).await?;
    let mut listed = Vec::new();
    // One row at a time: a candidate row carries every column of its meme.
    for row in rows {
        let parsed: TranslationRow =
            serde_json::from_str(&row).map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        if !discovery.contains(&parsed.memes.id)
            || (recommendations && parsed.memes.safety_level.as_deref() == Some("red"))
        {
            continue;
        }
        if let Some(mut meme) = parsed.into_listed(locale) {
            with_card_contents(&mut meme, &row);
            listed.push(meme);
            if listed.len() == limit {
                break;
            }
        }
    }
    Ok(listed)
}

/// `FEATURED_SELECT` with `.in("memes.short_id", ids)` before the status
/// filter and no order or limit, as `lib/db/execute.ts` compiles it: the
/// short id lands on the embedded row and on the `!inner` check.
static SEARCH_SQL: LazyLock<String> = LazyLock::new(|| {
    let embed = r#"WHERE r2."id" = r1."meme_id" AND r2."moderation_status"::text = ANY($1::text[]) ORDER BY r2."trend_score" DESC) e)"#;
    let top = r#"WHERE r1."locale" = $2 AND r1."status" = $3 AND EXISTS (SELECT 1 FROM public."memes" r8 WHERE r8."id" = r1."meme_id" AND r8."moderation_status"::text = ANY($4::text[])) LIMIT $5::int)"#;
    assert!(FEATURED_SQL.contains(embed) && FEATURED_SQL.contains(top));
    FEATURED_SQL
        .replacen(embed, r#"WHERE r2."id" = r1."meme_id" AND r2."short_id" = ANY($1::text[]) AND r2."moderation_status"::text = ANY($2::text[])) e)"#, 1)
        .replacen(top, r#"WHERE r1."locale" = $3 AND r1."status" = $4 AND EXISTS (SELECT 1 FROM public."memes" r8 WHERE r8."id" = r1."meme_id" AND r8."short_id" = ANY($5::text[]) AND r8."moderation_status"::text = ANY($6::text[])))"#, 1)
});

/// `getLocalizedSearchMemesResult(shortIds, locale, { includeEmptySummary:
/// related })` for a translated locale, with the discovery index already
/// read: the reviewed translations of the first 50 distinct short ids whose
/// meme is in `discovery` and passes the checks (no Korean-origin check), by
/// short id. `Err` is the "unavailable" status; an empty map with `Ok` is
/// "coverage-empty".
pub(crate) async fn search(
    db: &Db,
    locale: &'static str,
    short_ids: &[&str],
    discovery: &[String],
    related: bool,
) -> Result<HashMap<String, LocalizedMeme>, sqlx::Error> {
    const MAX_IDS: usize = 50;
    let mut unique: Vec<String> = Vec::new();
    for id in short_ids.iter().filter(|id| !id.is_empty()) {
        if !unique.iter().any(|seen| seen == id) {
            unique.push((*id).to_owned());
        }
    }
    unique.truncate(MAX_IDS);
    let mut items = HashMap::new();
    if unique.is_empty() {
        return Ok(items);
    }
    let rows: Vec<String> = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                let statuses = PUBLIC_STATUSES.map(str::to_owned).to_vec();
                sqlx::query_scalar(sqlx::AssertSqlSafe(SEARCH_SQL.as_str()))
                    .persistent(false)
                    .bind(unique.clone())
                    .bind(statuses.clone())
                    .bind(locale)
                    .bind("reviewed")
                    .bind(unique)
                    .bind(statuses)
                    .fetch_all(tx)
                    .await
            })
        })
        .await?;
    for row in rows {
        let parsed: TranslationRow =
            serde_json::from_str(&row).map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        if !discovery.contains(&parsed.memes.id) {
            continue;
        }
        if let Some(mut meme) = parsed.into_checked(locale, related) {
            with_card_contents(&mut meme, &row);
            items.insert(meme.short_id.clone(), meme);
        }
    }
    Ok(items)
}

/// `getLocalizedFeaturedMemes(locale, limit)` for a translated locale and a
/// limit of at most 400. A failed read is an empty list, as in the
/// TypeScript.
pub async fn featured_memes(db: &Db, locale: &'static str, limit: usize) -> Vec<LocalizedMeme> {
    featured(db, locale, limit, false)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, locale, "localized featured memes not read");
            Vec::new()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(change: impl FnOnce(&mut Value)) -> TranslationRow {
        let mut row = json!({
            "meme_id": "m1", "locale": "en", "status": "reviewed",
            "localized_slug": " en-slug ", "title": "Title", "summary": "Summary",
            "description": "Meaning".repeat(40), "origin": "Origin", "usage_note": null, "caution": null,
            "source_updated_at": "2026-03-04T05:06:07.654321+00:00",
            "updated_at": "2026-05-03T04:05:06.789012+00:00",
            "memes": {
                "id": "m1", "short_id": "r1aaaa01", "slug": "ko-slug", "title": "제목",
                "description": "가".repeat(400), "origin": "나".repeat(60),
                "usage_note": null, "caution": null, "usage_examples": null,
                "year_precision": "year",
                "updated_at": "2026-03-04T05:06:07.654999+00:00",
                "meme_sources": [
                    {"source_url": "https://example.org/a"},
                    {"source_url": "https://example.com/b"},
                ],
                "meme_contents": [
                    {"platform": "YouTube", "type": "video", "availability": "live", "moderation_status": "approved", "content_id": "abcdefghijk"},
                ],
                "meme_tags_map": [],
                "meme_market_profiles": [
                    { "market_code": "US", "role": "adopted", "review_state": "reviewed" },
                    { "market_code": " kr ", "role": "origin", "review_state": "reviewed" },
                ],
            },
        });
        change(&mut row);
        serde_json::from_value(row).unwrap()
    }

    #[test]
    fn a_current_reviewed_translation_of_a_korean_meme_is_listed() {
        let listed = row(|_| {}).into_listed("en").unwrap();

        // The stored revisions differ below the millisecond, which JavaScript
        // cannot see.
        assert_eq!(listed.slug, "en-slug");
        assert_eq!(listed.short_id, "r1aaaa01");
        assert_eq!(listed.original_title, "제목");
        assert_eq!(
            listed.translation_updated_at,
            "2026-05-03T04:05:06.789012+00:00"
        );
    }

    #[test]
    fn english_card_presentation_keeps_raw_translation_and_original_provenance() {
        let listed = row(|value| {
            value["title"] = json!("Clear English name (제목)");
            value["summary"] = json!("English meaning with 제목");
        })
        .into_listed("en")
        .unwrap();

        assert_eq!(listed.title, "Clear English name (제목)");
        assert_eq!(listed.summary, "English meaning with 제목");
        assert_eq!(listed.original_title, "제목");
        assert_eq!(listed.display_title("en"), "Clear English name");
        assert_eq!(listed.card.title, listed.display_title("en"));
        assert_eq!(
            listed.display_summary("en"),
            "English wording is under review. See the Korean-language entry."
        );
        assert_eq!(listed.card.summary, listed.display_summary("en"));
        assert_eq!(listed.slug, "en-slug");
        assert_eq!(listed.sources.len(), 2);

        let unresolved = row(|value| value["title"] = json!("다른 문구"))
            .into_listed("en")
            .unwrap();
        assert_eq!(unresolved.card.title, "English title under review");
        assert_eq!(unresolved.title, "다른 문구");
        assert_eq!(unresolved.original_title, "제목");

        let other = row(|value| {
            value["locale"] = json!("ja");
            value["title"] = json!("Japanese title (제목)");
            value["summary"] = json!("Japanese summary with 제목");
        })
        .into_listed("ja")
        .unwrap();
        assert_eq!(other.card.title, other.title);
        assert_eq!(other.card.summary, other.summary);
    }

    #[test]
    fn a_blank_localized_slug_falls_back_to_the_korean_slug() {
        let listed = row(|row| row["localized_slug"] = json!("  ")).into_listed("en");

        assert_eq!(listed.unwrap().slug, "ko-slug");
    }

    #[test]
    fn each_failed_check_leaves_the_translation_out() {
        type Change = fn(&mut Value);
        let cases: [(&str, Change); 8] = [
            ("another locale", |row| row["locale"] = json!("ja")),
            ("another meme", |row| row["meme_id"] = json!("m2")),
            ("not reviewed", |row| row["status"] = json!("machine")),
            ("stale by a millisecond", |row| {
                row["source_updated_at"] = json!("2026-03-04T05:06:07.653999+00:00");
            }),
            ("blank meaning", |row| row["description"] = json!(" \n ")),
            ("thin Korean source", |row| {
                row["memes"]["description"] = json!("짧음")
            }),
            ("origin elsewhere", |row| {
                row["memes"]["meme_market_profiles"][1]["market_code"] = json!("US");
            }),
            ("origin not reviewed", |row| {
                row["memes"]["meme_market_profiles"][1]["review_state"] = json!("pending");
            }),
        ];
        for (name, change) in cases {
            assert!(row(change).into_listed("en").is_none(), "{name}");
        }
    }

    #[test]
    fn an_unknown_origin_code_is_skipped_and_the_next_origin_decides() {
        let listed = row(|row| {
            row["memes"]["meme_market_profiles"] = json!([
                { "market_code": "XX", "role": "origin", "review_state": "reviewed" },
                { "market_code": "KR", "role": "origin", "review_state": "reviewed" },
            ]);
        });

        assert!(listed.into_listed("en").is_some());
    }

    #[test]
    fn the_search_statement_filters_the_short_id_on_the_embed_and_the_check() {
        let sql = SEARCH_SQL.as_str();

        assert!(sql.contains(r#"r2."short_id" = ANY($1::text[]) AND r2."moderation_status"::text = ANY($2::text[])) e) AS "memes""#));
        assert!(sql.contains(r#"r8."short_id" = ANY($5::text[]) AND r8."moderation_status"::text = ANY($6::text[]))) SELECT"#));
        assert!(!sql.contains("LIMIT") && !sql.contains("ORDER BY"));
    }

    #[test]
    fn a_related_card_may_have_a_blank_summary_but_not_a_blank_title() {
        let blank_summary = || row(|row| row["summary"] = json!(" "));
        let blank_title = || row(|row| row["title"] = json!(" "));

        assert!(blank_summary().into_checked("en", false).is_none());
        assert!(blank_summary().into_checked("en", true).is_some());
        assert!(blank_title().into_checked("en", true).is_none());
        // Neither checks the origin country.
        let foreign = || row(|row| row["memes"]["meme_market_profiles"] = json!([]));
        assert!(foreign().into_checked("en", false).is_some());
    }

    #[test]
    fn a_translation_without_its_meme_fails_the_read() {
        let orphan = r#"{"meme_id":"m1","locale":"en","status":"reviewed","localized_slug":"s",
            "title":"t","summary":"s","description":"d","origin":"o","usage_note":null,
            "caution":null,"source_updated_at":"x","updated_at":"y","memes":null}"#;

        assert!(serde_json::from_str::<TranslationRow>(orphan).is_err());
    }
}
