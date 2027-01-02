//! `GET /memes/{key}`: the Korean meme document
//! (`app/(default)/memes/[key]/page.tsx`, and the part of `proxy.ts` that
//! runs before it).
//!
//! In this order:
//!
//! 1. the short id is a merged loser (`merge.rs`, 02 §4.4): 301 to the
//!    winner's canonical path, with the query string kept, before the
//!    loser's row is read;
//! 2. no public row for the short id: the editorial article when the key is
//!    one of the eight editorial memes (`curated.rs`), a directly relevant
//!    guide section for retired links with new answers, otherwise 404;
//! 3. the key is not the canonical one (a bare short id, a stale slug,
//!    lowercase percent-encoding, an alias): 308 to the canonical path, with
//!    the query string kept;
//! 4. otherwise the document (02 §6.2), with `noindex` unless it passes the
//!    publication rule (`is_publishable`, 02 §4.1).
//!
//! A failed database read is the error document (`pages::error`).

mod appendix;
mod context_nav;
mod curated;
mod dictionary_citation;
pub mod edition;
mod edition_copy;
mod edition_view;
mod embed;
mod export;
mod house;
pub mod merge;
mod passport;
mod related;
pub(crate) mod revisions;
mod sections;
pub(super) mod seo;
mod sources;
pub(crate) use sources::definite_year;
mod translations;
mod view;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{CONTENT_LANGUAGE, LOCATION};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use maud::html;
use serde::Deserialize;
use serde_json::Value;
use sqlx::Row;
use time::OffsetDateTime;

use super::ads::{self, Placement};
use super::content_depth::{
    ContentDepth, ContentRow, DepthInput, SourceRow, content_depth, is_context_source_url,
    is_indexed, is_public_display_source, is_publishable, public_source_url,
};
use super::document::{self, Head, ShareImage};
use super::json_ld::{self, MemeTerm};
use super::{dates, html as html_response, labels, not_found, records};
use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::headers::AnsweredBeforeRouting;
use crate::routes::public::labels::meme_path;
use crate::routes::public::{explore_previews, js};
use crate::routes::request::decode_uri_component;

// CANONICAL_MEME_ALIAS_MAP in lib/canonical-meme-path.ts.
const CANONICAL_ALIASES: [(&str, &str); 2] = [("cssqxwmb", "gnact78h"), ("9ajbp6w6", "gnact78h")];
// KOREAN_MEME_CARD_SUFFIX in lib/meme-share-image.ts.
pub(super) const SHARE_CARD_SUFFIX: &str = "opengraph-image-k2cx9c";
// lib/usage-examples.ts.
const MAX_USAGE_EXAMPLES: usize = 3;
const MAX_USAGE_RECORDS: usize = 10;
const KOREA_AHEAD: time::Duration = time::Duration::hours(9);
const MAX_SITUATION_LENGTH: usize = 120;
const MAX_EXAMPLE_TEXT_LENGTH: usize = 500;
pub(super) const NOINDEX_FOLLOW: &str = "noindex, follow";
/// Slot D1 needs a meaning of at least this many characters (02 §9.2).
const AD_MEANING_MIN_CHARS: usize = 150;
/// Slot D2 needs this much prose of the document's own (02 §9.2).
const AD_LONG_PROSE_MIN_CHARS: usize = 600;

// One row with its relations as JSON text: sqlx is built without its `json`
// feature. Timestamps are written as Postgres writes them into JSON, the
// text the structured data carries.
const MEME_BY_SHORT_ID: &str = "\
select m.id::text as id, m.short_id, m.slug, m.title, m.summary, m.description, m.origin, \
       m.aliases, m.usage_note, m.caution, m.usage_examples::text as usage_examples, \
       m.category::text as category, m.origin_year, m.year_precision, \
       m.safety_level::text as safety_level, \
       m.moderation_status::text as moderation_status, m.doc_class, m.origin_kind, \
       to_json(m.published_at) #>> '{}' as published_at, \
       to_json(m.updated_at) #>> '{}' as updated_at, \
       m.sentiment::text as sentiment, m.usage_context::text as usage_context, \
       to_json(m.safety_reviewed_at) #>> '{}' as safety_reviewed_at, \
       to_json(m.content_reviewed_at) #>> '{}' as content_reviewed_at, \
       (select coalesce(json_agg(json_build_object('source_url', s.source_url, 'title', s.title, \
               'hidden_from_public', s.hidden_from_public, 'platform', s.platform, \
               'creator_name', s.creator_name, 'captured_at', s.captured_at)), '[]'::json)::text \
          from public.meme_sources s where s.meme_id = m.id) as sources, \
       (select coalesce(json_agg(json_build_object('tag_id', t.tag_id, \
               'name', (select g.name from public.tags g where g.id = t.tag_id))), '[]'::json)::text \
          from public.meme_tags_map t where t.meme_id = m.id) as tags, \
       (select coalesce(json_agg(row_to_json(c)), '[]'::json)::text \
          from public.meme_contents c where c.meme_id = m.id) as contents, \
       (select count(*) from public.meme_tags_map t where t.meme_id = m.id) as tag_count, \
       exists (select 1 from public.meme_translations tr \
                where tr.meme_id = m.id and tr.status = 'reviewed') as has_reviewed_translation \
  from public.memes m \
 where m.short_id = $1 and m.moderation_status in ('approved', 'limited') \
 limit 1";

/// A public row of `memes` with the relations the document reads.
pub struct MemeDocument {
    pub id: String,
    pub short_id: String,
    pub slug: String,
    pub title: String,
    pub aliases: Vec<String>,
    pub summary: String,
    pub description: String,
    pub origin: String,
    pub usage_note: Option<String>,
    pub caution: Option<String>,
    pub usage_examples: Value,
    pub category: String,
    pub origin_year: Option<i32>,
    pub year_precision: String,
    pub safety_level: String,
    pub moderation_status: String,
    pub doc_class: String,
    pub origin_kind: String,
    pub published_at: Option<String>,
    /// The revision a translation must have been written from. No date the
    /// document shows comes from it (02 §4.8).
    pub updated_at: Option<String>,
    pub sources: Vec<SourceRow>,
    pub contents: Vec<ContentRow>,
    /// The same rows as the media slot reads them.
    pub media: Vec<embed::MediaContent>,
    /// `mediaUnavailable`: a content row failed the media snapshot's check,
    /// so the document shows neither media nor sources.
    pub media_unavailable: bool,
    pub tag_count: usize,
    pub has_reviewed_translation: bool,
    pub sentiment: String,
    pub usage_context: Value,
    pub safety_reviewed_at: Option<String>,
    pub content_reviewed_at: Option<String>,
    /// `meme_tags_map(tag_id, tags(name))`, in the order Postgres returns them.
    pub tags: Vec<Tag>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tag {
    pub tag_id: String,
    pub name: Option<String>,
}

impl MemeDocument {
    pub fn category_label(&self) -> Option<&'static str> {
        labels::category_label(&self.category)
    }

