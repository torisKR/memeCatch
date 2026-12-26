//! `GET /records`: the memes whose real uses were collected, with what the
//! records showed. Read from the directory's cache; each record itself is on
//! its meme's page (`#meme-usage`). Without a recorded meme there is no page.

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
    pub scene: Option<String>,
    #[serde(default)]
    order: u8,
    pub situation: String,
    pub reply: String,
    pub plain: Option<String>,
    pub tip: String,
}

static CONVERSATIONS: LazyLock<HashMap<String, Conversation>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/editorial/conversation.json"))
        .expect("valid conversation examples")
});

pub fn conversation(id: &str) -> Option<&'static Conversation> {
    CONVERSATIONS.get(id)
}

pub fn video(id: &str) -> Option<&'static Video> {
    READINGS.get(id)?.video.as_ref()
}

/// Only distinct, dated source documents in the published data count. News about the subject is
/// useful background but cannot on its own qualify a document for indexing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub count: usize,
    pub from: String,
    pub to: String,
    pub reading: String,
    pub source: String,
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
        for example in examples {
            let Some(record) = &example.record else {
                continue;
            };
            if !seen.insert(source_document_key(&record.url)) {
                continue;
            }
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
                featured.get_or_insert((reading, &record.url));
            }
        }
        let (reading, source) = featured?;
        if days.len() < MIN_RECORDS {
            return None;
        }
        days.sort();
        Some(Self {
            count: days.len(),
            from: days[0].clone(),
            to: days[days.len() - 1].clone(),
            source: source.clone(),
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

/// Preserve the order of the editorial selections, even as newer articles
/// arrive. Only conversations with a live article and evidence can appear.
const SCENES: [&str; 6] = ["응원", "칭찬", "놀람", "장난·거절", "일상", "먹을 때"];

fn conversation_body(c: &Conversation) -> Markup {
    html! {
        div class="reply-example" {
            div class="reply-exchange" {
                p class="reply-situation" { (c.situation) }
                div class="reply-bubble" {
                    p { (c.reply) }
                    button type="button" data-copy=(c.reply) aria-label="밈 답장 복사" title="밈 답장 복사" {
                        svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true" {
                            rect x="8" y="8" width="13" height="13" rx="2" {}
                            path d="M15 4V3H3V15H4" {}
                        }
                        span { "복사" }
                    }
                }
                span role="status" data-reply-status {}
            }
            div class="reply-advice" {
                @if let Some(plain) = &c.plain {
                    h4 { "평소 말투로는" }
                    p { (plain) }
                }
                p class="reply-tip" { (c.tip) }
            }
        }
    }
}

pub fn detail_example(id: &str) -> Markup {
    html! {
        @if let Some(example) = conversation(id) {
            div class="reply-detail" {
                h3 { (kit::lead(Icon::PenLine, "밈캐치가 만든 예문")) }
                (conversation_body(example))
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
            let c = conversation(&item.short_id)?;
            let scene = c.scene.as_deref()?;
            Some((item, c, scene))
        })
        .collect();
    choices.sort_by_key(|(_, c, scene)| (SCENES.iter().position(|s| s == scene), c.order));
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
                    a href=(PATH) { "밈 사용법 전체 보기" (kit::icon(Icon::ChevronRight,"size-4")) }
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
                        div data-reply=(scene) hidden[i != 0] {
                            h3 {
                                a href=(format!("{}#meme-usage",meme_path(&item.short_id,&item.slug))) {
                                    (item.title) (kit::icon(Icon::ChevronRight,"size-4"))
                                }
                                span { "밈캐치 예문" }
                            }
                            (conversation_body(c))
                        }
                    }
                }
                div class="reply-foot" hidden {
                    span data-position {}
                    button type="button" data-next-reply { (kit::icon(Icon::RotateCcw, "size-4")) "다른 예문" }
                }
            }
        }
    }
}

/// Compact reading list. The record that motivated the reading remains next
/// to the interpretation on the linked document.
pub fn list(items: &[(&Item, &Recorded)]) -> Markup {
    html! {
        ul class="usage-list" {
            @for (item, record) in items {
                li data-entry data-example[conversation(&item.short_id).is_some()] data-mixed[!record.headlines_only] {
                    a href=(format!("{}#meme-usage", meme_path(&item.short_id, &item.slug))) data-recorded-meme {
                        div {
                            strong { (item.title) }
                            @if conversation(&item.short_id).is_some() { span class="has-example" { "예문" } }
                        }
                        p { (record.reading) }
                        span class="usage-meta" {
                            (if record.headlines_only { "기사 제목" } else { "공개 자료" })
                            " · 기록 " (record.count) "건 · " (record.period())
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
    let count: usize = items.iter().map(|(_, record)| record.count).sum();

    let head = Head {
        title: format!("{TITLE} — 밈 {}편, {count}건", items.len()),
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
            p class="page-lede" { "대화 예문은 밈캐치가 직접 지었습니다. 실제로 쓰인 말은 아래 기록에서 날짜와 출처를 확인할 수 있어요." }
            (picker(&items, false))
            section id="usage-library" aria-labelledby="usage-heading" {
                h2 id="usage-heading" { "실제로 쓰인 기록" }
                p class="mt-2 text-muted" { "밈 " (items.len()) "편의 공개 자료 " (count) "건을 마지막 기록 연도별로 모았어요." }
                div class="usage-tools" hidden {
                    label {
                        (kit::icon(Icon::Search, "size-5"))
                        input type="search" placeholder="밈 이름이나 해설로 찾기" aria-label="밈 이름이나 해설로 찾기" maxlength="100";
                    }
                    select aria-label="기록 유형" {
                        option value="all" { "전체 자료" }
                        option value="example" { "예문 있는 밈" }
                        option value="mixed" { "기사 제목 외 기록 포함" }
                    }
                    button type="button" data-reset-usage { "초기화" }
                }
                p role="status" data-match-count {}
                (by_year(&items))
            }
            div class="mt-8" { (kit::chip_link(Icon::ShieldCheck, "/editorial#signal", "신호를 정하는 방법")) }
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
    fn each_example_is_linked_to_a_reading_and_the_picker_has_complete_scenes() {
        let mut replies = HashSet::new();
        for (id, c) in CONVERSATIONS.iter() {
            assert!(READINGS.contains_key(id));
            assert!(replies.insert(&c.reply));
            assert!(!c.situation.is_empty() && !c.reply.is_empty() && !c.tip.is_empty());
            if let Some(scene) = &c.scene {
                assert!(SCENES.contains(&scene.as_str()));
                assert!(
                    c.plain
                        .as_ref()
                        .is_some_and(|p| !p.is_empty() && p != &c.reply)
                );
            }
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
            recorded: Some(Recorded {
                count: 3,
                from: "2020-01-01".to_owned(),
                to: to.to_owned(),
                reading: String::new(),
                source: String::new(),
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
