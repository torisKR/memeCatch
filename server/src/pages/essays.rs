//! Reviewed Korean features live at the existing canonical meme URL. A story
//! grants neither publication nor advertising rights to the underlying row.
//! Order in the file is the editor's choice, not a traffic ranking.
use std::sync::LazyLock;

use maud::{Markup, html};
use serde::Deserialize;
use sqlx::Row;
use unicode_normalization::UnicodeNormalization;

use super::content_depth::{RowDepthInput, SourceRow, is_public_display_source, public_source_url};
use super::directory::Item;
use super::kit::{self, Icon};
use super::meme_detail::{MemeDocument, UsageExample, parse_usage_examples};
use super::{dates, records};
use crate::routes::public::labels::meme_path;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Essay {
    pub id: String,
    pub title: String,
    pub reviewed: String,
    pub category: String,
    pub setting: String,
    pub phrase: String,
    pub headline: String,
    pub lead: String,
    pub origin_heading: String,
    pub origin: String,
    pub interpretation: String,
    pub source: String,
    pub source_label: String,
    pub reuse_heading: String,
    pub reuse: String,
    pub record: String,
    pub day: String,
    pub situation: String,
    pub record_label: String,
    pub compare: String,
    pub answers: [[String; 3]; 2],
    pub note: String,
    pub limit: String,
    next: String,
    terms: Vec<String>,
}

static ESSAYS: LazyLock<Vec<Essay>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/editorial/essays.json"))
        .expect("valid editorial essays")
});

pub(crate) fn find(id: &str) -> Option<&'static Essay> {
    ESSAYS.iter().find(|essay| essay.id == id)
}

impl Essay {
    // A changed source, usage record or editorial decision retires the
    // interpretation. Use the server's visible sources on the actual page.
    fn supported(
        &self,
        title: &str,
        reviewed: Option<&str>,
        sources: &[SourceRow],
        examples: &[UsageExample],
    ) -> bool {
        title == self.title
            && reviewed
                .and_then(dates::parse)
                .zip(dates::parse(&self.reviewed))
                .is_some_and(|(original, edition)| original <= edition)
            && sources.iter().any(|s| {
                is_public_display_source(s)
                    && public_source_url(s.source_url.as_deref()).as_deref()
                        == Some(self.source.as_str())
            })
            && examples.iter().any(|e| {
                e.situation == self.situation
                    && e.record
                        .as_ref()
                        .is_some_and(|r| r.url == self.record && r.observed_on == self.day)
            })
            && records::Recorded::from_examples(&self.id, examples).is_some()
    }
}

/// These are shared by the cached directory and the sitemap, both of which
/// already read the sources and uses. No per-story database requests.
pub(crate) const COLUMNS: &str = "(
    m.moderation_status = 'approved' AND m.safety_level = 'green'
    AND m.doc_class = 'meme' AND m.origin_kind = 'catalog'
) IS TRUE AS essay_allowed, to_json(m.content_reviewed_at) #>> '{}' AS essay_reviewed";

pub(crate) fn from_row(
    row: &sqlx::postgres::PgRow,
    id: &str,
    depth: &RowDepthInput,
) -> Result<Option<&'static Essay>, sqlx::Error> {
    let Some(essay) = find(id) else {
        return Ok(None);
    };
    Ok((row.try_get::<bool, _>("essay_allowed")?
        && essay.supported(
            row.try_get::<Option<&str>, _>("title")?.unwrap_or_default(),
            row.try_get("essay_reviewed")?,
            depth.input().sources,
            &parse_usage_examples(depth.usage()),
        ))
    .then_some(essay))
}

pub(crate) fn for_document(meme: &MemeDocument, sources: &[SourceRow]) -> Option<&'static Essay> {
    let essay = find(&meme.short_id)?;
    (meme.moderation_status == "approved"
        && meme.safety_level == "green"
        && meme.doc_class == "meme"
        && meme.origin_kind == "catalog"
        && essay.supported(
            &meme.title,
            meme.reviewed_at(),
            sources,
            &parse_usage_examples(&meme.usage_examples),
        ))
    .then_some(essay)
}

fn ordered(catalog: &[Item]) -> impl Iterator<Item = (&Item, &'static Essay)> {
    ESSAYS.iter().filter_map(|story| {
        let item = catalog
            .iter()
            .find(|item| item.short_id == story.id && item.essay.is_some())?;
        Some((item, story))
    })
}

fn row(item: &Item, story: &Essay) -> Markup {
    html! {
        a class="essay-link" href=(meme_path(&item.short_id, &item.slug)) {
            span { small { (story.category) " · " (story.phrase) } strong { (story.headline) } }
            (kit::icon(Icon::ChevronRight, "size-5"))
        }
    }
}