    /// `memePathFrom(short_id, slug)`.
    pub fn path(&self) -> String {
        meme_path(&self.short_id, &self.slug)
    }

    fn depth_input(&self) -> DepthInput<'_> {
        DepthInput {
            description: &self.description,
            origin: &self.origin,
            usage_note: self.usage_note.as_deref(),
            caution: self.caution.as_deref(),
            usage_examples: &self.usage_examples,
            sources: &self.sources,
            contents: &self.contents,
            tag_count: self.tag_count,
        }
    }

    pub fn depth(&self) -> ContentDepth {
        content_depth(&self.depth_input())
    }

    /// 02 §4.1: a verified video, two independent sources and the index
    /// test. Only such a document is listed and opens with its video.
    pub fn publishable(&self) -> bool {
        is_publishable(&self.depth_input())
    }

    /// Whether it is indexed, carries the structured data of a finished
    /// entry and may carry ads: public, with its real uses collected.
    pub fn indexed(&self) -> bool {
        is_indexed(&self.short_id, &self.depth_input())
    }

    /// The content review date (02 §4.8): `content_reviewed_at`, unless it
    /// does not parse or is earlier than the first publication. It is
    /// `dateModified` and the "내용 검토" of the page; `updated_at` is never
    /// shown.
    pub fn reviewed_at(&self) -> Option<&str> {
        let reviewed = self.content_reviewed_at.as_deref()?;
        let time = dates::parse(reviewed)?;
        let published = self.published_at.as_deref().and_then(dates::parse);
        published
            .is_none_or(|first| time >= first)
            .then_some(reviewed)
    }

    /// Whether slots D1 and D2 may be filled (02 §4.7, §9.2): the old
    /// AdSense test, the indexing rule, a signal that is not red and a
    /// meaning of 150 characters; D2 also needs 600 characters of prose.
    fn ad_eligibility(&self, depth: &ContentDepth, indexed: bool) -> (bool, bool) {
        let meaning = js::utf16_len(js::trim(&self.description));
        let eligible = self.may_carry_ads(depth)
            && indexed
            && self.safety_level != "red"
            && meaning >= AD_MEANING_MIN_CHARS;
        (
            eligible,
            eligible && depth.prose_chars >= AD_LONG_PROSE_MIN_CHARS,
        )
    }

    /// Legacy production rows also include externally filmed clips. The
    /// immutable workflow flag alone cannot establish original authorship.
    pub fn is_curated_clip(&self) -> bool {
        self.origin_kind == "house_original"
            && self.sources.iter().any(|source| {
                is_public_display_source(source)
                    && source
                        .source_url
                        .as_deref()
                        .and_then(|s| url::Url::parse(s).ok())
                        .is_some_and(|url| {
                            !matches!(url.host_str(), Some("catchmeme.com" | "www.catchmeme.com"))
                        })
            })
    }

    pub fn is_house_original(&self) -> bool {
        self.origin_kind == "house_original"
            && !self.is_curated_clip()
            && self.sources.iter().any(|s| {
                is_public_display_source(s)
                    && s.platform.as_deref() == Some("catchmeme")
                    && s.source_url
                        .as_deref()
                        .and_then(|s| url::Url::parse(s).ok())
                        .is_some_and(|url| {
                            matches!(url.host_str(), Some("catchmeme.com" | "www.catchmeme.com"))
                        })
            })
    }

    /// `isAdsenseContentEligible`: approved, a title and a summary that
    /// differ, substantial prose and at least one source.
    fn may_carry_ads(&self, depth: &ContentDepth) -> bool {
        let title = js::trim(&self.title);
        let summary = js::trim(&self.summary);
        self.moderation_status == "approved"
            && !title.is_empty()
            && !summary.is_empty()
            && title.to_lowercase() != summary.to_lowercase()
            && depth.is_substantial()
            && depth.source_count > 0
    }
}

/// One entry of `usage_examples` after `parseUsageExamples`.
#[derive(Debug, PartialEq, Eq)]
pub struct UsageExample {
    pub situation: String,
    pub text: String,
    pub dialogue: Vec<DialogueLine>,
    /// Where it was really used; `None` for an invented sentence.
    pub record: Option<UsageRecord>,
}

/// The public post or article an example was seen in.
#[derive(Debug, PartialEq, Eq)]
pub struct UsageRecord {
    pub url: String,
    /// `YYYY-MM-DD`.
    pub observed_on: String,
    pub place: String,
    /// A new editorial entry can carry its own reading alongside its source.
    pub reuse_note: Option<String>,
}

