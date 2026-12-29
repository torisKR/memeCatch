//! 「이번 주 밈」 (02-plan §6.3): hand-edited weekly issues kept in the
//! repository (`data/editorial/weekly/{yyyy}-w{ww}.json`, read at build
//! time), each listing the public memes that spread that week with a short
//! note on why and its sources.
//!
//! `GET /weekly` is the series: what it is, the latest issue and the past
//! ones. `GET /weekly/{slug}` is one issue. Nothing is filled in
//! automatically: an item whose meme is not public is left out.

use std::{cmp::Reverse, sync::LazyLock};

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::{Deserialize, Deserializer, de};
use time::Date;

use super::ads::{self, Placement};
use super::document::{self, Head, ShareImage, Site};
use super::kit::{self, Icon};
use super::labels::SafetyLevel;
use super::meme_card::{self, CardMeme};
use super::{dates, editor, html_cached, json_ld, path_and_query};
use crate::AppState;
use crate::db::Db;

#[derive(Debug, Deserialize)]
pub struct Issue {
    pub slug: String,
    pub number: u32,
    pub title: String,
    #[serde(deserialize_with = "issue_date")]
    pub published: Date,
    #[serde(default, deserialize_with = "optional_issue_date")]
    pub modified: Option<Date>,
    pub intro: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Deserialize)]
pub struct Item {
    pub short_id: String,
    pub why_now: String,
    pub sources: Vec<String>,
}

fn parse_issue_date(text: &str) -> Option<Date> {
    if text.len() != 10 {
        return None;
    }
    dates::parse(text).map(|date| date.date())
}

fn issue_date<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Date, D::Error> {
    let text = String::deserialize(deserializer)?;
    parse_issue_date(&text).ok_or_else(|| de::Error::custom("expected YYYY-MM-DD"))
}

fn optional_issue_date<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Date>, D::Error> {
    Option::<String>::deserialize(deserializer)?
        .map(|text| parse_issue_date(&text).ok_or_else(|| de::Error::custom("expected YYYY-MM-DD")))
        .transpose()
}

/// The issues that are out today in Seoul, newest first. An issue can be
/// merged ahead of its week; it stays off every page until its `published` day.
pub fn issues() -> Vec<&'static Issue> {
    let seoul = time::UtcOffset::from_hms(9, 0, 0).expect("valid offset");
    issues_on(time::OffsetDateTime::now_utc().to_offset(seoul).date())
}

fn issues_on(today: Date) -> Vec<&'static Issue> {
    all_issues()
        .iter()
        .filter(|issue| issue.published <= today)
        .collect()
}

/// All repository issues, newest first by issue number, including ones not out yet.
fn all_issues() -> &'static [Issue] {
    const FILES: &[&str] = include!(concat!(env!("OUT_DIR"), "/weekly_issues.rs"));
    static ISSUES: LazyLock<Vec<Issue>> = LazyLock::new(|| {
        let mut issues: Vec<Issue> = FILES
            .iter()
            .map(|file| serde_json::from_str(file).expect("valid weekly issue JSON"))
            .collect();
        issues.sort_by_key(|issue| Reverse(issue.number));
        issues
    });
    &ISSUES
}

pub fn issues_for(short_id: &str) -> Vec<&'static Issue> {
    issues()
        .into_iter()
        .filter(|issue| issue.items.iter().any(|item| item.short_id == short_id))
        .collect()
}

impl Issue {
    pub fn path(&self) -> String {
        format!("/weekly/{}", self.slug)
    }

    /// The heading: the title and the issue's number.
    pub fn heading(&self) -> String {
        format!("{} (제{}호)", self.title, self.number)
    }

    fn date_text(date: Date) -> String {
        date.to_string()
    }
}

/// `2026년 12월 1일`.
pub fn korean_day(date: Date) -> String {
    dates::korean_date(date.midnight().assume_offset(time::UtcOffset::UTC))
}

/// The series as the pages say it, in one paragraph.
pub const ABOUT: &str = "매주 한 번, 그 주에 실제로 많이 쓰인 밈을 3~5개 골라 왜 지금 퍼졌는지 정리합니다. 자동으로 모은 순위가 아니라, 편집자가 기사와 공식 게시물 같은 원문을 직접 열어 확인한 사실만 씁니다. 항목마다 원문 링크를 달고, 밈 문서에는 원본 장면과 뜻·유래·쓰임을 따로 정리해 두었습니다.";
/// The `Cache-Control`: the browser checks every visit, so HTML kept from before a deploy never links CSS the deploy removed.
const CACHE: &str = "public, max-age=0, must-revalidate, s-maxage=300";
const SCAN: usize = 20;
/// The ad slots of an issue: after the second item, and after the fourth
/// when there are four or more.
const AD_AFTER: [usize; 2] = [2, 4];

