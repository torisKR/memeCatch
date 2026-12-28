//! `GET /records`: the memes whose real uses were collected, with how many
//! and when. Read from the directory's cache; each record and its reading are
//! on the meme's page (`#meme-usage`). Without a recorded meme there is no page.

pub(crate) mod situation;

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;
use serde_json::Value;

use super::content_depth::{public_source_url, source_document_key};

use super::directory::{self, Item};
use super::document::{self, Head, ShareImage};
use super::kit::{self, Icon};
use super::meme_detail::{UsageExample, parse_usage_examples};
use super::{error, html as html_response, json_ld, not_found, path_and_query};
use crate::AppState;
use crate::routes::public::labels::meme_path;

pub const PATH: &str = "/records";
const TITLE: &str = "밈 사용법";
const DESCRIPTION: &str = "친구를 응원할 때, 깜짝 놀랐을 때, 농담으로 거절할 때 쓸 답장을 골라 보세요. 예문과 평소 말투를 비교하고, 장면과 대사가 일상으로 옮겨 간 실제 기록을 원문에서 확인할 수 있습니다.";
pub const MIN_RECORDS: usize = 3;

/// The snapshot is editorial copy, not a second list of citations. A removed
/// or relabelled example must stop supporting a recommendation immediately.
#[derive(Deserialize)]
struct Reading {
    url: String,
    day: String,
    situation: String,
    reading: String,
    video: Option<Video>,
    reprint: Option<Reprint>,
}

#[derive(Deserialize)]
pub struct Reprint {
    pub url: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct Video {
    pub id: String,
    pub channel: String,
    pub day: String,
    pub note: String,
}

static READINGS: LazyLock<HashMap<String, Reading>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/editorial/usage-readings.json"))
        .expect("valid usage readings")
});

#[derive(Deserialize)]
pub struct Conversation {
    /// Date of a substantive example change, independent of the article's review.
    pub revised: Option<String>,
    pub scene: Option<String>,
    #[serde(default)]
    order: u8,
    pub situation: String,
    pub reply: String,
    pub plain: String,
    pub tip: String,
}

static CONVERSATIONS: LazyLock<HashMap<String, Conversation>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/editorial/conversation.json"))
        .expect("valid conversation examples")
});

/// These original replies are tied to an existing public document by name.
/// They do not supply evidence, recommendations or an indexing signal.
#[derive(Deserialize)]
struct Note {
    title: String,
    #[serde(flatten)]
    example: Conversation,
}

static NOTES: LazyLock<HashMap<String, Note>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../data/editorial/conversation-notes.json"
    ))
    .expect("valid conversation notes")
});

fn conversation(id: &str) -> Option<&'static Conversation> {
    CONVERSATIONS.get(id)
}

/// An example may have been revised more recently than the dictionary text.
pub fn latest_revision<'a>(
    reviewed: Option<&'a str>,
    example: Option<&'a Conversation>,
) -> Option<&'a str> {
    reviewed
        .into_iter()
        .chain(example.and_then(|c| c.revised.as_deref()))
        .filter_map(|s| super::dates::parse(s).map(|date| (date, s)))
        .max_by_key(|(date, _)| *date)
        .map(|(_, text)| text)
}

pub fn article_conversation(
    id: &str,
    title: &str,
    red: bool,
    reviewed: bool,
) -> Option<&'static Conversation> {
    if red {
        return None;
    }
    if reviewed && let Some(example) = conversation(id) {
        return Some(example);
    }
    NOTES
        .get(id)
        .filter(|note| note.title == title)
        .map(|note| &note.example)
}

/// A syndication link helps the reader reach the same report. It is never
/// counted as an independent source or a second instance of usage.
pub fn reprint(id: &str, original: &str) -> Option<&'static Reprint> {
    let reading = READINGS.get(id).filter(|r| r.url == original)?;
    reading
        .reprint
        .as_ref()
        .filter(|link| link.url != original && public_source_url(Some(&link.url)).is_some())
}

pub fn video(id: &str) -> Option<&'static Video> {
    READINGS.get(id)?.video.as_ref()
}