/// Needs a public link and a day that has come in Korea: without both a
/// reader cannot check it.
fn usage_record(object: &serde_json::Map<String, Value>) -> Option<UsageRecord> {
    let field = |name: &str| object.get(name).and_then(Value::as_str).map(js::trim);
    let url = public_source_url(field("source_url"))?;
    let day = dates::evidence_timestamp(
        field("observed_on"),
        OffsetDateTime::now_utc() + KOREA_AHEAD,
    )?;
    let place = match field("place").filter(|place| !place.is_empty()) {
        Some(place) => place.to_owned(),
        None => sources::domain(&url)?,
    };
    Some(UsageRecord {
        observed_on: day[..10].to_owned(),
        reuse_note: field("reuse_note")
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        place,
        url,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub struct DialogueLine {
    pub speaker: String,
    pub line: String,
}

/// A short id that only redirects to another meme. The sitemap, and so the
/// count on `/about`, leaves these out.
pub(crate) fn is_canonical_alias(short_id: &str) -> bool {
    CANONICAL_ALIASES
        .iter()
        .any(|(alias, _)| *alias == short_id)
}

/// `shortIdFromParam`: what precedes the first `-` of the decoded key.
fn short_id_from_param(key: &str) -> String {
    let decoded = decode_uri_component(key);
    let key = decoded.as_deref().unwrap_or(key);
    key.split('-').next().unwrap_or_default().to_owned()
}

/// `canonicalMemeRedirectPath(key, { shortId, slug, locale: "ko" })`: the
/// canonical path, unless `key` already is its last segment, encoded or
/// decoded. The stored slug is normalized (NFC) before it is encoded.
fn canonical_redirect_path(key: &str, short_id: &str, slug: &str) -> Option<String> {
    let path = meme_path(short_id, slug);
    let encoded_key = path.trim_start_matches("/memes/");
    (key != encoded_key && decode_uri_component(encoded_key).as_deref() != Some(key))
        .then_some(path)
}

/// `parseUsageExamples` in lib/usage-examples.ts.
pub fn parse_usage_examples(value: &Value) -> Vec<UsageExample> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let string = |object: &serde_json::Map<String, Value>, name: &str| {
        object.get(name).and_then(Value::as_str).map(str::to_owned)
    };
    let (mut records, mut invented) = (0, 0);
    items
        .iter()
        .filter_map(|item| {
            let object = item.as_object()?;
            let situation = string(object, "situation")?;
            if js::trim(&situation).is_empty() || js::utf16_len(&situation) > MAX_SITUATION_LENGTH {
                return None;
            }
            let dialogue: Vec<DialogueLine> = object
                .get("dialogue")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|line| {
                    let line = line.as_object()?;
                    let speaker = js::trim(&string(line, "speaker").unwrap_or_default()).to_owned();
                    let text = js::trim(&string(line, "line").unwrap_or_default()).to_owned();
                    (!speaker.is_empty()
                        && !text.is_empty()
                        && js::utf16_len(&text) <= MAX_EXAMPLE_TEXT_LENGTH)
                        .then_some(DialogueLine {
                            speaker,
                            line: text,
                        })
                })
                .collect();
            let mut text = js::trim(&string(object, "text").unwrap_or_default()).to_owned();
            if text.is_empty() && !dialogue.is_empty() {
                // The line of "나" or of a speaker named "사용자", else the last line.
                text = dialogue
                    .iter()
                    .find(|line| line.speaker == "나" || line.speaker.contains("사용자"))
                    .or(dialogue.last())
                    .map(|line| line.line.clone())
                    .unwrap_or_default();
            }
            if text.is_empty() || js::utf16_len(&text) > MAX_EXAMPLE_TEXT_LENGTH {
                return None;
            }
            let record = usage_record(object);
            // It names a source, so it is not an invented sentence either.
            if record.is_none() && object.contains_key("source_url") {
                return None;
            }
            Some(UsageExample {
                situation: js::trim(&situation).to_owned(),
                text,
                dialogue,
                record,
            })
        })
        .filter(|example| {
            let (count, max) = match example.record {
                Some(_) => (&mut records, MAX_USAGE_RECORDS),
                None => (&mut invented, MAX_USAGE_EXAMPLES),
            };
            *count += 1;
            *count <= max
        })
        .collect()
}

/// `preferredSourceUrl(sourceLinksWithContent(sources, []))`: the first
/// public link that is not a wiki, else the first public link.
fn preferred_source_url(sources: &[SourceRow]) -> Option<String> {
    let urls: Vec<String> = sources
        .iter()
        .filter(|source| is_public_display_source(source))
        .filter_map(|source| public_source_url(source.source_url.as_deref()))
        .collect();
    urls.iter()
        .find(|url| !is_context_source_url(url))
        .or(urls.first())
        .cloned()
}

fn json_rows<T: for<'de> Deserialize<'de>>(text: &str) -> Result<Vec<T>, sqlx::Error> {
    serde_json::from_str(text).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

// Public RLS hides a demoted row. Only check existence under service role;
// the details of a private row must never enter the response.
async fn catalog_contains(db: &Db, short_id: String) -> sqlx::Result<bool> {
    db.with_identity(
        &DbIdentity::service_role(),
        IdentityOptions::default(),
        |tx| {
            Box::pin(async move {
                sqlx::query_scalar("select exists (select 1 from public.memes where short_id = $1)")
                    .bind(short_id)
                    .fetch_one(tx)
                    .await
            })
        },
    )
    .await
}

async fn load(db: &Db, short_id: String) -> Result<Option<MemeDocument>, sqlx::Error> {
    // As the anonymous visitor (`createStaticClient`): row-level security
    // decides which sources and contents a reader may see.
    let row = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query(MEME_BY_SHORT_ID)
                    .bind(short_id)
                    .fetch_optional(tx)
                    .await
            })
        })
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let usage_examples: Option<String> = row.try_get("usage_examples")?;
    let tag_count: i64 = row.try_get("tag_count")?;
    let title: String = row.try_get("title")?;
    Ok(Some(MemeDocument {
        id: row.try_get("id")?,
        short_id: row.try_get("short_id")?,
        slug: row.try_get("slug")?,
        aliases: display_aliases(&title, row.try_get("aliases")?),
        title,
        summary: row.try_get("summary")?,
        description: row.try_get("description")?,
        origin: row.try_get("origin")?,
        usage_note: row.try_get("usage_note")?,
        caution: row.try_get("caution")?,
        usage_examples: usage_examples
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null),
        category: row.try_get("category")?,
        origin_year: row.try_get("origin_year")?,
        year_precision: row.try_get("year_precision")?,
        safety_level: row.try_get("safety_level")?,
        moderation_status: row.try_get("moderation_status")?,
        doc_class: row.try_get("doc_class")?,
        origin_kind: row.try_get("origin_kind")?,
        published_at: row.try_get("published_at")?,
        updated_at: row.try_get("updated_at")?,
        sources: json_rows(row.try_get("sources")?)?,
        contents: json_rows(row.try_get("contents")?)?,
        media: json_rows(row.try_get("contents")?)?,
        media_unavailable: false,
        tag_count: usize::try_from(tag_count).unwrap_or_default(),
        has_reviewed_translation: row.try_get("has_reviewed_translation")?,
        sentiment: row.try_get("sentiment")?,
        usage_context: row
            .try_get::<Option<String>, _>("usage_context")?
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null),
        safety_reviewed_at: row.try_get("safety_reviewed_at")?,
        content_reviewed_at: row.try_get("content_reviewed_at")?,
        tags: json_rows(row.try_get("tags")?)?,
    }))
}

