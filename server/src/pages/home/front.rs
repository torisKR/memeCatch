//! The home page's sections (02-plan §6.1): search, 「이번 주 밈」 when an
//! issue is out, the memes explained most recently, the ways into the
//! categories, and how a meme page is made. A section with nothing to show
//! is not drawn. Editions (`/`, `/ja`, …) have the same page in their language,
//! without the Korean-only issue and category hubs.

use maud::{Markup, html};

use super::copy::Copy;
use super::localized;
use crate::pages::editor;
use crate::pages::i18n::Locale;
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

/// The title stays a single, readable heading. Only the marked words take
/// the ink colour, so a different translation never needs a forced line break.
fn title(code: &str, text: &str) -> Markup {
    let accent = match code {
        "ko" => "왜 웃길까",
        "ja" => "元の場面",
        "zh" => "原始片段",
        "zh-tw" => "原始片段",
        _ => "explained",
    };
    // What the marked word turns through (ui/motion.js): the parts of a
    // meme document. Korean only, where each reads on with the same ending.
    let turns = (code == "ko").then_some("무슨 뜻일까|언제 쓸까|왜 유행할까");
    html! {
        h1 id="home-title" class="home-title" {
            @if let Some((before, after)) = text.split_once(accent) {
                span { (before) }
                span { em data-word-roll=[turns] { (accent) } (after) }
            } @else { (text) }
        }
    }
}

fn television(code: &str, copy: &Copy) -> Markup {
    let (prev, next, tune) = match code {
        "ko" => ("이전 채널", "다음 채널", "TV 채널 돌리기"),
        "ja" => ("前のチャンネル", "次のチャンネル", "チャンネルを変える"),
        "zh" => ("上一频道", "下一频道", "切换频道"),
        "zh-tw" => ("上一頻道", "下一頻道", "切換頻道"),
        _ => ("Previous channel", "Next channel", "Change TV channel"),
    };
    html! {
        div class="home-tv" data-tv {
            div class="home-receiver" data-tv-receiver {
                img src="/brand/archive-tv.webp?v=lol" alt="" aria-hidden="true" width="1400" height="980" fetchpriority="high" draggable="false" data-tv-still;
                button type="button" class="home-tune" data-tv-tune aria-label=(tune) hidden {}
            }
            div class="home-dial" data-tv-controls {
                button type="button" aria-label=(prev) data-tv-step="-1" hidden {
                    (kit::icon(Icon::ChevronRight, "size-5 rotate-180"))
                }
                a href=(localized(code, "/explore")) data-tv-link aria-live="polite" aria-atomic="true" {
                    span data-tv-number { "CH. 01" }
                    span data-tv-title { (if code == "ko" { &copy.front.browse } else { &copy.front.recent_all }) }
                    svg class="size-4 shrink-0" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                        path d="M4 16 16 4M5 4h11v11" {}
                    }
                }
                button type="button" aria-label=(next) data-tv-step="1" hidden {
                    (kit::icon(Icon::ChevronRight, "size-5"))
                }
            }
        }
    }
}

fn hero(
    code: &str,
    copy: &Copy,
    weekly: Option<&Weekly>,
    has_replies: bool,
    has_essays: bool,
) -> Markup {
    let f = &copy.front;
    html! {
        section aria-labelledby="home-title" class="home-hero" {
            div class="home-intro" {
                @if code == "ko" { p class="essay-eyebrow" { "한국 밈과 인터넷 문화" } }
                (title(code, &f.title))
                @if !f.lede.is_empty() { p class="home-lede" { (f.lede) } }
                form role="search" action=(localized(code, "/search")) method="get" class="home-search" {
                    label for="home-search" class="sr-only" { (f.search_label) }
                    input id="home-search" type="search" name="q" maxlength="120" autocomplete="off" enterkeyhint="search" placeholder=(f.search_placeholder);
                    button type="submit" {
                        (kit::icon(Icon::Search, "size-6"))
                        span class="sr-only" { (f.search_button) }
                    }
                }
                @if code == "en" {
                    div class="home-keywords" {
                        (kit::chip_link(Icon::Compass, "/en/explore", "Browse K-memes"))
                        (kit::chip_link(Icon::BookCheck, "/en/guides", "Korean meme & slang guides"))
                        (kit::chip_link(Icon::MessagesSquare, "#starter", "Try three phrases"))
                    }
                } @else if has_essays {
                    @if has_replies {
                        div class="home-keywords" {
                            (kit::chip_link(Icon::MessagesSquare, "/records", "밈 사용법"))
                        }
                    }
                } @else if let Some((_, items)) = weekly {
                    div class="home-keywords" {
                        @if has_replies {
                            a href="/records" class="gap-1" { (kit::icon(Icon::MessagesSquare, "size-4 text-accent-text")) "밈 사용법" }
                        }
                        @for (_, meme) in items.iter().take(if has_replies { 2 } else { 3 }) {
                            a href=(meme.path()) title=(meme.title) {
                                span aria-hidden="true" { "#" } (meme.title)
                            }
                        }
                    }
                } @else if code == "ko" {
                    div class="home-keywords" {
                        (kit::chip_link(Icon::Newspaper, "/weekly", "이번 주 밈"))
                        (kit::chip_link(Icon::Compass, "/memes/random", "아무 밈이나 보기"))
                    }
                }
            }
            (television(code, copy))
        }
    }
}