pub(crate) fn front(catalog: &[Item]) -> Markup {
    let mut live = ordered(catalog);
    let Some((item, story)) = live.next() else {
        return html! {};
    };
    let others: Vec<_> = live.take(2).collect();
    html! {
        section class="essay-front" aria-labelledby="essay-front-title" {
            div class="essay-mast" {
                h2 id="essay-front-title" { "밈 해설" }
                span { "대사에서 일상으로" }
            }
            div class="essay-edition" {
                a class="essay-cover" href=(meme_path(&item.short_id, &item.slug)) {
                    span class="essay-eyebrow" { (story.category) "  /  " (story.title) }
                    h3 { (story.headline) }
                    p { (story.lead) }
                    span class="essay-more" { "해설 읽기" (kit::icon(Icon::ChevronRight, "size-4")) }
                }
                @if !others.is_empty() {
                    div class="essay-others" {
                        @for (item, story) in others { (row(item, story)) }
                    }
                }
            }
        }
    }
}

pub(crate) fn next(catalog: &[Item], current: &Essay) -> Markup {
    let Some((item, story)) = ordered(catalog).find(|(item, _)| item.short_id == current.next)
    else {
        return html! {};
    };
    html! {
        aside aria-label="다음 해설" class="essay-next" {
            p class="essay-eyebrow" { "다음 해설" }
            (row(item, story))
        }
    }
}

fn normalized(query: &str) -> String {
    let text: String = query.nfkc().filter(|c| c.is_alphanumeric()).collect();
    for suffix in ["뜻과유래", "유래", "뜻", "의미", "밈"] {
        if let Some(keyword) = text.strip_suffix(suffix) {
            return keyword.to_owned();
        }
    }
    text
}

pub(crate) fn matching(query: &str) -> Option<&'static Essay> {
    let keyword = normalized(query);
    ESSAYS
        .iter()
        .find(|e| e.terms.contains(&keyword) || normalized(&e.title) == keyword)
}

pub(crate) fn answer(catalog: &[Item], essay: &Essay) -> Option<Markup> {
    let (item, story) = ordered(catalog).find(|(item, _)| item.short_id == essay.id)?;
    Some(html! {
        section class="essay-result" aria-label="밈 해설" {
            p class="essay-eyebrow" { "밈 해설" }
            (row(item, story))
            p { (story.lead) }
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::collections::HashSet;

    #[test]
    fn each_feature_has_original_material_and_two_distinct_public_references() {
        let mut seen = HashSet::new();
        let mut terms = HashSet::new();
        let readings: Value =
            serde_json::from_str(include_str!("../../../data/editorial/usage-readings.json"))
                .unwrap();
        for e in ESSAYS.iter() {
            assert!(seen.insert(&e.id));
            assert!(dates::parse(&e.reviewed).is_some());
            assert_ne!(e.source, e.record);
            for url in [&e.source, &e.record] {
                assert!(url.starts_with("https://"));
                assert_eq!(public_source_url(Some(url)).as_ref(), Some(url));
            }
            assert!(e.answers.iter().flatten().all(|s| !s.trim().is_empty()));
            assert_ne!(e.answers[0][1], e.answers[1][1]);
            assert!(find(&e.next).is_some() && e.next != e.id);
            for term in &e.terms {
                assert_eq!(&normalized(term), term);
                assert!(terms.insert(term));
                assert_eq!(matching(term).unwrap().id, e.id);
            }
            let reading = &readings[&e.id];
            let examples = parse_usage_examples(&json!([
                {"text":"첫 기록", "situation":reading["situation"], "source_url":reading["url"], "observed_on":reading["day"]},
                {"text":"두 번째 기록", "situation":e.situation, "source_url":e.record, "observed_on":e.day},
                {"text":"세 번째 기록", "situation":"배경 확인", "source_url":"https://news.example.org/3", "observed_on":"2025-01-01"},
            ]));
            let mut sources = [SourceRow {
                source_url: Some(e.source.clone()),
                ..Default::default()
            }];
            let stamp = Some(e.reviewed.as_str());
            assert!(
                e.supported(&e.title, stamp, &sources, &examples),
                "{}",
                e.id
            );
            assert!(!e.supported(&e.title, None, &sources, &examples));
            assert!(!e.supported(&e.title, Some("2099-01-01T00:00:00Z"), &sources, &examples));
            assert!(!e.supported("다른 글", stamp, &sources, &examples));
            let mut changed = examples;
            changed[1].situation = "수정됨".into();
            assert!(!e.supported(&e.title, stamp, &sources, &changed));
            changed[1].situation.clone_from(&e.situation);
            sources[0].hidden_from_public = Some(true);
            assert!(!e.supported(&e.title, stamp, &sources, &changed));
        }
    }

    #[test]
    fn search_recognizes_the_question_without_promoting_unlisted_pages() {
        assert_eq!(
            matching("홍시 맛이 나서 홍시라 생각한 것이온데…")
                .unwrap()
                .id,
            "m9qmrhxz"
        );
        assert_eq!(matching("  얼마면 돼 뜻 ").unwrap().id, "acm59har");
        assert_eq!(matching("히딩크 명언").unwrap().id, "gnact78h");
        assert!(matching("모르는 밈").is_none());
        assert!(matching("무관한 홍시 뉴스").is_none());
        let essay = find("m9qmrhxz").unwrap();
        assert!(answer(&[], essay).is_none());
        assert!(front(&[]).0.is_empty());
        assert!(next(&[], essay).0.is_empty());
    }
}