/// The issue's items whose meme is public and not red-signalled, in the
/// issue's order, with the meme's card. `None` when the read failed.
pub async fn public_items<'a>(db: &Db, issue: &'a Issue) -> Option<Vec<(&'a Item, CardMeme)>> {
    let ids: Vec<&str> = issue
        .items
        .iter()
        .map(|item| item.short_id.as_str())
        .collect();
    let memes = meme_card::indexable(
        db,
        "m.moderation_status = 'approved' and m.short_id = any(string_to_array($1, ','))",
        "m.published_at desc",
        SCAN,
        SCAN,
        vec![ids.join(",")],
    )
    .await
    .inspect_err(|error| tracing::warn!(%error, issue = issue.slug, "weekly items not read"))
    .ok()?;
    Some(pair(issue, memes))
}

fn pair(issue: &Issue, memes: Vec<CardMeme>) -> Vec<(&Item, CardMeme)> {
    issue
        .items
        .iter()
        .filter_map(|item| {
            let meme = memes.iter().find(|meme| meme.short_id == item.short_id)?;
            (meme.safety_level != Some(SafetyLevel::Red)).then(|| (item, meme.clone()))
        })
        .collect()
}

/// The host of a source, as its label: `www.newsis.com` → `newsis.com`.
fn source_label(url: &str) -> String {
    let host = url
        .split_once("://")
        .map_or(url, |(_, rest)| rest)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    host.strip_prefix("www.").unwrap_or(host).to_owned()
}

/// Every source of the shown items once, numbered in order of first use.
fn numbered_sources<'a>(items: &[(&'a Item, CardMeme)]) -> Vec<&'a str> {
    let mut sources: Vec<&str> = Vec::new();
    for (item, _) in items {
        for source in &item.sources {
            if !sources.contains(&source.as_str()) {
                sources.push(source);
            }
        }
    }
    sources
}

fn breadcrumb(trail: &[(&str, Option<&str>)]) -> Markup {
    html! {
        nav aria-label="브레드크럼" class="text-sm text-muted" {
            ol class="flex flex-wrap items-center gap-1" {
                @for (index, (label, href)) in trail.iter().enumerate() {
                    @if index > 0 { li aria-hidden="true" { "›" } }
                    li {
                        @if let Some(href) = href {
                            a class="hover:text-foreground" href=(href) { (label) }
                        } @else {
                            span aria-current="page" { (label) }
                        }
                    }
                }
            }
        }
    }
}

fn item_block(index: usize, item: &Item, meme: &CardMeme, sources: &[&str]) -> Markup {
    let path = meme.path();
    html! {
        article id=(format!("item-{}", index + 1)) class="border-t border-border py-6" {
            div class="flex items-baseline gap-3" {
                span aria-hidden="true" class="text-2xl font-extrabold tabular-nums text-accent-text" { (format!("{:02}", index + 1)) }
                h2 class="text-xl font-bold tracking-tight" {
                    a href=(path) class="hover:text-accent-text" { (meme.title) }
                }
            }
            dl class="mt-3 flex flex-wrap items-center gap-2" {
                @if let Some(level) = meme.safety_level {
                    div { dt class="sr-only" { "사용 신호" } dd { (meme_card::safety_badge(level)) } }
                }
                @if let Some(year) = meme.definite_year {
                    (kit::fact(Icon::Calendar, "처음 나온 해", &format!("{year}년")))
                }
            }
            p class="mt-3 text-base leading-7 text-foreground [word-break:keep-all]" {
                (item.why_now)
                @for source in &item.sources {
                    @if let Some(number) = sources.iter().position(|known| known == source) {
                        " "
                        a href=(format!("#source-{}", number + 1)) class="text-sm font-semibold text-accent-text" aria-label=(format!("출처 {}", number + 1)) {
                            "[" (number + 1) "]"
                        }
                    }
                }
            }
            div class="mt-4" { (kit::chip_link(Icon::BookOpen, &path, "밈 문서 보기")) }
        }
    }
}

