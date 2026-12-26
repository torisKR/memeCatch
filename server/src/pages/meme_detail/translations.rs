//! `listIndexableLocalizedMemes(meme)` of lib/meme-translations.ts, as the
//! Korean meme page's metadata reads it: the reviewed translations that are
//! current (written from this revision of the meme) and complete. The page
//! links those of the four SEO languages with hreflang and Open Graph.
//!
//! The rows are read for each document (`PLAN.md` B3).

use sqlx::Row;

use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::content_depth::{LocalizedText, localized_prose_chars};
use crate::routes::public::js_date;
use crate::routes::public::{js, labels::meme_path};

/// A translation is indexed with at least this much prose of its own
/// language: `MIN_PROSE_CHARS_INDEX` of `content_depth.rs`, the Korean
/// index bar (02 §4.6-3).
pub const LOCALIZED_MIN_PROSE_CHARS: usize = 250;

/// `fetchReviewedTranslationRows`, the columns the pages use.
const REVIEWED: &str = "\
select meme_id::text as meme_id, locale, status, localized_slug, title, summary, description, origin, \
       aliases, usage_note, caution, usage_examples::text as usage_examples, \
       to_json(source_updated_at) #>> '{}' as source_updated_at, \
       to_json(updated_at) #>> '{}' as updated_at \
  from public.meme_translations where meme_id = $1::uuid and status = 'reviewed'";

/// `SEO_LOCALE_CONFIG` of lib/i18n-routing.ts for the four languages a
/// meme document is translated into: hreflang and Open Graph locale.
const SEO_LOCALES: [(&str, &str, &str); 4] = [
    ("en", "en", "en_US"),
    ("ja", "ja", "ja_JP"),
    ("zh", "zh-Hans", "zh_CN"),
    ("zh-tw", "zh-Hant", "zh_TW"),
];

/// A translation the page links.
#[derive(Debug, PartialEq, Eq)]
pub struct Version {
    /// The edition: `en`, `ja`, `zh`, `zh-tw`.
    pub code: &'static str,
    pub hreflang: &'static str,
    pub open_graph: &'static str,
    /// `localizedMemePath(locale, short_id, slug)`.
    pub path: String,
    /// It passes the edition gate (02 §4.6): the Korean document is
    /// publishable and the translation has enough prose. Only such a
    /// translation is linked from the others.
    pub linked: bool,
    /// Linked, and the Korean document passes the indexing rule: indexed and
    /// paired with hreflang. Another is served with `noindex, follow`.
    pub indexed: bool,
}

/// The Korean row a translation must have been written from.
pub struct Original<'a> {
    pub id: &'a str,
    pub short_id: &'a str,
    pub slug: &'a str,
    pub updated_at: Option<&'a str>,
    /// The Korean document passes the index test: without it no
    /// translation is served.
    pub indexable: bool,
    /// The Korean document passes the publication rule (02 §4.1).
    pub publishable: bool,
    /// It passes the indexing rule (`MemeDocument::indexed`).
    pub indexed: bool,
}

/// One reviewed `meme_translations` row.
pub struct Stored {
    pub meme_id: String,
    pub locale: String,
    pub status: String,
    pub localized_slug: String,
    /// Title, summary, description and origin.
    pub texts: [String; 4],
    pub aliases: Vec<String>,
    pub usage_note: Option<String>,
    pub caution: Option<String>,
    pub usage_examples: serde_json::Value,
    pub source_updated_at: Option<String>,
    /// As Postgres writes a `timestamptz` into JSON.
    pub updated_at: Option<String>,
}

impl Stored {
    /// The localized slug, or the Korean one when it is blank.
    pub fn slug<'a>(&'a self, korean: &'a str) -> &'a str {
        match js::trim(&self.localized_slug) {
            "" => korean,
            slug => slug,
        }
    }

    /// The translation's prose in its own language (02 §4.6-3).
    pub fn prose_chars(&self) -> usize {
        localized_prose_chars(&LocalizedText {
            description: &self.texts[2],
            origin: &self.texts[3],
            usage_note: self.usage_note.as_deref(),
            caution: self.caution.as_deref(),
            usage_examples: &self.usage_examples,
        })
    }
}

/// `isSameStoredRevision`: the same instant at JavaScript's millisecond precision.
fn same_revision(left: Option<&str>, right: Option<&str>) -> bool {
    let ms = |value: Option<&str>| value.and_then(js_date::parse_ms);
    ms(left).is_some() && ms(left) == ms(right)
}

/// `overlayMemeTranslation` then `isIndexableLocalizedMeme`, for one row.
pub fn version(original: &Original<'_>, row: &Stored) -> Option<Version> {
    let (code, hreflang, open_graph) = SEO_LOCALES
        .iter()
        .find(|(code, _, _)| *code == row.locale)?;
    let current = row.meme_id == original.id
        && row.status == "reviewed"
        && same_revision(row.source_updated_at.as_deref(), original.updated_at)
        && row.texts.iter().all(|text| !js::trim(text).is_empty())
        && original.indexable;
    if !current {
        return None;
    }
    let linked = original.publishable && row.prose_chars() >= LOCALIZED_MIN_PROSE_CHARS;
    Some(Version {
        code,
        hreflang,
        open_graph,
        path: format!(
            "/{}{}",
            row.locale,
            meme_path(original.short_id, row.slug(original.slug))
        ),
        linked,
        indexed: linked && original.indexed,
    })
}