fn guide_hub_section() -> Markup {
    html! {
        section class="home-block" aria-labelledby="home-guides" {
            div class="home-heading" {
                h2 id="home-guides" { (kit::lead(Icon::BookCheck, "Start with a guide")) }
                a href=(crate::pages::documents::en_guides::INDEX_PATH) class="home-more" {
                    "All Korean meme & slang guides" (kit::icon(Icon::ChevronRight, "size-4"))
                }
            }
            ul class="mt-4 grid gap-4 sm:grid-cols-2" {
                @for guide in crate::pages::documents::en_guides::guides() {
                    li class="rounded-2xl border border-border bg-surface p-5" {
                        p class="text-xs font-bold uppercase tracking-[0.12em] text-accent-text" { (guide.topic) }
                        h3 class="mt-1.5 text-lg font-bold leading-snug" {
                            a href=(format!("/en/guides/{}", guide.slug)) class="underline decoration-transparent underline-offset-4 hover:decoration-current" {
                                (guide.title)
                            }
                        }
                        p class="mt-2 text-sm leading-relaxed text-muted" { (guide.description) }
                    }
                }
            }
        }
    }
}

fn starter() -> Markup {
    let examples = [
        (
            "오히려 좋아",
            "ohiryeo joa",
            "Even better!",
            "“The café’s closed.” “Even better! Let’s get street food.”",
            "You’re putting a funny spin on your own setback. It can sound dismissive if someone else is upset.",
        ),
        (
            "드루와",
            "deuruwa",
            "Bring it on!",
            "Your friend wants a rematch. You grin and say “Bring it on!”",
            "This playful spelling of “come here” sounds like a challenge. Save it for friends who know you’re joking.",
        ),
        (
            "떡지순례",
            "tteok-jisullye",
            "Rice cake pilgrimage",
            "A friend maps out six rice cake shops for one afternoon. That’s a rice cake pilgrimage.",
            "It blends tteokjip (rice cake shop) with seongjisullye (pilgrimage). Try it as a caption for your next food tour.",
        ),
    ];
    html! {
        section class="home-block work-comparison" aria-labelledby="starter" {
            h2 id="starter" { "Three K-memes you can use" }
            p class="mt-3 max-w-3xl leading-relaxed" {
                "K-memes are jokes, quotes and reactions people share online in Korea. A line from a film can turn into a friendly dare. A word for a pilgrimage can become a joke about dessert. Open a phrase to hear how it reads in a conversation."
            }
            div class="context-practice" {
                @for (index, (term, reading, meaning, example, tone)) in examples.into_iter().enumerate() {
                    details open[index == 0] {
                        summary { (meaning) }
                        div class="context-reply leading-relaxed" {
                            p class="text-sm text-muted" { "Pronunciation: " span lang="ko-Latn" { (reading) } }
                            p class="mt-2 font-semibold" { (example) }
                            p class="mt-2" { (tone) }
                            div class="context-links" {
                                a href=(format!("/en/search?q={}", crate::routes::public::js::encode_uri_component(term))) { "Look up “" (meaning) "” →" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn weekly_section((issue, items): &Weekly) -> Markup {
    html! {
        section aria-labelledby="home-weekly" class="home-block" {
            div class="home-heading" {
                h2 id="home-weekly" { (kit::lead(Icon::Newspaper, "이번 주 밈")) }
                span class="home-issue" { "제" (issue.number) "호" }
                time datetime=(issue.published.to_string()) { (weekly::korean_day(issue.published)) }
                a class="home-more" href=(issue.path()) aria-label="이번 호 전체 읽기" { "전체 읽기" (kit::icon(Icon::ChevronRight, "size-4")) }
            }
            ol class="home-picks" data-count=(items.len()) {
                @for (index, (_, meme)) in items.iter().enumerate() {
                    li {
                        span aria-hidden="true" class="home-index" { (format!("{:02}", index + 1)) }
                        (meme_card::issue_card(meme, &format!("{}#item-{}", issue.path(), index + 1)))
                    }
                }
            }
            details class="home-note" {
                summary { (kit::icon(Icon::PenLine, "size-4")) "편집자의 말" (kit::icon(Icon::ChevronRight, "size-4")) }
                p { (issue.intro) }
            }
        }
    }
}

fn recent_section(code: &str, copy: &Copy, cards: &[Markup]) -> Markup {
    let f = &copy.front;
    let all = if code == "ko" {
        "/explore?sort=recent".to_owned()
    } else {
        localized(code, "/explore")
    };
    html! {
        section aria-labelledby="home-recent" class="home-block" {
            div class="home-heading" {
                h2 id="home-recent" { (kit::lead(Icon::Clock, &f.recent)) }
                @if cards.len() > 1 { (kit::deck_button(code)) }
                a href=(all) class="home-more" { (f.recent_all) (kit::icon(Icon::ChevronRight, "size-4")) }
            }
            ul class="home-recent" {
                @for card in cards { li { (card) } }
            }
        }
    }
}

/// The category hubs, and the works hub when T3's works data has one
/// (`works_href`: `None` draws no chip).
fn entry(code: &str, copy: &Copy, works_href: Option<&str>) -> Markup {
    let f = &copy.front;
    html! {
        section aria-labelledby="home-entry" class="home-block home-categories" {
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

/// Real links complement the language preference control and remain
/// usable before its script loads. Keep them out of the TV category dial.
fn editions() -> Markup {
    html! {
        nav aria-labelledby="home-editions" class="mt-5 flex flex-wrap items-center gap-x-5 text-sm" {
            h3 id="home-editions" class="font-bold text-muted" { "다른 언어" }
            div class="context-links" {
                @for code in super::edition::EDITIONS {
                    @let info = Locale::get(code).expect("known edition").info();
                    a href=(localized(code, "/")) lang=(info.lang) hreflang=(info.lang) {
                        (info.name)
                    }
                }
            }
        }
    }
}

fn how(code: &str, copy: &Copy) -> Markup {
    let f = &copy.front;
    let marks = [Icon::Film, Icon::Link, Icon::Scale, Icon::History];
    let steps: Vec<(Icon, &str)> = marks
        .into_iter()
        .zip(f.steps.iter().map(String::as_str))
        .collect();
    let (editorial_href, editor_href) = if code == "en" {
        ("/en/editorial", "/en/about#editor")
    } else {
        ("/editorial", editor::URL)
    };
    html! {
        section aria-labelledby="home-how" class="home-method" {
            h2 id="home-how" class="text-xl font-bold" { (kit::lead(Icon::ShieldCheck, &f.how)) }
            div class="home-steps" { (kit::steps(&f.steps_label, &steps)) }
            div class="mt-5 flex flex-wrap gap-2" {
                (kit::chip_link(Icon::BookCheck, editorial_href, &f.editorial))
                (kit::chip_link(Icon::PenLine, editor_href, &f.editor))
            }
        }
    }
}

/// Lead with the reviewed stories, then the existing usage picker.
pub fn view(
    code: &str,
    copy: &Copy,
    weekly: Option<&Weekly>,
    recent: &[Markup],
    essays: Markup,
    replies: Markup,
    works_href: Option<&str>,
) -> Markup {
    let weekly = weekly.filter(|(_, items)| !items.is_empty());
    let recent = (!recent.is_empty()).then_some(recent);
    html! {
        (hero(code, copy, weekly, !replies.0.is_empty(), !essays.0.is_empty()))
        (essays)
        @if code == "en" {
            (guide_hub_section())
            (starter())
            div class="context-links mt-3" {
                a href=(crate::pages::documents::en_guides::TEXTING_PATH) { "How to read laughter in Korean texts →" }
            }
        }
        (replies)
        @if let Some(weekly) = weekly { (weekly_section(weekly)) }
        @if let Some(cards) = recent { (recent_section(code, copy, cards)) }
        (entry(code, copy, works_href))
        @if code == "ko" {
            // A guide is not a TV category. Keep this ordinary link outside
            // home-entry, whose anchors are the dial's channel inventory.
            nav aria-label="밈 가이드" class="mt-4 flex flex-wrap gap-2" {
                (kit::chip_link(Icon::BookCheck, "/guides", "밈 뜻·사용 가이드"))
            }
            (editions())
        }
        (how(code, copy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_english_starters_keep_their_exact_lookup_keys_without_hangul_copy() {
        let markup = starter().into_string();
        for (term, reading, meaning) in [
            ("오히려 좋아", "ohiryeo joa", "Even better!"),
            ("드루와", "deuruwa", "Bring it on!"),
            ("떡지순례", "tteok-jisullye", "Rice cake pilgrimage"),
        ] {
            let key = crate::routes::public::js::encode_uri_component(term);
            assert!(markup.contains(&format!("href=\"/en/search?q={key}\"")));
            assert!(markup.contains(&format!("<summary>{meaning}</summary>")));
            assert!(markup.contains(&format!("Look up “{meaning}”")));
            assert!(markup.contains(&format!("<span lang=\"ko-Latn\">{reading}</span>")));
        }
        assert_eq!(markup.matches("Pronunciation:").count(), 3);
        assert_eq!(markup.matches("<details").count(), 3);
        assert!(!markup.contains("lang=\"ko\""));
        assert!(
            !markup
                .chars()
                .any(|c| ('\u{1100}'..='\u{11ff}').contains(&c)
                    || ('\u{3130}'..='\u{318f}').contains(&c)
                    || ('\u{ac00}'..='\u{d7af}').contains(&c))
        );
    }

    #[test]
    fn the_receiver_has_a_real_link_and_search_in_every_home_edition() {
        for code in ["ko", "en", "ja", "zh", "zh-tw"] {
            let copy = super::super::copy::copy(code);
            let page = view(code, copy, None, &[], html! {}, html! {}, None).into_string();
            let dest = localized(code, "/explore");
            let search = localized(code, "/search");
            assert!(page.contains(&format!(r#"href="{dest}" data-tv-link"#)));
            assert!(page.contains(&format!(r#"action="{search}" method="get""#)));
            assert!(page.contains(r#"src="/brand/archive-tv.webp?v=lol""#));
            assert_eq!(page.matches("data-tv-step").count(), 2);
            assert!(!page.contains("<canvas"));
            assert!(!page.contains("data-deck-open"));
            if code != "ko" {
                assert_eq!(page.matches(copy.front.browse.as_str()).count(), 1);
            }
        }
    }

    #[test]
    fn home_exposes_descriptive_guide_links_independent_of_catalog_data() {
        let korean = view(
            "ko",
            super::super::copy::copy("ko"),
            None,
            &[],
            html! { p { "검토된 글" } },
            html! {},
            None,
        )
        .into_string();
        assert!(korean.contains(r#"href="/guides""#));
        assert!(korean.contains("밈 뜻·사용 가이드"));
        assert!(korean.contains(r#"<nav aria-label="밈 가이드""#));
        let categories = entry("ko", super::super::copy::copy("ko"), None).into_string();
        assert!(!categories.contains(r#"href="/guides""#));
        let english = view(
            "en",
            super::super::copy::copy("en"),
            None,
            &[],
            html! {},
            html! {},
            None,
        )
        .into_string();
        assert!(english.contains(r#"href="/en/guides""#));
        assert!(english.contains("Korean meme &amp; slang guides"));
        assert!(english.contains("All Korean meme &amp; slang guides"));
        for code in ["ja", "zh", "zh-tw"] {
            let page = view(
                code,
                super::super::copy::copy(code),
                None,
                &[],
                html! {},
                html! {},
                None,
            )
            .into_string();
            assert!(!page.contains(r#"href="/guides""#));
            assert!(!page.contains(r#"href="/en/guides""#));
        }
    }

    #[test]
    fn each_language_home_is_one_link_away_without_javascript() {
        let korean = view(
            "ko",
            super::super::copy::copy("ko"),
            None,
            &[],
            html! {},
            html! {},
            None,
        )
        .into_string();
        for code in super::super::edition::EDITIONS {
            let info = Locale::get(code).unwrap().info();
            let lang = &info.lang;
            assert!(korean.contains(&format!(
                r#"<a href="{}" lang="{lang}" hreflang="{lang}">{}<"#,
                localized(code, "/"),
                info.name
            )));
        }
    }

    #[test]
    fn only_the_korean_title_turns_its_marked_word() {
        let korean = title("ko", &super::super::copy::copy("ko").front.title).into_string();
        assert!(
            korean.contains(
                r#"<em data-word-roll="무슨 뜻일까|언제 쓸까|왜 유행할까">왜 웃길까</em>?"#
            )
        );
        let english = title("en", &super::super::copy::copy("en").front.title).into_string();
        assert!(english.contains("<em>explained</em>"));
    }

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
        let html = view("ko", copy, None, &[], html! {}, html! {}, None).into_string();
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
