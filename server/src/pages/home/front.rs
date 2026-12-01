//! The home page's sections (02-plan §6.1): search, 「이번 주 밈」 when an
//! issue is out, the memes explained most recently, the ways into the
//! categories, and how a meme page is made. A section with nothing to show
//! is not drawn. Editions (`/en`, …) have the same page in their language,
//! without the Korean-only issue and category hubs.

use maud::{Markup, html};

use super::copy::Copy;
use super::localized;
use crate::pages::editor;
use crate::pages::kit::{self, Icon};
use crate::pages::labels::{self, SafetyLevel};
use crate::pages::meme_card::{self, CardMeme};
use crate::pages::weekly::{self, Issue, Item};

/// The address of a phrase card drawn as an image (`meme_card`'s owned
/// art): the home shows original scenes, never one (02-plan §6.1, S-3).
const PHRASE_CARD: &str = "/api/media/meme-card-art/";

/// Whether a rendered card shows a phrase card as its picture.
pub fn is_phrase_card(card: &Markup) -> bool {
    card.0.contains(PHRASE_CARD)
}

/// How many recent memes the page shows.
pub const RECENT: usize = 6;
/// The same group may follow itself once, not twice.
const RUN: usize = 2;

/// The latest issue, with its public items.
pub type Weekly = (&'static Issue, Vec<(&'static Item, CardMeme)>);

/// The group a meme counts in when the list is mixed: its category hub
/// (dance and challenge are both 챌린지), or its category.
fn group(category: &str) -> &str {
    labels::category_hub(category).map_or(category, |(label, _)| label)
}

/// Up to `limit` of `items` in their order, taking a later one first
/// whenever the next would make a group appear three times in a row.
pub fn mixed<T>(items: Vec<T>, limit: usize, category: impl Fn(&T) -> &str) -> Vec<T> {
    let mut rest: Vec<Option<T>> = items.into_iter().map(Some).collect();
    let mut out: Vec<T> = Vec::new();
    while out.len() < limit {
        let run: Vec<&str> = out
            .iter()
            .rev()
            .take(RUN)
            .map(|item| group(category(item)))
            .collect();
        let blocked =
            |item: &T| run.len() == RUN && run.iter().all(|g| *g == group(category(item)));
        let Some(next) = rest
            .iter()
            .position(|item| item.as_ref().is_some_and(|item| !blocked(item)))
        else {
            break;
        };
        out.extend(rest[next].take());
    }
    out
}

/// The recent memes the home may recommend: never a red-signalled one
/// (02-plan §4.7), mixed by category.
pub fn recent_mix<T>(items: Vec<T>, meme: impl Fn(&T) -> &CardMeme) -> Vec<T> {
    let allowed = items
        .into_iter()
        .filter(|item| meme(item).safety_level != Some(SafetyLevel::Red))
        .collect();
    mixed(allowed, RECENT, |item| meme(item).category.as_str())
}

fn hero(code: &str, copy: &Copy) -> Markup {
    let f = &copy.front;
    html! {
        section aria-labelledby="home-title" class="pt-2" {
            h1 id="home-title" class="page-title" { (f.title) }
            p class="page-lede" { (f.lede) }
            form role="search" action=(localized(code, "/search")) method="get" class="mt-5 flex max-w-2xl gap-2" {
                label for="home-search" class="sr-only" { (f.search_label) }
                input id="home-search" type="search" name="q" maxlength="120" autocomplete="off" placeholder=(f.search_placeholder) class="min-h-12 min-w-0 flex-1 rounded-full border border-border bg-surface px-5 text-base text-foreground placeholder:text-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";
                button type="submit" class="inline-flex min-h-12 shrink-0 items-center gap-2 rounded-full bg-accent-strong px-5 font-bold text-white transition-[filter] hover:brightness-95 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                    (kit::icon(Icon::Search, "size-5"))
                    (f.search_button)
                }
            }
        }
    }
}

fn weekly_section((issue, items): &Weekly) -> Markup {
    html! {
        section aria-labelledby="home-weekly" class="min-w-0 rounded-2xl border border-border bg-surface p-5 sm:p-6" {
            h2 id="home-weekly" class="text-xl font-bold" { (kit::lead(Icon::Newspaper, "이번 주 밈")) }
            p class="mt-1 text-sm text-muted" {
                "제" (issue.number) "호 · "
                time datetime=(issue.published.to_string()) { (weekly::korean_day(issue.published)) }
            }
            p class="mt-3 text-base leading-7 [word-break:keep-all]" { (issue.intro) }
            ol class="mt-4 flex flex-col divide-y divide-border" {
                @for (index, (_, meme)) in items.iter().enumerate() {
                    li class="flex gap-3 py-3" {
                        span aria-hidden="true" class="w-6 shrink-0 font-extrabold tabular-nums text-accent-text" { (format!("{:02}", index + 1)) }
                        div class="min-w-0" {
                            a href=(format!("{}#item-{}", issue.path(), index + 1)) class="font-bold hover:text-accent-text" { (meme.title) }
                            @if !meme.summary.is_empty() {
                                p class="mt-0.5 line-clamp-1 text-sm text-muted" { (meme.summary) }
                            }
                            @if let Some(level) = meme.safety_level {
                                div class="mt-1.5" { (meme_card::safety_badge(level)) }
                            }
                        }
                    }
                }
            }
            div class="mt-4" { (kit::chip_link(Icon::Newspaper, &issue.path(), "이번 호 전체 읽기")) }
        }
    }
}