fn issue_body(site: &Site, issue: &Issue, items: &[(&Item, CardMeme)]) -> Markup {
    let sources = numbered_sources(items);
    let published = Issue::date_text(issue.published);
    let modified = issue.modified.map(Issue::date_text);
    let (older, newer) = neighbours(issue);
    html! {
        (breadcrumb(&[("홈", Some("/")), ("이번 주 밈", Some("/weekly")), (&format!("제{}호", issue.number), None)]))
        h1 class="page-title mt-3" { (issue.heading()) }
        div class="mt-3 flex flex-wrap items-center gap-x-3 gap-y-1" {
            (editor::byline(Some(&published), modified.as_deref()))
            span class="text-sm text-muted" { (items.len()) "개" }
        }
        p class="page-lede" { (issue.intro) }
        div class="mt-6" {
            @for (index, (item, meme)) in items.iter().enumerate() {
                (item_block(index, item, meme, &sources))
                // After the second and the fourth item: the item's number names
                // the slot (`ads::Placement::WeeklyAfterItem`).
                @if AD_AFTER.contains(&(index + 1)) {
                    (ads::slot(site, Placement::WeeklyAfterItem(u8::try_from(index + 1).unwrap_or(u8::MAX)), true))
                }
            }
        }
        @if !sources.is_empty() {
            section aria-labelledby="weekly-sources" class="mt-4 border-t border-border pt-6" {
                h2 id="weekly-sources" class="text-lg font-bold" { (kit::lead(Icon::Link, "출처")) }
                ol class="mt-3 flex flex-col gap-2 text-sm" {
                    @for (index, source) in sources.iter().enumerate() {
                        li id=(format!("source-{}", index + 1)) class="flex gap-2" {
                            span class="tabular-nums text-muted" { "[" (index + 1) "]" }
                            a href=(source) rel="noopener" class="break-all text-accent-text underline underline-offset-2" { (source_label(source)) " ↗" }
                        }
                    }
                }
            }
        }
        @if older.is_some() || newer.is_some() {
            nav aria-label="다른 호" class="mt-8 flex flex-wrap justify-between gap-3" {
                @if let Some(older) = older {
                    a href=(older.path()) rel="prev" class="inline-flex min-h-11 items-center rounded-full border border-border px-4 text-sm font-semibold hover:border-accent" { "‹ 지난 호: 제" (older.number) "호" }
                }
                @if let Some(newer) = newer {
                    a href=(newer.path()) rel="next" class="ml-auto inline-flex min-h-11 items-center rounded-full border border-border px-4 text-sm font-semibold hover:border-accent" { "다음 호: 제" (newer.number) "호 ›" }
                }
            }
        }
    }
}

/// The issues before and after `issue`, by number.
fn neighbours(issue: &Issue) -> (Option<&'static Issue>, Option<&'static Issue>) {
    let find = |number: u32| issues().into_iter().find(|other| other.number == number);
    (
        issue.number.checked_sub(1).and_then(find),
        issue.number.checked_add(1).and_then(find),
    )
}

/// The way into the category hubs (`labels::category_hub`).
pub fn hub_links() -> Markup {
    html! {
        div class="flex flex-wrap gap-2" {
            (kit::chip_link(Icon::Quote, "/slang", "유행어·줄임말"))
            (kit::chip_link(Icon::Activity, "/collections/challenge", "챌린지"))
            (kit::chip_link(Icon::Play, "/collections/song", "밈송"))
            (kit::chip_link(Icon::Film, "/collections/image", "짤·장면"))
            (kit::chip_link(Icon::History, "/timeline", "연도별"))
        }
    }
}

