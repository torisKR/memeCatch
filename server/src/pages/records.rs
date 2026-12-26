//! `GET /records`: the memes whose real uses were collected, with what the
//! records showed. Read from the directory's cache; each record itself is on
//! its meme's page (`#meme-usage`). Without a recorded meme there is no page.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde_json::Value;

use super::directory::{self, Item};
use super::document::{self, Head, ShareImage};
use super::kit::{self, Icon};
use super::meme_detail::parse_usage_examples;
use super::{error, html as html_response, json_ld, not_found, path_and_query};
use crate::AppState;
use crate::routes::public::labels::meme_path;

pub const PATH: &str = "/records";
const TITLE: &str = "실제로 쓰인 기록";
const DESCRIPTION: &str = "밈을 설명한 글이 아니라 실제로 써먹은 기사 제목·공식 영상·공개 글을 찾아 날짜와 링크로 남겼습니다. 어떤 뜻으로 쓰였는지 밈마다 정리한 기록입니다.";
/// Fewer than this show no pattern, so the meme is not listed.
pub const MIN_RECORDS: usize = 3;
/// How many the home page shows.
const HOME: usize = 4;

/// What a meme's usage records come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub count: usize,
    /// The first and last day, `YYYY-MM-DD`.
    pub from: String,
    pub to: String,
    /// What the records showed (`usage_note`).
    pub note: String,
}

impl Recorded {
    pub fn read((examples, note): (&Value, Option<&str>)) -> Option<Self> {
        let mut days: Vec<String> = parse_usage_examples(examples)
            .into_iter()
            .filter_map(|example| Some(example.record?.observed_on))
            .collect();
        days.sort();
        (days.len() >= MIN_RECORDS).then(|| Self {
            count: days.len(),
            from: days[0].clone(),
            to: days[days.len() - 1].clone(),
            note: note.unwrap_or_default().trim().to_owned(),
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

/// The list itself, on this page and on the home page.
pub fn list(items: &[(&Item, &Recorded)]) -> Markup {
    html! {
        ul class="grid gap-3 sm:grid-cols-2" {
            @for (item, record) in items {
                li {
                    a href=(format!("{}#meme-usage", meme_path(&item.short_id, &item.slug))) data-recorded-meme class="block h-full rounded-xl border border-border bg-surface p-4 [word-break:keep-all] hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                        span class="block text-base font-bold" { (item.title) }
                        span class="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-sm font-semibold text-muted" {
                            span class="inline-flex items-center gap-1.5" { (kit::icon(Icon::BookCheck, "size-3.5 text-accent-text")) "기록 " (record.count) "건" }
                            span class="inline-flex items-center gap-1.5 tabular-nums" { (kit::icon(Icon::Calendar, "size-3.5")) (record.period()) }
                        }
                        @if !record.note.is_empty() {
                            span class="mt-2 line-clamp-3 text-sm leading-relaxed text-muted" { (record.note) }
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
            details class="group mt-4" open[index == 0] {
                summary class="inline-flex min-h-11 cursor-pointer list-none items-center gap-1.5 font-semibold text-foreground [&::-webkit-details-marker]:hidden" {
                    (kit::icon(Icon::Calendar, "size-4 text-accent-text"))
                    (year[0].1.to[..4]) "년까지 쓰임 · 밈 " (year.len()) "편"
                    (kit::icon(Icon::ChevronRight, "size-4 text-muted transition-transform group-open:rotate-90"))
                }
                div class="mt-2" { (list(year)) }
            }
        }
    }
}

/// The home page's part: the latest few, and the way to the rest.
pub fn home_section(catalog: &[Item]) -> Markup {
    let items = recorded(catalog);
    html! {
        @if !items.is_empty() {
            section aria-labelledby="home-records" class="home-block" {
                div class="home-heading" {
                    h2 id="home-records" { (kit::lead(Icon::BookCheck, TITLE)) }
                    a href=(PATH) class="home-more" { "밈 " (items.len()) "편 모두 보기" (kit::icon(Icon::ChevronRight, "size-4")) }
                }
                div class="mt-4" { (list(&items[..items.len().min(HOME)])) }
            }
        }
    }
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
    let first = items.iter().map(|(_, record)| &record.from[..4]).min();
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
            p class="page-lede" { "밈을 설명한 글이 아니라 실제로 써먹은 글을 찾아 날짜와 링크로 남깁니다. 제목을 누르면 기록을 하나씩 열어 볼 수 있습니다." }
            dl class="mt-4 flex flex-wrap gap-2" {
                (kit::fact(Icon::Layers, "밈", &format!("밈 {}편", items.len())))
                (kit::fact(Icon::BookCheck, "기록", &format!("기록 {count}건")))
                @if let Some(year) = first { (kit::fact(Icon::History, "가장 이른 기록", &format!("{year}년부터"))) }
            }
            div class="mt-6" { (by_year(&items)) }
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
               "source_url": "https://example.com/a", "observed_on": day})
    }

    #[test]
    fn a_meme_is_listed_from_three_real_uses_with_their_period() {
        let invented = json!({"situation": "상황", "text": "지어낸 말"});
        let two = json!([used("2024-02-19"), used("2005-11-23"), invented]);
        assert_eq!(Recorded::read((&two, None)), None);
        let three = json!([
            used("2024-02-19"),
            used("2005-11-23"),
            used("2014-03-07"),
            invented
        ]);
        let read = Recorded::read((&three, Some(" 세 갈래로 쓰였다. "))).unwrap();
        assert_eq!((read.count, read.note.as_str()), (3, "세 갈래로 쓰였다."));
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
                note: String::new(),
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
        assert!(years.find("2026년까지") < years.find("2021년까지"));
    }
}