fn recent_section(code: &str, copy: &Copy, cards: &[Markup], beside: bool) -> Markup {
    let f = &copy.front;
    let all = if code == "ko" {
        "/explore?sort=recent".to_owned()
    } else {
        localized(code, "/explore")
    };
    let columns = if beside {
        "sm:grid-cols-3 lg:grid-cols-2"
    } else {
        "sm:grid-cols-3"
    };
    html! {
        section aria-labelledby="home-recent" class="min-w-0" {
            div class="flex items-center justify-between gap-3" {
                h2 id="home-recent" class="text-xl font-bold" { (kit::lead(Icon::Clock, &f.recent)) }
                a href=(all) class="inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-text hover:underline" {
                    (f.recent_all) (kit::icon(Icon::ChevronRight, "size-4"))
                }
            }
            ul class={"mt-4 grid snap-x snap-mandatory auto-cols-[72%] grid-flow-col gap-4 overflow-x-auto pb-2 sm:auto-cols-auto sm:grid-flow-row sm:overflow-visible " (columns)} {
                @for card in cards {
                    li class="min-w-0 snap-start" { (card) }
                }
            }
        }
    }
}

/// The category hubs, and the works hub when T3's works data has one
/// (`works_href`: `None` draws no chip).
fn entry(code: &str, copy: &Copy, works_href: Option<&str>) -> Markup {
    let f = &copy.front;
    html! {
        section aria-labelledby="home-entry" class="mt-12" {
            h2 id="home-entry" class="text-xl font-bold" { (kit::lead(Icon::Compass, &f.entry)) }
            div class="mt-4 flex flex-wrap gap-2" {
                @if code == "ko" {
                    (weekly::hub_links())
                    @if let Some(href) = works_href {
                        (kit::chip_link(Icon::Film, href, "작품별"))
                    }
                } @else {
                    (kit::chip_link(Icon::Layers, &localized(code, "/explore"), &f.browse))
                    (kit::chip_link(Icon::Search, &localized(code, "/search"), &f.search_label))
                }
            }
        }
    }
}

fn how(copy: &Copy) -> Markup {
    let f = &copy.front;
    let marks = [Icon::Film, Icon::Link, Icon::Scale, Icon::History];
    let steps: Vec<(Icon, &str)> = marks
        .into_iter()
        .zip(f.steps.iter().map(String::as_str))
        .collect();
    html! {
        section aria-labelledby="home-how" class="mt-12 rounded-2xl border border-border bg-surface p-5 sm:p-6" {
            h2 id="home-how" class="text-xl font-bold" { (kit::lead(Icon::ShieldCheck, &f.how)) }
            div class="mt-5 max-w-2xl" { (kit::steps(&f.steps_label, &steps)) }
            div class="mt-5 flex flex-wrap gap-2" {
                (kit::chip_link(Icon::BookCheck, "/editorial", &f.editorial))
                (kit::chip_link(Icon::PenLine, editor::URL, &f.editor))
            }
        }
    }
}

/// The page below the frame. `ad` is the slot after the recent memes.
pub fn view(
    code: &str,
    copy: &Copy,
    weekly: Option<&Weekly>,
    recent: &[Markup],
    ad: Markup,
    works_href: Option<&str>,
) -> Markup {
    let weekly = weekly.filter(|(_, items)| !items.is_empty());
    let recent = (!recent.is_empty()).then_some(recent);
    let both = weekly.is_some() && recent.is_some();
    html! {
        (hero(code, copy))
        @if weekly.is_some() || recent.is_some() {
            div class=(if both { "mt-10 grid items-start gap-10 lg:grid-cols-2" } else { "mt-10" }) {
                @if let Some(weekly) = weekly { (weekly_section(weekly)) }
                @if let Some(cards) = recent { (recent_section(code, copy, cards, both)) }
            }
        }
        (ad)
        (entry(code, copy, works_href))
        (how(copy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_group_runs_three_times() {
        let items = vec![
            "dance",
            "challenge",
            "dance",
            "song",
            "phrase",
            "phrase",
            "phrase",
            "image",
        ];
        let mixed = mixed(items, 6, |item| item);
        assert_eq!(
            mixed,
            ["dance", "challenge", "song", "dance", "phrase", "phrase"]
        );
        for window in mixed.windows(3) {
            assert!(
                !(group(window[0]) == group(window[1]) && group(window[1]) == group(window[2]))
            );
        }
    }

    #[test]
    fn a_phrase_card_is_recognised_by_its_art() {
        assert!(is_phrase_card(
            &html! { img src="/api/media/meme-card-art/a.webp"; }
        ));
        assert!(!is_phrase_card(
            &html! { img src="https://i.ytimg.com/vi/x/hqdefault.jpg"; }
        ));
    }

    #[test]
    fn a_single_group_stops_after_two() {
        assert_eq!(mixed(vec!["dance"; 6], 6, |item| item).len(), 2);
    }

    #[test]
    fn a_page_without_issue_or_memes_says_nothing_about_them() {
        let copy = super::super::copy::copy("ko");
        let html = view("ko", copy, None, &[], html! {}, None).into_string();
        assert!(!html.contains("home-weekly"));
        assert!(!html.contains("home-recent"));
        for empty in [
            "아직 없어요",
            "곧 열려요",
            "집계 중",
            "가져오고 있어요",
            "0일 연속",
        ] {
            assert!(!html.contains(empty), "{empty}");
        }
        assert!(html.contains(r#"href="/slang""#));
        assert!(!html.contains("작품별"));
    }
}
