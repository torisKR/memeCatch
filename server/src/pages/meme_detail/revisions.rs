//! Public editorial corrections for the Korean archive. Keep the old
//! workflow flag and the original evidence intact. A title or source change
//! retires the correction, so it cannot overwrite a replacement on that ID.

use super::MemeDocument;
use crate::pages::content_depth::is_public_display_source;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub(super) struct Reference {
    pub href: String,
    pub publisher: String,
    pub title: String,
}

#[derive(Deserialize)]
pub(super) struct Revision {
    pub title: String,
    pub source: String,
    pub archive_source: bool,
    previous_summary: String,
    summary: String,
    description: String,
    origin: String,
    usage: String,
    caution: String,
    pub reference: Option<Reference>,
}

const REVISION_TIME: &str = "2026-12-27T05:04:00+09:00";
static REVIEW_DATE: LazyLock<time::OffsetDateTime> =
    LazyLock::new(|| crate::pages::dates::parse(REVISION_TIME).expect("article review timestamp"));
static REVISIONS: LazyLock<HashMap<String, Revision>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/editorial/article-revisions.json"
    ))
    .expect("valid article revisions")
});

/// List and share cards have a subset of the article's fields. Only
/// replace the exact previously reviewed string on that document.
pub(crate) fn summary<'a>(id: &str, text: &'a str) -> &'a str {
    REVISIONS
        .get(id)
        .filter(|r| r.previous_summary == text)
        .map_or(text, |r| r.summary.as_str())
}

pub(super) fn get(meme: &MemeDocument) -> Option<&'static Revision> {
    // Retire this dated correction when a newer editor has reviewed the row.
    if meme
        .content_reviewed_at
        .as_deref()
        .and_then(crate::pages::dates::parse)
        .is_some_and(|date| date.unix_timestamp() > REVIEW_DATE.unix_timestamp())
    {
        return None;
    }
    REVISIONS.get(&meme.short_id).filter(|r| {
        meme.title == r.title
            && (meme.summary == r.previous_summary || meme.summary == r.summary)
            && (!r.archive_source || meme.is_curated_clip())
            && meme.sources.iter().any(|s| {
                is_public_display_source(s) && s.source_url.as_deref() == Some(r.source.as_str())
            })
    })
}

/// Apply copy only after the original record has passed its own publication,
/// indexing and media checks. New prose is not new permission.
pub(super) fn apply(meme: &mut MemeDocument) {
    if let Some(r) = get(meme) {
        meme.summary.clone_from(&r.summary);
        meme.description.clone_from(&r.description);
        meme.origin.clone_from(&r.origin);
        meme.usage_note = Some(r.usage.clone());
        meme.caution = Some(r.caution.clone());
        meme.content_reviewed_at = Some(REVISION_TIME.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_alternate_evidence_is_distinct_and_explicit() {
        assert!(!REVISIONS.is_empty());
        for (id, item) in REVISIONS.iter() {
            assert_eq!(id.len(), 8);
            assert_eq!(summary(id, &item.previous_summary), item.summary);
            assert_eq!(summary(id, "changed"), "changed");
            assert!(!item.archive_source || item.reference.is_some());
            assert!(!item.usage.is_empty() && !item.caution.is_empty());
            if let Some(r) = item.reference.as_ref() {
                assert_ne!(r.href, item.source);
                assert!(r.href.starts_with("https://") && !r.publisher.is_empty());
            } else {
                assert!(item.source.starts_with("https://catchmeme.com/memes/"));
            }
        }
    }
}