/// Only distinct, dated source documents in the published data count. News about the subject is
/// useful background but cannot on its own qualify a document for indexing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    /// Distinct source documents, regardless of how many examples they contain.
    pub count: usize,
    pub cases: usize,
    pub from: String,
    pub to: String,
    pub reading: String,
    /// Position in the original parsed slice, including any invented examples.
    pub featured_index: usize,
    pub headlines_only: bool,
}

impl Recorded {
    pub fn read(id: &str, examples: &Value) -> Option<Self> {
        Self::from_examples(id, &parse_usage_examples(examples))
    }

    pub fn from_examples(id: &str, examples: &[UsageExample]) -> Option<Self> {
        let review = READINGS.get(id);
        let mut seen = HashSet::new();
        let mut days = Vec::new();
        let mut featured = None;
        let mut headlines_only = true;
        for (index, example) in examples.iter().enumerate() {
            let Some(record) = &example.record else {
                continue;
            };
            // Only the three-source gate deduplicates URLs. A later use on
            // the same page may be the one the editor actually annotated.
            seen.insert(source_document_key(&record.url));
            days.push(&record.observed_on);
            headlines_only &= record.place.contains("기사 제목");
            let reading = review
                .filter(|r| {
                    r.day == record.observed_on
                        && r.situation == example.situation
                        && public_source_url(Some(&r.url)).as_ref() == Some(&record.url)
                })
                .map(|r| r.reading.trim())
                .or_else(|| record.reuse_note.as_deref().filter(|_| review.is_none()));
            if let Some(reading) =
                reading.filter(|s| !s.is_empty() && *s != example.situation && *s != example.text)
            {
                featured.get_or_insert((reading, index));
            }
        }
        let (reading, featured_index) = featured?;
        if seen.len() < MIN_RECORDS {
            return None;
        }
        days.sort();
        Some(Self {
            count: seen.len(),
            cases: days.len(),
            from: days[0].clone(),
            to: days[days.len() - 1].clone(),
            featured_index,
            reading: reading.to_owned(),
            headlines_only,
        })
    }

    /// `2005.11 – 2024.02`.
    fn period(&self) -> String {
        let month = |day: &str| day[..7].replace('-', ".");
        let (from, to) = (month(&self.from), month(&self.to));
        if from == to {
            from
        } else {
            format!("{from} – {to}")
        }
    }
}

/// The recorded memes, the latest use first.
pub fn recorded(catalog: &[Item]) -> Vec<(&Item, &Recorded)> {
    let mut items: Vec<_> = catalog
        .iter()
        .filter(|item| !item.red)
        .filter_map(|item| Some((item, item.recorded.as_ref()?)))
        .collect();
    items.sort_by(|(_, a), (_, b)| b.to.cmp(&a.to));
    items
}

/// Only the ordered selections appear in the quick picker. The library
/// shows all available scenes with at least one live, reviewed document.
const SCENES: [&str; 12] = [
    "응원",
    "칭찬",
    "놀람",
    "장난·거절",
    "일상",
    "먹을 때",
    "약속·초대",
    "사진·영상",
    "경기·게임",
    "음악·공연",
    "공감",
    "질문·제안",
];

fn copy_reply(text: &str, format: &str, label: &str) -> Markup {
    html! {
        button type="button" data-copy=(text) data-reply-format=(format) aria-label=(label) title=(label) {
            svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true" {
                rect x="8" y="8" width="13" height="13" rx="2" {}
                path d="M15 4V3H3V15H4" {}
            }
            span { "복사" }
        }
    }
}

fn conversation_body(id: &str, c: &Conversation) -> Markup {
    html! {
        div class="reply-example" data-reply-id=(id) {
            div class="reply-exchange" {
                p class="reply-situation" { (c.situation) }
                div class="reply-bubble" {
                    p { (c.reply) }
                    (copy_reply(&c.reply, "meme", "밈 답장 복사"))
                }
            }
            div class="reply-advice" {
                h4 { (kit::lead(Icon::MessageCircle, "평소 말투")) }
                div class="reply-plain" {
                    p { (c.plain) }
                    (copy_reply(&c.plain, "plain", "평소 말투 복사"))
                }
            }
            span role="status" data-reply-status {}
        }
    }
}