fn display_aliases(title: &str, aliases: Vec<Option<String>>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    aliases
        .into_iter()
        .flatten()
        .map(|alias| js::collapse_spaces(js::trim(&alias)))
        .filter(|alias| !alias.is_empty() && alias != title && seen.insert(alias.clone()))
        .collect()
}

/// The 308 `proxy.ts` sends: a relative `Location` with the query kept, the
/// same target in `Refresh`, and the target as the body.
pub(crate) fn permanent_redirect(path: &str, query: Option<&str>) -> Response {
    permanent_redirect_in(path, query, "ko")
}

/// The same for a page whose `Content-Language` is `language`.
fn permanent_redirect_in(path: &str, query: Option<&str>, language: &'static str) -> Response {
    redirect_in(StatusCode::PERMANENT_REDIRECT, path, query, language)
}

/// The 301 a merged loser gets (02 §5.2): the same shape as the 308.
fn moved_permanently_in(path: &str, query: Option<&str>, language: &'static str) -> Response {
    redirect_in(StatusCode::MOVED_PERMANENTLY, path, query, language)
}

fn redirect_in(
    status: StatusCode,
    path: &str,
    query: Option<&str>,
    language: &'static str,
) -> Response {
    let target = match query {
        Some(query) => match path.split_once('#') {
            Some((page, anchor)) => format!("{page}?{query}#{anchor}"),
            None => format!("{path}?{query}"),
        },
        None => path.to_owned(),
    };
    let header = |value: String| HeaderValue::from_str(&value).ok();
    let (Some(location), Some(refresh)) =
        (header(target.clone()), header(format!("0;url={target}")))
    else {
        // An encoded path and a query that arrived in a request line are
        // header text; this is unreachable, and a 404 is the safe answer.
        return StatusCode::NOT_FOUND.into_response();
    };
    // Built by hand: a `String` body would add a `Content-Type`, and this
    // redirect sends none.
    let mut response = Response::new(Body::from(target));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(LOCATION, location);
    headers.insert(HeaderName::from_static("refresh"), refresh);
    headers.insert(CONTENT_LANGUAGE, HeaderValue::from_static(language));
    response.extensions_mut().insert(AnsweredBeforeRouting);
    response
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    page_with(state, request, merge::merges()).await
}

/// The document, with `merges` as the merge list (the repository's, or a
/// test's fixture).
pub async fn page_with(state: AppState, request: Request, merges: &merge::Merges) -> Response {
    // The key as it was sent: the canonical check compares its encoding.
    let request_path = request.uri().path().to_owned();
    let query = request.uri().query().map(str::to_owned);
    let target = crate::pages::path_and_query(&request).to_owned();
    let key = request_path.strip_prefix("/memes/").unwrap_or_default();

    let requested_short_id = short_id_from_param(key);
    // A merged loser goes to its winner before its own row is read; a
    // winner that is not public leaves the request to the steps below.
    if let Some(winner) = merges.winner(&requested_short_id) {
        match load(&state.db, winner.to_owned()).await {
            Ok(Some(winner)) if winner.publishable() => {
                return moved_permanently_in(&winner.path(), query.as_deref(), "ko");
            }
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, "merge winner read failed"),
        }
        return not_found::response(&state.pages.site, &target);
    }
    let target_short_id = CANONICAL_ALIASES
        .iter()
        .find(|(alias, _)| *alias == requested_short_id)
        .map_or(requested_short_id.as_str(), |(_, target)| target);
    let meme = match load(&state.db, target_short_id.to_owned()).await {
        Ok(Some(meme)) => meme,
        // `proxy.ts`: a missing row is a 404 unless the key is one of the
        // editorial memes itself (an alias of one is not), which has its
        // own article at any key.
        Ok(None) => {
            if let Some(path) = super::documents::guides::context_for(&requested_short_id) {
                // This mapping is reversible. Never redirect an arbitrary
                // missing article or make a later publication unreachable.
                return redirect_in(StatusCode::FOUND, &path, query.as_deref(), "ko");
            }
            let curated = match curated::find(&requested_short_id) {
                Some(candidate) => {
                    match catalog_contains(&state.db, target_short_id.to_owned()).await {
                        Ok(false) => Some(candidate),
                        Ok(true) => None,
                        Err(error) => {
                            tracing::warn!(%error, "curated fallback existence check failed");
                            return crate::pages::error::response(&state.pages.site, &target);
                        }
                    }
                }
                None => None,
            };
            return match curated {
                Some(curated) => {
                    let site = &state.pages.site;
                    html_response(
                        StatusCode::OK,
                        document::page(site, &curated.head(site), &target, curated.article()),
                    )
                }
                None => not_found::response(&state.pages.site, &target),
            };
        }
        Err(error) => {
            tracing::warn!(%error, "meme document read failed");
            return crate::pages::error::response(&state.pages.site, &target);
        }
    };
    if let Some(path) = canonical_redirect_path(key, &meme.short_id, &meme.slug) {
        return permanent_redirect(&path, query.as_deref());
    }
    let mut meme = meme;
    // `getKoreanMediaSnapshot`: one malformed content row and the document
    // shows no media and no source.
    if meme.media.iter().any(|content| !content.is_valid(&meme.id)) {
        meme.media.clear();
        meme.contents.clear();
        meme.sources.clear();
        meme.media_unavailable = true;
    }
    let (publishable, indexed) = (meme.publishable(), meme.indexed());
    // `getReviewedMemeMediaSources`: without it no source is shown at all.
    let ledger = explore_previews::reviewed_media_sources(&state.db, &meme.id).await;
    let media = deliver(
        &meme,
        ledger.as_deref(),
        site_host(&state.pages.site.url),
        publishable,
    );
    revisions::apply(&mut meme);
    let original = translations::Original {
        id: &meme.id,
        short_id: &meme.short_id,
        slug: &meme.slug,
        updated_at: meme.updated_at.as_deref(),
        indexable: meme.depth().is_indexable(),
        publishable,
        indexed,
    };
    let (blocks, versions) = tokio::join!(
        sections::blocks(&state, &meme, &media.public_sources, meme.reviewed_at()),
        async {
            if meme.has_reviewed_translation {
                translations::versions(&state.db, &original).await
            } else {
                Vec::new()
            }
        },
    );
    render(&state, &meme, &target, media, &versions, blocks, indexed)
}