/// The linked translations, in the order Postgres returns the rows. Empty
/// when the read fails (`MemeCatalogUnavailableError` is an empty list) or
/// the Korean document is not indexable (no alternates then).
pub async fn versions(db: &Db, original: &Original<'_>) -> Vec<Version> {
    if !original.indexable {
        return Vec::new();
    }
    let Ok(rows) = reviewed(db, original.id).await else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| version(original, row))
        .collect()
}

/// `fetchReviewedTranslationRows(memeId)`: every reviewed translation of the
/// meme, in the order Postgres returns them.
pub async fn reviewed(db: &Db, meme_id: &str) -> Result<Vec<Stored>, sqlx::Error> {
    let id = meme_id.to_owned();
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move { sqlx::query(REVIEWED).bind(id).fetch_all(tx).await })
        })
        .await?;
    rows.iter()
        .map(|row| {
            let text = |name: &str| -> Result<String, sqlx::Error> {
                Ok(row.try_get::<Option<String>, _>(name)?.unwrap_or_default())
            };
            let title = text("title")?;
            Ok(Stored {
                meme_id: text("meme_id")?,
                locale: text("locale")?,
                status: text("status")?,
                localized_slug: text("localized_slug")?,
                aliases: super::display_aliases(&title, row.try_get("aliases")?),
                texts: [
                    title,
                    text("summary")?,
                    text("description")?,
                    text("origin")?,
                ],
                usage_note: row.try_get("usage_note")?,
                caution: row.try_get("caution")?,
                usage_examples: row
                    .try_get::<Option<String>, _>("usage_examples")?
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or(serde_json::Value::Null),
                source_updated_at: row.try_get("source_updated_at")?,
                updated_at: row.try_get("updated_at")?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(locale: &str, source: &str, origin: &str) -> Stored {
        Stored {
            meme_id: "m".to_owned(),
            locale: locale.to_owned(),
            status: "reviewed".to_owned(),
            localized_slug: " passport ".to_owned(),
            texts: [
                "t".to_owned(),
                "s".to_owned(),
                "d".to_owned(),
                origin.to_owned(),
            ],
            usage_note: None,
            aliases: Vec::new(),
            caution: None,
            usage_examples: serde_json::Value::Null,
            source_updated_at: Some(source.to_owned()),
            updated_at: None,
        }
    }

    #[test]
    fn only_a_current_complete_translation_of_an_indexable_document_is_linked() {
        let original = Original {
            id: "m",
            short_id: "pgpas006",
            slug: "parity-passport",
            updated_at: Some("2026-07-02T00:00:00+00:00"),
            indexable: true,
            publishable: true,
            indexed: true,
        };
        assert_eq!(
            version(
                &original,
                &row("zh-tw", "2026-07-02T00:00:00.000123+00:00", "o")
            ),
            Some(Version {
                code: "zh-tw",
                hreflang: "zh-Hant",
                open_graph: "zh_TW",
                path: "/zh-tw/memes/pgpas006-passport".to_owned(),
                // Two characters of prose: served, not linked.
                linked: false,
                indexed: false,
            })
        );
        assert_eq!(
            version(&original, &row("en", "2026-06-01T00:00:00+00:00", "o")),
            None
        );
        assert_eq!(
            version(&original, &row("en", "2026-07-02T00:00:00+00:00", " ")),
            None
        );
        assert_eq!(
            version(&original, &row("ar", "2026-07-02T00:00:00+00:00", "o")),
            None
        );
        let thin = Original {
            indexable: false,
            ..original
        };
        assert_eq!(
            version(&thin, &row("en", "2026-07-02T00:00:00+00:00", "o")),
            None
        );
    }

    #[test]
    fn a_translation_is_indexed_from_250_characters_of_a_publishable_document() {
        let original = Original {
            id: "m",
            short_id: "pgpas006",
            slug: "parity-passport",
            updated_at: Some("2026-07-02T00:00:00+00:00"),
            indexable: true,
            publishable: true,
            indexed: true,
        };
        let with_prose = |chars: usize| Stored {
            usage_note: Some("n".repeat(chars - 2)),
            ..row("en", "2026-07-02T00:00:00+00:00", "o")
        };
        // "d" and "o" are the other two characters.
        let gate = |original: &Original<'_>, chars| {
            version(original, &with_prose(chars)).map(|version| (version.linked, version.indexed))
        };
        assert_eq!(gate(&original, 249), Some((false, false)));
        assert_eq!(gate(&original, 250), Some((true, true)));
        let unrecorded = Original {
            indexed: false,
            ..original
        };
        assert_eq!(gate(&unrecorded, 250), Some((true, false)));
        let unpublished = Original {
            publishable: false,
            ..original
        };
        assert_eq!(gate(&unpublished, 400), Some((false, false)));
    }
}