pub fn detail_example(id: &str, example: &Conversation) -> Markup {
    html! {
        div class="reply-detail" {
            h3 { (kit::lead(Icon::PenLine, "밈캐치 예문")) }
            (conversation_body(id, example))
            @if let Some(stamp) = example.revised.as_deref()
                && let Some(date) = super::dates::parse(stamp) {
                p class="mt-2 text-sm text-muted" {
                    "예문 수정 " time datetime=(stamp) { (super::dates::korean_date(date)) }
                }
            }
        }
    }
}

/// Both pages have a complete server-rendered example. The remaining examples
/// become switchable in place with reader.js; each lives on its own article too.
fn picker(items: &[(&Item, &Recorded)], home: bool) -> Markup {
    let mut choices: Vec<_> = items
        .iter()
        .filter_map(|(item, _)| {
            let c = conversation(&item.short_id).filter(|c| c.order > 0)?;
            let scene = c.scene.as_deref()?;
            Some((item, c, scene))
        })
        .collect();
    choices.sort_by_key(|(_, c, scene)| (SCENES.iter().position(|s| s == scene), c.order));
    // The home shows one example per scene; /records keeps them all.
    if home {
        choices.dedup_by_key(|(_, _, scene)| *scene);
    }
    let Some((_, _, first)) = choices.first() else {
        return html! {};
    };
    let scenes: Vec<_> = SCENES
        .iter()
        .filter(|s| choices.iter().any(|(_, _, name)| name == *s))
        .collect();
    html! {
        section data-reply-picker aria-labelledby="reply-title" id="replies" class=[home.then_some("home-block")] {
            div class="reply-header" {
                h2 id="reply-title" { (kit::lead(Icon::MessagesSquare, "이럴 땐 뭐라고 답할까?")) }
                @if home {
                    a href=(PATH) aria-label="밈 사용법 전체 보기" { "전체 보기" (kit::icon(Icon::ChevronRight,"size-4")) }
                } @else {
                    a href="#usage-library" { "실제 기록 찾기" (kit::icon(Icon::ChevronRight,"size-4 rotate-90")) }
                }
            }
            div class="reply-tabs" role="group" aria-label="대화 상황" hidden {
                @for scene in scenes {
                    button type="button" data-scene=(scene) aria-pressed=(scene==first) { (scene) }
                }
            }
            div class="reply-sheet" {
                div aria-live="polite" aria-atomic="true" {
                    @for (i,(item, c, scene)) in choices.iter().enumerate() {
                        div data-reply=(scene) data-reply-key=(item.short_id) hidden[i != 0] {
                            h3 {
                                a href=(format!("{}#meme-usage",meme_path(&item.short_id,&item.slug))) {
                                    (item.title) (kit::icon(Icon::ChevronRight,"size-4"))
                                }
                                span { "밈캐치 예문" }
                            }
                            (conversation_body(&item.id, c))
                        }
                    }
                }
                div class="reply-foot" hidden {
                    button type="button" data-prev-reply { (kit::icon(Icon::ChevronRight,"size-4 rotate-180")) "이전 예문" }
                    span data-position {}
                    button type="button" data-next-reply { "다른 예문" (kit::icon(Icon::ChevronRight, "size-4")) }
                }
            }
        }
    }
}

/// Compact list of recorded memes. The reading and the record behind it are
/// on the linked document.
pub fn list(items: &[(&Item, &Recorded)]) -> Markup {
    html! {
        ul class="usage-list" {
            @for (item, record) in items {
                @let chat = conversation(&item.short_id);
                @let scene = chat.and_then(|c|c.scene.as_deref());
                li data-entry data-use=[scene] data-mixed[!record.headlines_only] {
                    a href=(format!("{}#meme-usage", meme_path(&item.short_id, &item.slug))) data-recorded-meme {
                        div {
                            strong { (item.title) }
                            @if let Some(name) = scene { span class="has-example" { (name) } }
                        }
                        @if let Some(c) = chat {
                            span class="usage-prompt" { (c.situation) }
                            span class="usage-match" hidden {
                                span { "밈캐치 예문" } " " (c.reply) " "
                                span { "평소 말투" } " " (c.plain)
                            }
                        }
                        span class="usage-meta" {
                            span class="inline-flex items-center gap-1.5" {
                                (kit::icon(if record.headlines_only { Icon::Newspaper } else { Icon::Link }, "size-4"))
                                (if record.headlines_only { "기사 제목" } else { "공개 자료" })
                                @if record.count != record.cases { " · 출처 " (record.count) "개" }
                                " · 기록 " (record.cases) "건 · " (record.period())
                            }
                            (kit::icon(Icon::ChevronRight, "size-4"))
                        }
                    }
                }
            }
        }
    }
}