/// What `resolveMemeDelivery` decides for the document, drawn.
struct Media {
    ad_permission: bool,
    usage_video: Option<&'static super::records::Video>,
    /// `delivery.publicSources`.
    public_sources: Vec<SourceRow>,
    /// The original scene, or for a document that is not public the media
    /// slot it had (the "could not load" line, a picture, a player).
    scene: maud::Markup,
    /// The other scenes.
    other_scenes: maud::Markup,
    /// `representativeImageUrl`: the share card's photo and when it was stored.
    photo: Option<(String, Option<String>)>,
}

fn site_host(site_url: &str) -> String {
    url::Url::parse(site_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_lowercase))
        .unwrap_or_default()
}

/// `resolveMemeDelivery` for the document's contents.
fn resolve_delivery(
    meme: &MemeDocument,
    ledger: Option<&[crate::routes::public::meme_delivery::ReviewedMediaSource]>,
) -> crate::routes::public::meme_delivery::Delivery {
    use crate::routes::public::{csp_report, meme_delivery};
    let previews: Vec<_> = meme
        .media
        .iter()
        .map(embed::MediaContent::preview)
        .collect();
    meme_delivery::resolve(&previews, ledger, csp_report::now_ms())
}

/// `delivery.publicSources` and `delivery.sourceLinks` (the content links
/// first, then the sources): none without the reviewed-media lookup.
fn delivery_links(
    meme: &MemeDocument,
    delivery: &crate::routes::public::meme_delivery::Delivery,
    lookup_ok: bool,
) -> (Vec<SourceRow>, Vec<SourceRow>) {
    let public_sources = if lookup_ok {
        sources::source_links(meme.sources.iter().cloned(), &delivery.unavailable)
    } else {
        Vec::new()
    };
    // `sourceLinksWithContent([...sources, ...linkOnlySources], fallbackContents)`.
    let source_links = if lookup_ok {
        let contents = delivery.fallback_contents.iter().map(|index| SourceRow {
            source_url: meme.media[*index].url.clone(),
            platform: meme.media[*index].platform.clone(),
            ..SourceRow::default()
        });
        let link_only = delivery
            .link_only_sources
            .iter()
            .map(|(url, platform)| SourceRow {
                source_url: Some(url.clone()),
                platform: Some(platform.clone()),
                ..SourceRow::default()
            });
        sources::source_links(
            meme.sources
                .iter()
                .cloned()
                .chain(contents)
                .chain(link_only),
            &delivery.unavailable,
        )
    } else {
        Vec::new()
    };
    (public_sources, source_links)
}

/// `publishable` is `meme.publishable()`: such a document opens with its
/// verified YouTube video (02 §6.2) and never with a picture — not even the
/// phrase card a document that is not public may still show.
fn deliver(
    meme: &MemeDocument,
    ledger: Option<&[crate::routes::public::meme_delivery::ReviewedMediaSource]>,
    site_host: String,
    publishable: bool,
) -> Media {
    let delivery = resolve_delivery(meme, ledger);
    let lookup_ok = ledger.is_some();
    let (public_sources, source_links) = delivery_links(meme, &delivery, lookup_ok);
    let representative = delivery.representative.map(|index| &meme.media[index]);
    let embeddable: Vec<&embed::MediaContent> = delivery
        .embeddable
        .iter()
        .map(|index| &meme.media[*index])
        .collect();
    let house = meme.is_house_original();
    if publishable && !house {
        // Without an embeddable video (a ledger that refuses it) there is
        // no scene rather than a stand-in.
        let video = embed::scene_video(&embeddable, representative);
        let others = video
            .map(|v| embed::other_scenes(&embeddable, v))
            .unwrap_or_default();
        let now_ms = crate::routes::public::csp_report::now_ms();
        let ad_permission = video.is_some()
            && ledger.is_some_and(|sources| {
                video
                    .into_iter()
                    .chain(others.iter().copied())
                    .all(|content| {
                        crate::routes::public::meme_delivery::video_with_ad_permission(
                            &content.preview(),
                            sources,
                            now_ms,
                        )
                    })
            });
        return Media {
            ad_permission,
            usage_video: super::records::video(&meme.short_id).filter(|v| {
                lookup_ok
                    && embeddable
                        .iter()
                        .any(|c| c.content_id.as_ref() == Some(&v.id))
                    && ledger.is_some_and(|entries| {
                        entries.iter().any(|entry| {
                            entry.external_id.as_ref() == Some(&v.id)
                                && entry.review_state == "approved"
                                && entry.removed_at.is_none()
                                && entry.public_status.as_deref() == Some("public")
                        })
                    })
            }),
            photo: embed::share_photo(video, delivery.embedding_allowed, lookup_ok, &site_host),
            scene: video.map_or_else(maud::Markup::default, |video| {
                embed::scene(&embed::Scene {
                    content: video,
                    title: &meme.title,
                    short_id: &meme.short_id,
                    channel: embed::channel(video, &public_sources),
                    locale: "ko",
                })
            }),
            other_scenes: embed::related_videos(&others, &meme.title, &meme.short_id),
            public_sources,
        };
    }
    let fallback = preferred_source_url(&source_links);
    // A historical clip is a citation, not a promise that a player works.
    let archived = revisions::get(meme).is_some_and(|r| r.archive_source);
    let shown = house
        || (!meme.media_unavailable
            && !delivery.ambiguous
            && (!archived || representative.is_some()));
    let slot = maud::html! {
        @if meme.media_unavailable {
            p role="status" class="text-sm text-muted" { "영상과 출처를 일시적으로 불러오지 못했어요." }
        }
        @if shown {
            section aria-label=(if representative.and_then(|c| c.is_representative).unwrap_or(true) { "대표 콘텐츠" } else { "관련 콘텐츠" }) {
                @if house {
                    (house::visual(&meme.title, &meme.summary))
                } @else {
                    (embed::embed(&embed::Embed {
                        content: representative,
                        fallback_source_url: fallback.as_deref(),
                        fallback_reason: delivery.fallback_reason,
                        embedding_allowed: delivery.embedding_allowed,
                        title: &meme.title,
                        representative: representative.and_then(|c| c.is_representative).unwrap_or(true),
                        category: Some(&meme.category),
                        origin_year: sources::definite_year(
                            meme.origin_year,
                            &meme.year_precision,
                        ),
                        locale: "ko",
                        short_id: Some(&meme.short_id),
                    }))
                }
            }
        }
    };
    Media {
        ad_permission: false,
        usage_video: None,
        photo: embed::share_photo(
            representative,
            delivery.embedding_allowed,
            lookup_ok,
            &site_host,
        ),
        other_scenes: embed::related_videos(
            &embed::select_related(&embeddable, representative),
            &meme.title,
            &meme.short_id,
        ),
        public_sources,
        scene: slot,
    }
}