pub async fn issue_page(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let Some(issue) = issues().into_iter().find(|issue| issue.slug == slug) else {
        return crate::fallback::not_found(&state, &request);
    };
    let site = &state.pages.site;
    let items = public_items(&state.db, issue).await.unwrap_or_default();
    let path = issue.path();
    let head = Head {
        title: issue.heading(),
        description: Some(super::meme_detail::seo::intro_excerpt(&issue.intro)),
        canonical: Some(path.clone()),
        image: Some(ShareImage::site_default(site)),
        article: true,
        ads: Some(ads::Page::WeeklyIssue),
        ..Head::default()
    };
    let published = Issue::date_text(issue.published);
    let modified = issue.modified.map(Issue::date_text);
    let list: Vec<(String, String)> = items
        .iter()
        .map(|(_, meme)| (meme.title.clone(), meme.path()))
        .collect();
    let main = html! {
        main class="mx-auto max-w-3xl px-4 pb-14 pt-8" {
            (json_ld::collection_page(site, &issue.heading(), Some(&issue.intro), &path, list.len(), 0, &list))
            (json_ld::article(site, &path, &issue.heading(), Some(&published), modified.as_deref()))
            (issue_body(site, issue, &items))
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head, path_and_query(&request), main),
    )
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let all = issues();
    let latest = match all.first().copied() {
        Some(issue) => public_items(&state.db, issue)
            .await
            .map(|items| (issue, items)),
        None => None,
    };
    let head = Head {
        title: "이번 주 밈 — 매주 편집자가 고른 밈".to_owned(),
        description: Some("매주 많이 쓰인 밈 3~5개를 골라 왜 지금 퍼졌는지 정리합니다. 편집자가 확인한 기사와 공식 게시물을 연결하고, 각 해설에서 원본 장면과 뜻·유래·쓰임을 살펴봅니다.".to_owned()),
        canonical: Some("/weekly".to_owned()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let list: Vec<(String, String)> = all
        .iter()
        .map(|issue| (issue.heading(), issue.path()))
        .collect();
    let main = html! {
        main class="mx-auto max-w-3xl px-4 pb-14 pt-8" {
            @if !list.is_empty() {
                (json_ld::collection_page(site, "이번 주 밈", Some(ABOUT), "/weekly", list.len(), 0, &list))
            }
            (breadcrumb(&[("홈", Some("/")), ("이번 주 밈", None)]))
            h1 class="page-title mt-3" { (kit::lead(Icon::Newspaper, "이번 주 밈")) }
            p class="page-lede" { (ABOUT) }
            @if let Some((issue, items)) = &latest {
                section aria-labelledby="weekly-latest" class="mt-8 rounded-2xl border border-border bg-surface p-5 sm:p-6" {
                    p class="text-sm font-semibold text-muted" {
                        "최신 호 · 제" (issue.number) "호 · " time datetime=(Issue::date_text(issue.published)) { (korean_day(issue.published)) }
                    }
                    h2 id="weekly-latest" class="mt-1 text-xl font-bold" {
                        a href=(issue.path()) class="hover:text-accent-text" { (issue.title) }
                    }
                    p class="mt-2 text-base leading-7 [word-break:keep-all]" { (issue.intro) }
                    @if !items.is_empty() {
                        ol class="mt-4 flex flex-col gap-1.5" {
                            @for (index, (_, meme)) in items.iter().enumerate() {
                                li class="flex gap-2" {
                                    span aria-hidden="true" class="w-6 shrink-0 font-bold tabular-nums text-accent-text" { (format!("{:02}", index + 1)) }
                                    a href=(format!("{}#item-{}", issue.path(), index + 1)) class="font-semibold hover:text-accent-text" { (meme.title) }
                                }
                            }
                        }
                    }
                    div class="mt-5" { (kit::chip_link(Icon::Newspaper, &issue.path(), "이번 호 전체 읽기")) }
                }
            }
            @if all.len() > 1 {
                section aria-labelledby="weekly-archive" class="mt-10" {
                    h2 id="weekly-archive" class="text-lg font-bold" { (kit::lead(Icon::History, "지난 호")) }
                    ul class="mt-3 flex flex-col divide-y divide-border" {
                        @for issue in &all[1..] {
                            li class="flex flex-wrap items-baseline justify-between gap-2 py-3" {
                                a href=(issue.path()) class="font-semibold hover:text-accent-text" { (issue.heading()) }
                                time class="text-sm text-muted" datetime=(Issue::date_text(issue.published)) { (korean_day(issue.published)) }
                            }
                        }
                    }
                }
            }
            section aria-labelledby="weekly-hubs" class="mt-10" {
                h2 id="weekly-hubs" class="text-lg font-bold" { (kit::lead(Icon::Compass, "분류로 찾기")) }
                div class="mt-3" { (hub_links()) }
            }
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head, path_and_query(&request), main),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(short_id: &str, level: Option<SafetyLevel>) -> CardMeme {
        CardMeme {
            id: short_id.to_owned(),
            category: "phrase".to_owned(),
            short_id: short_id.to_owned(),
            slug: short_id.to_owned(),
            title: short_id.to_owned(),
            summary: String::new(),
            safety_level: level,
            origin_year: Some(2026),
            definite_year: Some(2026),
            trend_score: None,
            contents: Vec::new(),
        }
    }

    fn issue(ids: &[&str]) -> Issue {
        Issue {
            slug: "2026-w49".to_owned(),
            number: 1,
            title: "이번 주 밈".to_owned(),
            published: Date::from_calendar_date(2026, time::Month::December, 1).unwrap(),
            modified: None,
            intro: "소개".to_owned(),
            items: ids
                .iter()
                .map(|id| Item {
                    short_id: (*id).to_owned(),
                    why_now: "해설".to_owned(),
                    sources: vec![
                        format!("https://www.example.com/{id}"),
                        "https://news.example/a".to_owned(),
                    ],
                })
                .collect(),
        }
    }

    #[test]
    fn only_public_items_that_are_not_red_are_shown_in_the_issue_order() {
        let issue = issue(&["a", "b", "c", "d"]);
        let memes = vec![
            card("c", Some(SafetyLevel::Green)),
            card("a", None),
            card("d", Some(SafetyLevel::Red)),
        ];
        let shown: Vec<&str> = pair(&issue, memes)
            .iter()
            .map(|(item, _)| item.short_id.as_str())
            .collect();
        assert_eq!(shown, ["a", "c"]);
    }

    #[test]
    fn sources_are_numbered_once_and_labelled_by_host() {
        let issue = issue(&["a", "b"]);
        let items = pair(&issue, vec![card("a", None), card("b", None)]);
        assert_eq!(
            numbered_sources(&items),
            [
                "https://www.example.com/a",
                "https://news.example/a",
                "https://www.example.com/b"
            ]
        );
        assert_eq!(
            source_label("https://www.newsis.com/view/1?x=2"),
            "newsis.com"
        );
    }

    #[test]
    fn ads_follow_the_second_and_fourth_items() {
        let site = Site {
            url: "https://memes.example".to_owned(),
            ga_id: None,
            posthog_key: None,
            posthog_host: None,
            adsense_client: Some(ads::CLIENT_ID.to_owned()),
            ads_loader: true,
            ads_slots: true,
            adsense_slot_inarticle: Some("111".to_owned()),
            adsense_slot_display: Some("222".to_owned()),
            css_href: String::new(),
            js_href: String::new(),
            page_js: Vec::new(),
            page_css: Vec::new(),
            works_public: Default::default(),
        };
        for count in 1..=5 {
            let ids: Vec<String> = (0..count).map(|n| n.to_string()).collect();
            let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
            let issue = issue(&refs);
            let items = pair(&issue, ids.iter().map(|id| card(id, None)).collect());
            let html = issue_body(&site, &issue, &items).into_string();
            assert_eq!(html.matches("<article").count(), count);
            assert!(!html.contains("자동으로 모았"));
            // A slot follows the second and the fourth item, named by that item.
            let slots: Vec<&str> = html
                .split(r#"data-ad-placement=""#)
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap_or_default())
                .collect();
            let expected: &[&str] = match count {
                1 => &[],
                2 | 3 => &["weekly-after-item-2"],
                _ => &["weekly-after-item-2", "weekly-after-item-4"],
            };
            assert_eq!(slots, expected, "{count} items");
            if count >= 2 {
                let second = html.match_indices("</article>").nth(1).unwrap().0;
                assert!(
                    html[second..].starts_with("</article>")
                        && html[second..].contains("weekly-after-item-2")
                );
                assert!(html.find("weekly-after-item-2").unwrap() > second);
            }
        }
    }

    #[test]
    fn an_issue_written_ahead_goes_out_on_its_published_day() {
        for issue in all_issues() {
            let eve = issue.published.previous_day().unwrap();
            assert!(
                !issues_on(eve).iter().any(|out| out.slug == issue.slug),
                "{} before {}",
                issue.slug,
                issue.published
            );
            assert!(
                issues_on(issue.published)
                    .iter()
                    .any(|out| out.slug == issue.slug),
                "{} on its day",
                issue.slug
            );
        }
        let on = issues_on(Date::from_calendar_date(2026, time::Month::December, 1).unwrap());
        assert!(
            on.windows(2).all(|pair| pair[0].number > pair[1].number),
            "newest first"
        );
    }

    #[test]
    fn every_repository_issue_follows_the_editing_rules() {
        let mut numbers = Vec::new();
        for issue in all_issues() {
            assert!(
                issue.slug.len() == 8 && issue.slug.as_bytes()[4..6] == *b"-w",
                "{} is yyyy-www",
                issue.slug
            );
            assert!((3..=5).contains(&issue.items.len()), "{}", issue.slug);
            assert!(!issue.intro.trim().is_empty());
            for item in &issue.items {
                let chars = item.why_now.chars().count();
                assert!(
                    (150..=300).contains(&chars),
                    "{} why_now is {chars}",
                    item.short_id
                );
                assert!(!item.sources.is_empty(), "{} has a source", item.short_id);
                assert!(item.sources.iter().all(|url| url.starts_with("https://")));
            }
            assert!(
                issue
                    .modified
                    .is_none_or(|modified| modified >= issue.published)
            );
            numbers.push(issue.number);
        }
        let expected: Vec<u32> = (1..=u32::try_from(numbers.len()).unwrap()).rev().collect();
        assert_eq!(numbers, expected, "issues are numbered 1.. without gaps");
    }
}