/// The list by the year of the latest use, the newest year open.
fn by_year(items: &[(&Item, &Recorded)]) -> Markup {
    html! {
        @for (index, year) in items.chunk_by(|(_, a), (_, b)| a.to[..4] == b.to[..4]).enumerate() {
            details data-usage-year class="group mt-4" open[index == 0] {
                summary class="inline-flex min-h-11 cursor-pointer list-none items-center gap-1.5 font-semibold text-foreground [&::-webkit-details-marker]:hidden" {
                    (kit::icon(Icon::Calendar, "size-4 text-accent-text"))
                    (year[0].1.to[..4]) "년 · " span data-year-count { (year.len()) } "편"
                    (kit::icon(Icon::ChevronRight, "size-4 text-muted transition-transform group-open:rotate-90"))
                }
                div class="mt-2" { (list(year)) }
            }
        }
    }
}

/// Keep the chronological grid and its filters intact. The shortcuts only
/// lead to live documents with real examples and a separate original reply.
pub fn explore_section(catalog: &[Item]) -> Markup {
    let picks: Vec<_> = ["rqjcm7af", "rk3w632x", "xskz8zc3", "yqmctwyc", "xawqwxax"]
        .into_iter()
        .filter_map(|id| {
            let item = catalog
                .iter()
                .find(|i| i.short_id == id && !i.red && i.recorded.is_some())?;
            Some((item, conversation(id)?))
        })
        .collect();
    html! {
        @if !picks.is_empty() {
            section class="browse-replies" data-browse-replies aria-label="밈캐치 대화 예문" {
                div aria-live="polite" aria-atomic="true" {
                    @for (i, (item, c)) in picks.iter().enumerate() {
                        a href=(format!("{}#meme-usage",meme_path(&item.short_id, &item.slug))) data-browse-example hidden[i != 0] {
                            span { (kit::icon(Icon::MessagesSquare, "size-4")) "밈캐치 예문" }
                            span { (c.situation) }
                            strong { (c.reply) (kit::icon(Icon::ChevronRight, "size-4")) }
                        }
                    }
                }
                div class="browse-actions" {
                    @if picks.len() > 1 {
                        button hidden type="button" data-browse-next { (kit::icon(Icon::RotateCcw, "size-4")) "다른 예문" }
                    }
                    a href="/records#usage-library" { "상황별로 찾기" (kit::icon(Icon::ChevronRight, "size-4")) }
                }
            }
        }
    }
}

/// Link to a different, reviewed use. Prefer the same conversational intent
/// and then a similar year within the category. Never imply that the suggested
/// sentence belongs to the page currently being read.
pub fn next_example(catalog: &[Item], id: &str, category: &str, year: Option<i32>) -> Markup {
    let scene = catalog
        .iter()
        .find(|item| item.short_id == id && item.recorded.is_some())
        .and_then(|_| conversation(id)?.scene.as_deref());
    let Some((item, _)) = catalog
        .iter()
        .filter(|i| i.short_id != id && !i.red && i.recorded.is_some())
        .filter_map(|i| Some((i, conversation(&i.short_id)?)))
        .filter(|(i, c)| match scene {
            Some(s) => c.scene.as_deref() == Some(s),
            None => i.category == category,
        })
        .min_by_key(|(i, _)| {
            (
                i.category != category,
                year.zip(i.origin_year)
                    .map_or(u32::MAX, |(a, b)| a.abs_diff(b)),
                i.short_id.as_str() < id,
                &i.short_id,
            )
        })
    else {
        return html! {};
    };
    let Some(topic) = scene.or_else(|| super::labels::category_hub(category).map(|(name, _)| name))
    else {
        return html! {};
    };
    html! {
        aside class="other-reply" aria-label="다른 밈의 예문" {
            a href=(format!("{}#meme-usage",meme_path(&item.short_id, &item.slug))) data-next-example {
                span { (kit::icon(Icon::MessagesSquare,"size-4")) (topic) " · 다른 밈의 예문" }
                strong { (item.title) (kit::icon(Icon::ChevronRight, "size-4")) }
            }
            @if scene.is_none() {
                a href="/records#usage-library" { "상황별로 찾기" (kit::icon(Icon::ChevronRight, "size-4")) }
            }
        }
    }
}