/// The share card's `?v`: its first publication and content review (02
/// §4.8), never `updated_at`, mixed with the photo.
fn share_version(meme: &MemeDocument, photo: Option<&(String, Option<String>)>) -> u64 {
    let ms = |value: Option<&str>| value.and_then(crate::routes::public::js_date::parse_ms);
    share_version_of(
        &[ms(meme.published_at.as_deref()), ms(meme.reviewed_at())],
        photo,
    )
}

/// `shareCacheVersion({ timestamps: [...times, photo.updatedAt], imageUrl })`.
fn share_version_of(times: &[Option<i64>], photo: Option<&(String, Option<String>)>) -> u64 {
    use sha2::{Digest, Sha256};
    let photo_ms = photo
        .and_then(|(_, created)| created.as_deref())
        .and_then(crate::routes::public::js_date::parse_ms);
    let newest = times.iter().copied().chain([photo_ms]).flatten().max();
    let time = u64::try_from(newest.unwrap_or(0).max(0)).unwrap_or_default();
    let mix = photo.map_or(0, |(url, _)| {
        Sha256::digest(url.as_bytes())[..6]
            .iter()
            .fold(0u64, |value, byte| (value << 8) | u64::from(*byte))
    });
    time ^ mix
}

/// `new URLSearchParams(query)` of a path and query as received.
fn query_pairs_of(target: &str) -> Vec<(String, String)> {
    let query = target
        .split_once('?')
        .map(|(_, query)| query)
        .unwrap_or_default();
    url::form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect()
}

