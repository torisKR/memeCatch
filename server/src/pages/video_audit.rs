//! Editorial decisions for YouTube and Shorts, shared by the public gate and readers.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::routes::public::meme_delivery::{is_youtube_id, normalize_source_url};

#[derive(Deserialize)]
pub(crate) struct VideoTitle {
    pub title: String,
    pub channel: String,
}

#[derive(Deserialize)]
pub(crate) struct Audit {
    version: u32,
    checked_at: Option<String>,
    excluded: BTreeMap<String, String>,
    titles: BTreeMap<String, VideoTitle>,
}

pub(crate) const JSON: &str =
    include_str!("../../../data/editorial/2026-12-renewal/video-audit.json");

pub(crate) static AUDIT: LazyLock<Audit> =
    LazyLock::new(|| Audit::parse(JSON).expect("video-audit.json uses the version 1 contract"));

/// A YouTube ID has the same audit key for an ordinary video and a Short.
pub(crate) fn video_key(id: &str) -> Option<String> {
    is_youtube_id(id).then(|| format!("youtube:{id}"))
}

pub(crate) fn url_id(url: &str) -> Option<String> {
    normalize_source_url(url)
        .filter(|source| matches!(source.platform, "youtube" | "youtube_shorts"))
        .map(|source| source.external_id)
}

impl Audit {
    pub(crate) fn parse(data: &str) -> Option<Self> {
        let audit: Self = serde_json::from_str(data).ok()?;
        let valid_key = |key: &String| key.strip_prefix("youtube:").is_some_and(is_youtube_id);
        let valid_date = audit.checked_at.as_deref().is_none_or(|date| {
            date.len() == 10
                && time::Date::parse(
                    date,
                    &time::format_description::well_known::Iso8601::DEFAULT,
                )
                .is_ok()
        });
        (audit.version == 1
            && valid_date
            && audit
                .excluded
                .iter()
                .all(|(key, reason)| valid_key(key) && !reason.trim().is_empty())
            && audit.titles.iter().all(|(key, details)| {
                valid_key(key)
                    && !details.title.trim().is_empty()
                    && !details.channel.trim().is_empty()
            }))
        .then_some(audit)
    }

    pub(crate) fn excludes(&self, id: &str) -> bool {
        video_key(id).is_some_and(|key| self.excluded.contains_key(&key))
    }

    pub(crate) fn details(&self, id: &str) -> Option<&VideoTitle> {
        self.titles.get(&video_key(id)?)
    }

    pub(crate) fn excluded_ids(&self) -> Vec<&str> {
        self.excluded
            .keys()
            .filter_map(|key| key.strip_prefix("youtube:"))
            .collect()
    }
}

#[cfg(test)]
pub(crate) fn fixture() -> Audit {
    Audit::parse(
        r#"{"version":1,"checked_at":"2026-12-01",
        "excluded":{"youtube:abcdefghijk":"no_hd"},
        "titles":{"youtube:q2valid0001":{"title":"공식 제목","channel":"방송사"}}}"#,
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_audit_uses_the_versioned_video_key_contract() {
        assert!(Audit::parse(JSON).is_some());
        assert_eq!(
            video_key("q2valid0001").as_deref(),
            Some("youtube:q2valid0001")
        );
        assert!(video_key("not-an-id").is_none());
        assert!(fixture().excludes("abcdefghijk"));
        assert!(!fixture().excludes("q2valid0001"));
    }
}