pub fn home_section(catalog: &[Item]) -> Markup {
    let items = recorded(catalog);
    let body = picker(&items, true);
    if items.is_empty() || !body.0.is_empty() {
        return body;
    }
    html! { section class="home-block" { a class="home-more" href=(PATH) { "밈 사용법" (kit::icon(Icon::ChevronRight, "size-4")) } } }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let target = path_and_query(&request);
    let Some(catalog) = directory::load(&state.pages, &state.db).await else {
        return error::response(site, target);
    };
    let items = recorded(&catalog);
    if items.is_empty() {
        return not_found::response(site, target);
    }
    let cases: usize = items.iter().map(|(_, record)| record.cases).sum();

    let head = Head {
        title: format!("{TITLE} — 밈 {}편, 사용 기록 {cases}건", items.len()),
        description: Some(DESCRIPTION.to_owned()),
        canonical: Some(PATH.to_owned()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let links: Vec<(String, String)> = items
        .iter()
        .map(|(item, _)| (item.title.clone(), meme_path(&item.short_id, &item.slug)))
        .collect();
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-8 [word-break:keep-all]" {
            (json_ld::collection_page(site, TITLE, Some(DESCRIPTION), PATH, links.len(), 0, &links))
            h1 class="page-title" { (kit::lead(Icon::BookCheck, TITLE)) }
            // The cards carry no reading, so the invented examples are named here once.
            p class="page-lede" { (kit::lead(Icon::PenLine, "상황과 예문은 밈캐치가 지었어요")) }
            (picker(&items, false))
            section id="usage-library" aria-labelledby="usage-heading" {
                h2 id="usage-heading" { (kit::lead(Icon::BookCheck, "예문과 실제 기록")) }
                div class="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1" {
                    p class="text-muted" { "밈 " (items.len()) "편 · 기록 " (cases) "건" }
                    (kit::chip_link(Icon::Info, "/editorial#signal", "세는 방법"))
                }
                div class="usage-tools" hidden {
                    label {
                        (kit::icon(Icon::Search, "size-5"))
                        input type="search" placeholder="밈 이름, 상황, 답장으로 찾기" aria-label="밈 이름, 상황, 답장으로 찾기" maxlength="100";
                    }
                    select data-usage-scene aria-label="사용 상황" {
                        option value="" { "모든 상황" }
                        @for scene in SCENES {
                            @if items.iter().any(|(item, _)| conversation(&item.short_id).and_then(|c| c.scene.as_deref()) == Some(scene)) {
                                option value=(scene) { (scene) }
                            }
                        }
                    }
                    select data-usage-type aria-label="기록 유형" {
                        option value="all" { "전체 자료" }
                        option value="headline" { "기사 제목만" }
                        option value="mixed" { "기사 제목 외 기록 포함" }
                    }
                    button type="button" data-reset-usage { "초기화" }
                }
                p role="status" data-match-count {}
                (by_year(&items))
            }
        }
    };
    html_response(StatusCode::OK, document::page(site, &head, target, main))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn used(day: &str) -> Value {
        json!({"situation": "제목", "text": "쓴 말", "place": "신문",
               "source_url": format!("https://example.com/{day}"), "reuse_note": "주문을 응원에 썼다.", "observed_on": day})
    }

    #[test]
    fn three_news_links_alone_do_not_prove_reuse() {
        let mut rows = json!([used("2022-01-01"), used("2022-01-02"), used("2022-01-03")]);
        for row in rows.as_array_mut().unwrap() {
            row.as_object_mut().unwrap().remove("reuse_note");
            row["place"] = json!("신문 기사 제목");
        }
        assert!(Recorded::read("none", &rows).is_none());
        rows[0]["reuse_note"] = json!("이별을 묻던 질문에서 상대를 주식으로 바꿨다.");
        assert!(Recorded::read("none", &rows).unwrap().headlines_only);
        rows[2]["source_url"] = json!("https://example.com/2022-01-02#another");
        assert!(Recorded::read("none", &rows).is_none());
    }

    #[test]
    fn the_chosen_example_may_follow_another_use_from_the_same_source() {
        let mut rows = json!([
            used("2022-01-01"),
            used("2022-01-02"),
            used("2022-01-03"),
            used("2022-01-04")
        ]);
        rows[1]["source_url"] = rows[0]["source_url"].clone();
        rows[0].as_object_mut().unwrap().remove("reuse_note");
        rows[1]["reuse_note"] = json!("식당 주문을 학교 응원 구호로 바꿨다.");
        let record = Recorded::read("shared", &rows).unwrap();
        assert_eq!(record.count, 3);
        assert_eq!(record.cases, 4);
        assert_eq!(record.featured_index, 1);
        assert_eq!(record.reading, "식당 주문을 학교 응원 구호로 바꿨다.");
    }

    #[test]
    fn a_review_does_not_survive_a_change_of_source_or_context() {
        let id = "h5egsunr";
        let r = &READINGS[id];
        let mut rows = json!([used("2022-01-01"),used("2022-01-02"),{
            "situation": r.situation, "text":"인용", "place":"기사 제목",
            "source_url": r.url, "observed_on":r.day
        }]);
        for row in rows.as_array_mut().unwrap() {
            row.as_object_mut().unwrap().remove("reuse_note");
        }
        assert_eq!(Recorded::read(id, &rows).unwrap().reading, r.reading);
        assert!(Recorded::read("other", &rows).is_none());
        for (key, value) in [
            ("source_url", "https://example.com/new"),
            ("situation", "다른 상황"),
            ("observed_on", "2000-01-01"),
        ] {
            let mut changed = rows.clone();
            changed[2][key] = json!(value);
            assert!(Recorded::read(id, &changed).is_none());
        }
    }

    #[test]
    fn an_example_revision_does_not_backdate_the_article_or_create_a_review() {
        let example = CONVERSATIONS
            .values()
            .find(|c| c.revised.is_some())
            .unwrap();
        let later = Some("2026-12-28T02:00:00+09:00");
        assert_eq!(latest_revision(None, None), None);
        assert_eq!(latest_revision(later, Some(example)), later);
        assert_eq!(
            latest_revision(Some("2025-02-11"), Some(example)),
            example.revised.as_deref()
        );
        assert_eq!(
            latest_revision(None, Some(example)),
            example.revised.as_deref()
        );
    }

    #[test]
    fn syndication_requires_the_exact_published_article() {
        let id = "5r2dpk33";
        let reading = READINGS.get(id).unwrap();
        assert!(reprint(id, &reading.url).is_some());
        assert!(reprint(id, "https://example.org/other-article").is_none());
        assert!(reprint("newid", &reading.url).is_none());
    }

    #[test]
    fn each_example_is_linked_to_a_reading_and_the_picker_has_complete_scenes() {
        let mut replies = HashSet::new();
        for (id, c) in CONVERSATIONS.iter() {
            assert!(READINGS.contains_key(id));
            if let Some(stamp) = &c.revised {
                assert!(super::super::dates::parse(stamp).is_some());
            }
            assert!(replies.insert(&c.reply));
            assert!(!c.situation.is_empty() && !c.reply.is_empty() && !c.tip.is_empty());
            assert!(!c.plain.is_empty() && c.plain != c.reply);
            assert!(c.scene.as_deref().is_some_and(|s| SCENES.contains(&s)));
            assert!(article_conversation(id, "", true, true).is_none());
            assert!(article_conversation(id, "", false, false).is_none());
        }
        for (id, note) in NOTES.iter() {
            let c = &note.example;
            assert!(!READINGS.contains_key(id) && !note.title.is_empty());
            assert!(article_conversation(id, &note.title, false, false).is_some());
            assert!(article_conversation(id, "renamed", false, false).is_none());
            assert!(article_conversation(id, &note.title, true, false).is_none());
            assert!(replies.insert(&c.reply));
            assert!(c.scene.is_none() && c.order == 0);
            assert!(!c.situation.is_empty() && !c.reply.is_empty() && !c.tip.is_empty());
            assert!(!c.plain.is_empty() && c.plain != c.reply);
        }
        for scene in SCENES {
            assert!(
                CONVERSATIONS
                    .values()
                    .filter(|c| c.scene.as_deref() == Some(scene))
                    .count()
                    >= 2
            );
        }
        for (id, r) in READINGS.iter() {
            assert!(conversation(id).is_some(), "missing comparison for {id}");
            assert!(
                public_source_url(Some(&r.url)).is_some() && !r.reading.is_empty(),
                "{id}"
            );
            assert!(!super::super::content_depth::is_listing_alias(id));
        }
    }

    #[test]
    fn a_meme_is_listed_from_three_real_uses_with_their_period() {
        let invented = json!({"situation": "상황", "text": "지어낸 말"});
        let two = json!([used("2024-02-19"), used("2005-11-23"), invented]);
        assert_eq!(Recorded::read("test", &two), None);
        let three = json!([
            used("2024-02-19"),
            used("2005-11-23"),
            used("2014-03-07"),
            invented
        ]);
        let read = Recorded::read("test", &three).unwrap();
        assert_eq!(read.count, 3);
        assert_eq!(read.period(), "2005.11 – 2024.02");
    }

    #[test]
    fn the_home_picker_keeps_one_example_per_scene() {
        let ordered: Vec<_> = CONVERSATIONS.iter().filter(|(_, c)| c.order > 0).collect();
        let catalog: Vec<Item> = ordered
            .iter()
            .map(|&(id, _)| Item {
                id: id.clone(),
                short_id: id.clone(),
                slug: id.clone(),
                title: id.clone(),
                summary: String::new(),
                category: "phrase".to_owned(),
                origin_year: None,
                red: false,
                essay: None,
                recorded: Some(Recorded {
                    count: 3,
                    cases: 3,
                    from: "2020-01-01".to_owned(),
                    to: "2024-01-01".to_owned(),
                    reading: String::new(),
                    featured_index: 0,
                    headlines_only: false,
                }),
            })
            .collect();
        let scenes: HashSet<_> = ordered
            .iter()
            .filter_map(|(_, c)| c.scene.as_deref())
            .collect();
        let shown = |home| {
            picker(&recorded(&catalog), home)
                .into_string()
                .matches("data-reply-key=")
                .count()
        };
        assert_eq!(shown(true), scenes.len());
        assert_eq!(shown(false), ordered.len());
    }

    #[test]
    fn the_latest_use_comes_first_and_a_red_meme_is_left_out() {
        let item = |id: &str, to: &str, red: bool| Item {
            id: id.to_owned(),
            short_id: id.to_owned(),
            slug: id.to_owned(),
            title: id.to_owned(),
            summary: String::new(),
            category: "phrase".to_owned(),
            origin_year: None,
            red,
            essay: None,
            recorded: Some(Recorded {
                count: 3,
                cases: 3,
                from: "2020-01-01".to_owned(),
                to: to.to_owned(),
                reading: String::new(),
                featured_index: 0,
                headlines_only: false,
            }),
        };
        let catalog = [
            item("old", "2021-01-01", false),
            item("new", "2026-01-01", false),
            item("red", "2026-02-01", true),
        ];
        let order: Vec<&str> = recorded(&catalog)
            .iter()
            .map(|(item, _)| item.title.as_str())
            .collect();
        assert_eq!(order, ["new", "old"]);
        let years = by_year(&recorded(&catalog)).into_string();
        assert_eq!(years.matches("<details").count(), 2);
        assert_eq!(years.matches(" open>").count(), 1);
        assert!(years.find("2026년 · ") < years.find("2021년 · "));
    }
}