/// `target` is the request's path and query, as received; `versions` the
/// currently reviewed versions; `indexed` the indexing rule
/// (`MemeDocument::indexed`).
fn render(
    state: &AppState,
    meme: &MemeDocument,
    target: &str,
    media: Media,
    versions: &[translations::Version],
    blocks: sections::Blocks,
    indexed: bool,
) -> Response {
    let site = &state.pages.site;
    let path = meme.path();
    let depth = meme.depth();
    let essay = blocks.essay;
    // Editorial review never grants an ad placement. Keep the same exclusion
    // when a source changes and the page briefly falls back to the archive.
    let (after_meaning, before_related) = meme.ad_eligibility(
        &depth,
        indexed && media.ad_permission && super::essays::find(&meme.short_id).is_none(),
    );

    let usage_examples = parse_usage_examples(&meme.usage_examples);
    let review = records::Recorded::from_examples(&meme.short_id, &usage_examples);
    let conversation = records::article_conversation(
        &meme.short_id,
        &meme.title,
        meme.safety_level == "red",
        review.is_some(),
    );
    let reviewed = essay
        .map(|e| e.reviewed.as_str())
        .or_else(|| meme.reviewed_at());
    let head = Head {
        title: if let Some(e) = essay {
            format!("{} 뜻과 유래 — {}", e.title, e.headline)
        } else if meme.safety_level == "red" {
            format!("{} — 경위와 주의점", meme.title)
        } else if meme.is_curated_clip() {
            format!("{} — 클립의 맥락과 출처", meme.title)
        } else if meme.doc_class == "event" {
            format!("{} — 배경과 기록", meme.title)
        } else {
            seo::title(&meme.title, meme.is_house_original())
        },
        description: Some(essay.map(|e| e.lead.clone()).unwrap_or_else(|| {
            seo::description(&seo::DescriptionInput {
                title: &meme.title,
                summary: &meme.summary,
                meaning: &meme.description,
                origin_year: meme.origin_year,
                year_precision: &meme.year_precision,
                safety_level: &meme.safety_level,
                usage_example_count: if conversation.is_some() {
                    1
                } else {
                    usage_examples
                        .iter()
                        .filter(|example| example.record.is_none())
                        .count()
                },
                has_origin: !js::trim(&meme.origin).is_empty(),
                has_caution: meme
                    .caution
                    .as_deref()
                    .is_some_and(|caution| !js::trim(caution).is_empty()),
                house_original: meme.is_house_original(),
            })
        })),
        robots: (!indexed).then_some(NOINDEX_FOLLOW),
        // Korean, the translations that pass the edition gate in the order
        // they were read, and `x-default`: the Korean original (02 §8.4).
        languages: std::iter::once(("ko".to_owned(), path.clone()))
            .chain(
                versions
                    .iter()
                    .filter(|version| version.indexed)
                    .map(|version| (version.hreflang.to_owned(), version.path.clone())),
            )
            .chain([("x-default".to_owned(), path.clone())])
            .collect(),
        og_alternates: versions
            .iter()
            .filter(|version| version.indexed)
            .map(|version| version.open_graph)
            .collect(),
        // Same-entry navigation reuses the actual edition gate. A linked
        // translation can be navigable even when it is not indexed.
        entry_languages: versions
            .iter()
            .filter(|version| version.linked && version.code == "en")
            .map(|version| (version.code.to_owned(), version.path.clone()))
            .collect(),
        image: Some(if essay.is_some() {
            ShareImage::site_default(site)
        } else {
            ShareImage {
                url: site.absolute(&format!(
                    "{path}/{SHARE_CARD_SUFFIX}?v={}",
                    share_version(meme, media.photo.as_ref())
                )),
                mime: None,
                alt: meme.title.clone(),
            }
        }),
        canonical: Some(path.clone()),
        // The loader comes with the first slot's eligibility (02 §9, L4 table).
        ads: after_meaning.then_some(ads::Page::Detail),
        ..Head::default()
    };

    let term = MemeTerm {
        name: &meme.title,
        aliases: &meme.aliases,
        summary: essay.map_or(&meme.summary, |e| &e.lead),
        description: essay.map_or(&meme.description, |e| &e.lead),
        path: &path,
        category: &meme.category,
        published_at: meme.published_at.as_deref(),
        // Only visible editorial changes, never an unrelated operational update.
        updated_at: records::latest_revision(reviewed, conversation),
        sources: &media.public_sources,
        edition: None,
    };
    let json_ld = html! {
        // A document that is not indexed does not present itself as a
        // finished dictionary entry in structured data either.
        @if indexed {
            (json_ld::meme_web_page(site, &term, OffsetDateTime::now_utc()))
            (json_ld::meme_defined_term(site, &term))
        }
        (json_ld::meme_breadcrumb(site, &term))
    };
    let main = view::main(&view::DetailView {
        meme,
        conversation,
        review,
        path: &path,
        usage_examples: &usage_examples,
        usage_video: media.usage_video,
        json_ld,
        context_nav: context_nav::nav(&query_pairs_of(target)),
        scene: media.scene,
        other_scenes: media.other_scenes,
        slots: (
            ads::slot(site, Placement::DetailAfterMeaning, after_meaning),
            ads::slot(site, Placement::DetailBeforeRelated, before_related),
        ),
        blocks,
    });
    html_response(StatusCode::OK, document::page(site, &head, target, main))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use unicode_normalization::UnicodeNormalization;

    #[test]
    fn short_id_is_what_precedes_the_first_dash_of_the_decoded_key() {
        assert_eq!(short_id_from_param("wk36uaq4-ai-slop"), "wk36uaq4");
        assert_eq!(short_id_from_param("wk36uaq4"), "wk36uaq4");
        assert_eq!(short_id_from_param("wk36uaq4%2Dai"), "wk36uaq4");
        // A malformed escape: the raw key is split, as in the `catch`.
        assert_eq!(short_id_from_param("ab%zz-x"), "ab%zz");
        assert_eq!(short_id_from_param("%ff-x"), "%ff");
        assert_eq!(short_id_from_param(""), "");
    }

    #[test]
    fn only_the_exact_canonical_key_is_not_redirected() {
        let path = |key: &str| canonical_redirect_path(key, "pgkor003", "중꺾마 정신");
        let canonical = "/memes/pgkor003-%EC%A4%91%EA%BA%BE%EB%A7%88%20%EC%A0%95%EC%8B%A0";

        assert_eq!(
            path("pgkor003-%EC%A4%91%EA%BA%BE%EB%A7%88%20%EC%A0%95%EC%8B%A0"),
            None
        );
        assert_eq!(path("pgkor003-중꺾마 정신"), None);
        // A bare id, a stale slug, lowercase escapes and an escaped dash.
        for key in [
            "pgkor003",
            "pgkor003-old-slug",
            "pgkor003-%ec%a4%91%ea%ba%be%eb%a7%88%20%ec%a0%95%ec%8b%a0",
            "pgkor003%2D%EC%A4%91%EA%BA%BE%EB%A7%88%20%EC%A0%95%EC%8B%A0",
        ] {
            assert_eq!(path(key).as_deref(), Some(canonical), "{key}");
        }
        // A slug stored decomposed (NFD) has one composed canonical path.
        let decomposed: String = "중꺾마 정신".nfd().collect();
        assert_ne!(decomposed, "중꺾마 정신");
        assert_eq!(
            canonical_redirect_path("pgkor003", "pgkor003", &decomposed).as_deref(),
            Some(canonical)
        );
    }

    #[test]
    fn usage_examples_keep_valid_entries_and_at_most_three() {
        let parsed = parse_usage_examples(&json!([
            {"situation": " 회의 ", "text": " 예문 "},
            {"situation": "", "text": "상황 없음"},
            {"situation": "대화", "dialogue": [
                {"speaker": "팀장", "line": "끝났나요?"},
                {"speaker": " 나 ", "line": " 거의요 "},
                {"speaker": "", "line": "말한 사람 없음"}]},
            "문자열",
            {"situation": "셋째", "text": "c"},
            {"situation": "넷째", "text": "d"},
        ]));

        assert_eq!(parsed.len(), 3);
        assert_eq!(
            (parsed[0].situation.as_str(), parsed[0].text.as_str()),
            ("회의", "예문")
        );
        // No text of its own: the line of "나" stands for the example.
        assert_eq!(parsed[1].text, "거의요");
        assert_eq!(parsed[1].dialogue.len(), 2);
        assert_eq!(parsed[2].situation, "셋째");
        assert!(parse_usage_examples(&json!({"situation": "객체"})).is_empty());
        assert!(parsed.iter().all(|example| example.record.is_none()));
        assert!(parse_usage_examples(&Value::Null).is_empty());
    }

    #[test]
    fn a_usage_record_needs_a_public_link_and_a_real_day() {
        let entry = |url: &str, day: &str, place: &str| {
            json!({"situation": "제목", "text": "아직 배고프다", "source_url": url,
                   "observed_on": day, "place": place})
        };
        let today = (OffsetDateTime::now_utc() + KOREA_AHEAD).date().to_string();
        let parsed = parse_usage_examples(&json!([
            entry(
                "https://www.osen.co.kr/article/G1",
                "2025-05-08",
                " OSEN 야구 기사 "
            ),
            entry("https://arca.live/b/x/1", "2026-11-04", ""),
            // Today in Korea, which may still be tomorrow in UTC.
            entry("https://arca.live/b/x/2", &today, ""),
        ]));
        assert_eq!(parsed.len(), 3);
        let record = parsed[0].record.as_ref().expect("a record");
        assert_eq!(record.url, "https://www.osen.co.kr/article/G1");
        assert_eq!(record.observed_on, "2025-05-08");
        assert_eq!(record.place, "OSEN 야구 기사");
        // Without a place, the site's own name.
        assert_eq!(parsed[1].record.as_ref().unwrap().place, "arca.live");

        // A named source that cannot be checked is neither a record nor an
        // invented example.
        for bad in [
            entry("javascript:alert(1)", "2025-05-08", ""),
            entry("http://localhost/1", "2025-05-08", ""),
            entry("https://arca.live/b/x/1", "2025-13-40", ""),
            entry("https://arca.live/b/x/1", "2999-01-01", ""),
            entry("https://arca.live/b/x/1", "", ""),
        ] {
            assert!(parse_usage_examples(&json!([bad])).is_empty(), "{bad}");
        }

        // Records do not use up the places of the invented ones.
        let mut many = vec![entry("https://arca.live/b/x/1", "2026-11-04", ""); 12];
        many.extend(vec![json!({"situation": "예", "text": "예"}); 5]);
        let parsed = parse_usage_examples(&json!(many));
        assert_eq!(parsed.iter().filter(|e| e.record.is_some()).count(), 10);
        assert_eq!(parsed.iter().filter(|e| e.record.is_none()).count(), 3);
    }

    #[test]
    fn the_fallback_link_prefers_an_original_over_a_wiki() {
        let source = |url: &str, hidden: bool| SourceRow {
            source_url: Some(url.to_owned()),
            hidden_from_public: Some(hidden),
            ..SourceRow::default()
        };
        let wiki = source("https://namu.wiki/w/x", false);
        let news = source("https://news.example.org/a", false);
        let hidden = source("https://hidden.example.org/", true);

        assert_eq!(
            preferred_source_url(&[wiki.clone(), news]).as_deref(),
            Some("https://news.example.org/a")
        );
        assert_eq!(
            preferred_source_url(&[hidden, wiki]).as_deref(),
            Some("https://namu.wiki/w/x")
        );
        assert_eq!(preferred_source_url(&[]), None);
    }

    #[test]
    fn the_share_version_mixes_the_photo_into_the_newer_clock() {
        // `shareCacheVersion` of lib/share-version.ts for these values (Node).
        let photo = (
            "https://i.ytimg.com/vi/pgvid012aaa/hqdefault.jpg".to_owned(),
            Some("2026-10-05T01:00:00+00:00".to_owned()),
        );
        assert_eq!(
            share_version_of(&[Some(1_791_244_800_000)], Some(&photo)),
            262_826_428_015_429
        );
        assert_eq!(
            share_version_of(&[Some(1_791_244_800_000), None], None),
            1_791_244_800_000
        );
    }

    fn document() -> MemeDocument {
        MemeDocument {
            id: "00000000-0000-4000-8000-000000000001".to_owned(),
            short_id: "pt000001".to_owned(),
            slug: "x".to_owned(),
            title: "밈".to_owned(),
            aliases: Vec::new(),
            summary: "한 줄 뜻".to_owned(),
            description: "가".repeat(400),
            origin: String::new(),
            usage_note: None,
            caution: None,
            usage_examples: Value::Null,
            category: "phrase".to_owned(),
            origin_year: None,
            year_precision: "year".to_owned(),
            safety_level: "green".to_owned(),
            moderation_status: "approved".to_owned(),
            doc_class: "meme".to_owned(),
            origin_kind: "catalog".to_owned(),
            published_at: Some("2026-07-10T00:00:00+00:00".to_owned()),
            updated_at: Some("2026-11-30T00:00:00+00:00".to_owned()),
            sources: vec![SourceRow {
                source_url: Some("https://news.example.org/a".to_owned()),
                ..SourceRow::default()
            }],
            contents: Vec::new(),
            media: Vec::new(),
            media_unavailable: false,
            tag_count: 0,
            has_reviewed_translation: false,
            sentiment: "neutral".to_owned(),
            usage_context: Value::Null,
            safety_reviewed_at: None,
            content_reviewed_at: None,
            tags: Vec::new(),
        }
    }

    #[test]
    fn production_provenance_does_not_turn_a_curated_clip_into_house_art() {
        let mut meme = document();
        meme.origin_kind = "house_original".into();
        assert!(meme.is_curated_clip());
        assert!(!meme.is_house_original());
        meme.sources[0].source_url = Some("https://catchmeme.com/memes/example".into());
        meme.sources[0].platform = Some("catchmeme".into());
        assert!(meme.is_house_original());
        meme.sources[0].hidden_from_public = Some(true);
        assert!(!meme.is_house_original());
        assert!(!meme.is_curated_clip());
    }

    #[test]
    fn the_review_date_is_shown_only_from_the_first_publication_on() {
        let reviewed = |value: Option<&str>| MemeDocument {
            content_reviewed_at: value.map(str::to_owned),
            ..document()
        };
        assert_eq!(
            reviewed(Some("2026-11-25T16:00:00+00:00")).reviewed_at(),
            Some("2026-11-25T16:00:00+00:00")
        );
        assert_eq!(reviewed(None).reviewed_at(), None);
        assert_eq!(
            reviewed(Some("2026-07-09T00:00:00+00:00")).reviewed_at(),
            None
        );
        assert_eq!(reviewed(Some("not a date")).reviewed_at(), None);
        // `updated_at` never stands in for it.
        assert_eq!(
            document().updated_at.is_some(),
            document().reviewed_at().is_none()
        );
    }

    #[test]
    fn slots_follow_the_signal_the_meaning_and_the_prose() {
        let depth = |prose_chars| ContentDepth {
            score: 9,
            prose_chars,
            origin_chars: 0,
            usage_example_count: 0,
            source_count: 1,
        };
        let meme = document();
        assert_eq!(meme.ad_eligibility(&depth(600), true), (true, true));
        assert_eq!(meme.ad_eligibility(&depth(599), true), (true, false));
        assert_eq!(meme.ad_eligibility(&depth(600), false), (false, false));
        let red = MemeDocument {
            safety_level: "red".to_owned(),
            ..document()
        };
        assert_eq!(red.ad_eligibility(&depth(900), true), (false, false));
        let short = |chars| MemeDocument {
            description: "가".repeat(chars),
            ..document()
        };
        assert_eq!(short(149).ad_eligibility(&depth(900), true), (false, false));
        assert_eq!(short(150).ad_eligibility(&depth(900), true), (true, true));
    }

    #[test]
    fn a_redirect_keeps_the_query_and_repeats_the_target() {
        let response = permanent_redirect("/memes/abc-x", Some("a=1&b=%ED%95%9C"));
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(response.headers()[LOCATION], "/memes/abc-x?a=1&b=%ED%95%9C");
        assert_eq!(
            response.headers()["refresh"],
            "0;url=/memes/abc-x?a=1&b=%ED%95%9C"
        );
        assert_eq!(response.headers()["content-language"], "ko");
    }
}
