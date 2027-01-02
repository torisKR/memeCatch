//! `components/global-header.tsx` with the language selector, the desktop
//! discovery links, the account control and the header menu.

mod entry_switch;

use maud::{Markup, PreEscaped, html};

use super::{Frame, brand_tile, current, lucide};
use crate::pages::i18n::Locale;
use crate::pages::i18n::routing::{
    SEO_CONTENT_LOCALES, is_home_path, locale_destination, localized_static_path, parse_locale_path,
};
use crate::pages::kit::{self, Icon};
use crate::routes::public::js;

pub(super) const SEARCH_ICON: &str =
    r#"<circle cx="11" cy="11" r="7"></circle><path d="m20 20-3.5-3.5"></path>"#;
const CHEVRON_DOWN: &str = r#"<path d="m6 9 6 6 6-6"></path>"#;
const GRID: &str = r#"<path d="M12 3v18"></path><path d="M3 12h18"></path><rect x="3" y="3" width="18" height="18" rx="2"></rect>"#;
const DICES: &str = r#"<rect width="12" height="12" x="2" y="10" rx="2" ry="2"></rect><path d="m17.92 14 3.5-3.5a2.24 2.24 0 0 0 0-3l-5-4.92a2.24 2.24 0 0 0-3 0L10 6"></path><path d="M6 18h.01"></path><path d="M10 14h.01"></path><path d="M15 6h.01"></path><path d="M18 9h.01"></path>"#;

const MENU_ITEM: &str = "hover-glow-flame flex min-h-11 items-center gap-2.5 rounded-xl px-3 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent";
const ACCOUNT_ITEM: &str = "flex h-11 items-center rounded-lg px-3 text-sm text-foreground transition-colors hover:bg-surface-2 focus-visible:bg-surface-2 focus-visible:outline-none";

fn search_icon(class: &str) -> Markup {
    html! {
        svg class=(class) viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" {
            (PreEscaped(SEARCH_ICON))
        }
    }
}

/// `works`: a work hub is public, so the category menu links `/works`.
pub fn header(frame: &Frame, works: bool) -> Markup {
    header_with_entry_languages(frame, works, &[])
}

/// A full detail document knows its navigable alternatives, independently
/// of search-index eligibility. A frame fragment has no catalogue evidence.
pub fn header_with_entry_languages(
    frame: &Frame,
    works: bool,
    languages: &[(String, String)],
) -> Markup {
    let locale = frame.locale;
    let messages = locale.messages();
    let search_href = localized_static_path("/search", locale.code());
    html! {
        header data-site-header data-frame="header" class="sticky top-0 z-10 border-b border-border bg-surface/80 backdrop-blur supports-[backdrop-filter]:bg-surface/70" {
            div class="mx-auto flex min-h-16 max-w-site flex-wrap items-center gap-x-2 gap-y-1 px-4 py-2 sm:flex-nowrap sm:px-6 sm:py-0 lg:gap-x-3" {
                div class="flex w-full shrink-0 items-center justify-between gap-3 sm:w-auto" {
                    a data-brand aria-label=(messages.home) class="group flex min-h-11 min-w-11 shrink-0 items-center gap-2 rounded-xl py-1 pr-1 transition-transform active:scale-[0.97]" href=(localized_static_path("/", locale.code())) {
                        (brand_tile("size-8"))
                        span class="shrink-0 whitespace-nowrap text-lg font-extrabold leading-none tracking-[-0.045em]" { (messages.brand) }
                    }
                }
                (discovery_links(frame, works))
                div class="flex w-full flex-wrap items-center justify-between gap-2 sm:ml-auto sm:w-auto sm:shrink-0 sm:flex-nowrap sm:justify-start *:shrink-0" {
                    form role="search" class="hidden lg:block" action=(search_href) {
                        label for="header-search" class="sr-only" { (messages.search) }
                        div class="relative" {
                            (search_icon("pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted"))
                            input id="header-search" type="search" placeholder=(messages.search_placeholder) autocomplete="off" enterkeyhint="search" class="peer h-11 w-48 rounded-xl border border-border bg-surface-2 pl-9 pr-9 text-sm outline-none transition-[border-color,box-shadow] duration-200 focus:border-accent focus:ring-4 focus:ring-accent/20 xl:w-60" name="q";
                            kbd aria-hidden="true" class="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 rounded-md border border-border bg-surface px-1.5 font-sans text-xs font-semibold leading-5 text-muted peer-focus:hidden" { "/" }
                        }
                    }
                    a aria-label=(messages.search) class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border border-transparent text-foreground transition-colors hover:border-border hover:bg-surface-2 lg:hidden" href=(search_href) {
                        (search_icon("h-5 w-5"))
                    }
                    (language_selector(frame, languages))
                    (account(frame))
                    (menu(frame, works))
                }
            }
        }
    }
}

/// `components/language-selector.tsx`. An option whose choice navigates
/// carries the destination; the others change the frame in place.
fn language_selector(frame: &Frame, languages: &[(String, String)]) -> Markup {
    let locale = frame.locale;
    let home = is_home_path(frame.pathname());
    let options = Locale::all().filter(|option| {
        !home || option.is_korean() || SEO_CONTENT_LOCALES.contains(&option.code())
    });
    let presentation = |option: Locale| {
        let code = option.code();
        let name = option_name(locale, option);
        match entry_switch::choice(locale.code(), code, frame.pathname(), languages) {
            Some(entry_switch::Choice::Entry(path)) => (Some(path.to_owned()), name),
            Some(entry_switch::Choice::Guide) if code == "en" => (
                Some(crate::pages::documents::en_guides::INDEX_PATH.to_owned()),
                "영어 가이드 (이 글의 번역이 아닙니다)",
            ),
            Some(entry_switch::Choice::Guide) => {
                (Some("/guides".to_owned()), "Korean guides (not this entry)")
            }
            None => (locale_destination(frame.path_and_query, code), name),
        }
    };
    html! {
        label class="archive-language relative grid h-11 shrink-0 cursor-pointer items-center text-sm font-bold" {
            span class="sr-only" { (locale.messages().language) }
            svg viewBox="0 0 24 24" aria-hidden="true" class="size-[18px]" fill="none" stroke="currentColor" stroke-width="1.8" {
                circle cx="12" cy="12" r="9.25" {}
                path d="M3 12h18m-9-9c5.2 5.1 5.2 12.9 0 18-5.2-5.1-5.2-12.9 0-18Z" {}
            }
            span aria-hidden="true" { (locale.info().short) }
            (lucide("chevron-down", "h-3.5 w-3.5 text-muted", "2", CHEVRON_DOWN))
            select data-locale-select aria-label=(locale.messages().language_menu) class="absolute inset-0 h-full w-full cursor-pointer appearance-none text-base opacity-0" {
                @for option in options {
                    @let (dest, name) = presentation(option);
                    option value=(option.code()) selected[option.code() == locale.code()] data-dest=[dest] {
                        (option.info().flag) " " (name)
                    }
                }
            }
        }
    }
}

/// These two editions use the reader's language for the menu itself.
/// Other frames keep the familiar native-language options.
fn option_name(frame: Locale, option: Locale) -> &'static str {
    if !matches!(frame.code(), "ko" | "en") {
        return option.info().name.as_str();
    }
    let (en, ko) = match option.code() {
        "ko" => ("Korean", "한국어"),
        "en" => ("English", "영어"),
        "ja" => ("Japanese", "일본어"),
        "zh" => ("Chinese (Simplified)", "중국어(간체)"),
        "zh-tw" => ("Chinese (Traditional)", "중국어(번체)"),
        "th" => ("Thai", "태국어"),
        "vi" => ("Vietnamese", "베트남어"),
        "mn" => ("Mongolian", "몽골어"),
        "id" => ("Indonesian", "인도네시아어"),
        "ar" => ("Arabic", "아랍어"),
        "ru" => ("Russian", "러시아어"),
        "es" => ("Spanish", "스페인어"),
        "de" => ("German", "독일어"),
        "fr" => ("French", "프랑스어"),
        "it" => ("Italian", "이탈리아어"),
        "pt" => ("Portuguese", "포르투갈어"),
        "tr" => ("Turkish", "튀르키예어"),
        "ms" => ("Malay", "말레이어"),
        "hi" => ("Hindi", "힌디어"),
        _ => return option.code(),
    };
    if frame.is_korean() { ko } else { en }
}

/// The category hubs and the timeline (02-plan §5.1): the 분류 dropdown and
/// the menu. Korean pages, so the Korean frame alone lists them.
const HUBS: [(&str, &str, Icon); 5] = [
    ("/slang", "유행어·줄임말", Icon::Quote),
    ("/collections/challenge", "챌린지", Icon::Activity),
    ("/collections/song", "밈송", Icon::Play),
    ("/collections/image", "짤·장면", Icon::Film),
    ("/timeline", "연표", Icon::History),
];
const WORKS: (&str, &str, Icon) = ("/works", "작품", Icon::Film);
const NAV_LINK: &str = "inline-flex min-h-11 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full px-2 lg:px-3 text-sm transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent ";
const NAV_ON: &str = "bg-surface-2 font-semibold text-foreground";
const NAV_OFF: &str = "font-medium text-muted hover:bg-surface-2 hover:text-foreground";

fn is_under(pathname: &str, path: &str) -> bool {
    pathname == path || pathname.starts_with(&format!("{path}/"))
}

// English discovery links have their own canonical URLs. Compare those to
// the actual request path, not the locale-stripped path used by legacy menus.
fn discovery_is_current(frame: &Frame, stripped: &str, href: &str, legacy_path: &str) -> bool {
    if frame.locale.code() == "en" {
        is_under(frame.pathname(), href)
    } else {
        is_under(stripped, legacy_path)
    }
}

/// The desktop links (02-plan §5.1): 이번 주 밈 · 밈 찾기 · 분류▾ in Korean,
/// the edition's explore elsewhere.
/// The category hubs, with the works list when a work hub is public.
fn hubs(works: bool) -> impl Iterator<Item = (&'static str, &'static str, Icon)> {
    HUBS.into_iter().chain(works.then_some(WORKS))
}

fn discovery_links(frame: &Frame, works: bool) -> Markup {
    let locale = frame.locale;
    let messages = locale.messages();
    let pathname = parse_locale_path(frame.pathname()).1;
    let pathname = pathname.as_str();
    let mut links = vec![(
        localized_static_path("/explore", locale.code()),
        "/explore",
        if locale.is_korean() {
            "밈 찾기"
        } else {
            messages.explore.as_str()
        },
        Icon::Compass,
    )];
    if locale.is_korean() {
        links.insert(
            0,
            (
                "/weekly".to_owned(),
                "/weekly",
                "이번 주 밈",
                Icon::Newspaper,
            ),
        );
    } else if locale.code() == "en" {
        links.push((
            "/en/guides".to_owned(),
            "/en/guides",
            "Guides",
            Icon::BookCheck,
        ));
    }
    let in_hub = hubs(works).any(|(path, _, _)| is_under(pathname, path))
        || is_under(pathname, "/collections");
    html! {
        nav aria-label=(messages.discovery_nav) class="hidden shrink-0 items-center gap-0.5 md:flex lg:gap-1" {
            @for (href, path, label, mark) in links {
                @let active = discovery_is_current(frame, pathname, &href, path);
                a aria-current=[current(active)] class={(NAV_LINK) (if active { NAV_ON } else { NAV_OFF })} href=(href) { (kit::icon(mark, "size-4")) (label) }
            }
            @if locale.is_korean() {
                div data-menu class="relative" {
                    button type="button" aria-expanded="false" aria-controls="header-hubs-panel" class={(NAV_LINK) (if in_hub { NAV_ON } else { NAV_OFF })} {
                        (kit::icon(Icon::Layers, "size-4")) "분류"
                        (lucide("chevron-down", "h-3.5 w-3.5", "2", CHEVRON_DOWN))
                    }
                    template data-panel {
                        ul id="header-hubs-panel" class="menu-pop absolute start-0 top-[calc(100%+8px)] z-50 w-52 rounded-2xl border border-border bg-surface p-2 shadow-lg" {
                            @for (href, label, mark) in hubs(works) {
                                @let active = is_under(pathname, href);
                                li {
                                    a aria-current=[current(active)] class={(MENU_ITEM) " " (if active { NAV_ON } else { "font-medium text-foreground/85 hover:bg-surface-2" })} href=(href) {
                                        (kit::icon(mark, "size-[18px] text-muted")) (label)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// `components/auth-menu.tsx`. The sign-in link until `ui/account.js` knows
/// who is signed in; then the avatar from the template, whose menu is a
/// template again: like the header menu, it exists only while open.
fn account(frame: &Frame) -> Markup {
    let messages = frame.locale.messages();
    let pathname = match frame.pathname() {
        "" | "/index" => "/",
        path => path,
    };
    html! {
        div data-account class="contents" {
            a data-account-login class="inline-flex h-10 shrink-0 items-center whitespace-nowrap rounded-xl border border-border bg-transparent px-3 text-sm font-semibold text-foreground transition-transform active:scale-[0.97] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent md:h-11 md:px-4" href=(format!("/login?next={}", js::encode_uri_component(pathname))) { (messages.login) }
            template data-account-menu data-label=(messages.account_menu) {
                // The nickname: not PostHog's to record.
                div class="ph-no-capture relative flex items-center gap-1.5" {
                    button type="button" aria-haspopup="menu" aria-expanded="false" class="hover-glow-flame flex h-11 w-11 items-center justify-center rounded-full bg-accent-strong text-sm font-bold text-white shadow-sm transition-transform active:scale-[0.95] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                        span aria-hidden="true" data-initial {}
                        span aria-hidden="true" data-plus-badge class="absolute -bottom-1 rounded-full border-2 border-surface bg-foreground px-1.5 text-[10px] font-bold leading-4 text-surface" { "Plus" }
                    }
                    template data-panel {
                    div role="menu" aria-label=(messages.account_menu) class="menu-pop instrument-grid absolute right-0 top-[calc(100%+8px)] z-[100] w-64 rounded-2xl border border-border bg-surface p-2.5 shadow-lg" style="transform-origin:top right" {
                        div class="px-3 pb-2 pt-1" {
                            p class="truncate text-sm font-semibold text-foreground" data-nickname {}
                            p class="text-xs text-muted" data-greeting { (messages.greeting) }
                        }
                        div class="my-1 h-px bg-border" {}
                        a href="/my" role="menuitem" class=(ACCOUNT_ITEM) { (messages.my) }
                        a href="/my#saved" role="menuitem" class=(ACCOUNT_ITEM) { (messages.saved_memes) }
                        // `/plus` is written in Korean only.
                        @if frame.locale.is_korean() {
                            a href="/plus" role="menuitem" class=(ACCOUNT_ITEM) { "MemeCatch Plus" }
                        }
                        div class="my-1 h-px bg-border" {}
                        button type="button" role="menuitem" data-sign-out class="flex h-11 w-full items-center rounded-lg px-3 text-left text-sm text-muted transition-colors hover:bg-surface-2 hover:text-foreground focus-visible:bg-surface-2 focus-visible:text-foreground focus-visible:outline-none" { (messages.logout) }
                    }
                    }
                }
            }
        }
    }
}

/// `components/header-menu.tsx`: a disclosure, not a modal.
fn menu(frame: &Frame, works: bool) -> Markup {
    let locale = frame.locale;
    let messages = locale.messages();
    let mut items: Vec<(String, &str, Icon)> = vec![(
        localized_static_path("/explore", locale.code()),
        if locale.is_korean() {
            "밈 찾기"
        } else {
            messages.explore.as_str()
        },
        Icon::Compass,
    )];
    if locale.is_korean() {
        items.insert(0, ("/weekly".to_owned(), "이번 주 밈", Icon::Newspaper));
        items.extend(hubs(works).map(|(href, label, mark)| (href.to_owned(), label, mark)));
    } else if locale.code() == "en" {
        items.push(("/en/guides".to_owned(), "Guides", Icon::BookCheck));
        items.push((
            "/#starter".to_owned(),
            "Try three phrases",
            Icon::MessagesSquare,
        ));
    } else {
        items.push((
            "/timeline".to_owned(),
            messages.timeline.as_str(),
            Icon::History,
        ));
    }
    let pathname = parse_locale_path(frame.pathname()).1;
    let pathname = pathname.as_str();
    html! {
        div data-menu class="relative" {
            button type="button" aria-expanded="false" aria-controls="header-menu-panel" aria-label=(messages.menu) class="flex h-11 w-11 items-center justify-center rounded-full border border-transparent transition-colors hover:border-(--signal-cyan) active:scale-[0.95] motion-reduce:active:scale-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent text-foreground hover:bg-surface-2" {
                (lucide("grid2x2 lucide-grid-2x2", "size-5", "1.8", GRID))
            }
            template data-panel {
            nav id="header-menu-panel" aria-label=(messages.menu) class="menu-pop instrument-grid absolute end-0 top-[calc(100%+10px)] z-50 w-60 rounded-2xl border border-border bg-surface/95 p-2 shadow-[0_16px_48px_-12px_rgba(0,0,0,0.6)] backdrop-blur-md" {
                ul {
                    @for (href, label, mark) in &items {
                        @let path = href.split('?').next().unwrap_or_default();
                        @let active = discovery_is_current(frame, pathname, path, path);
                        li {
                            a aria-current=[current(active)] class={(MENU_ITEM) " " (if active { "bg-surface-2 font-semibold text-foreground" } else { "font-medium text-foreground/85 hover:bg-surface-2 hover:text-foreground" })} href=(href) {
                                (kit::icon(*mark, if active { "size-[18px] text-accent" } else { "size-[18px] text-muted" }))
                                (label)
                            }
                        }
                    }
                }
                div aria-hidden="true" class="mx-3 my-1.5 h-px bg-border" {}
                a data-random-meme class="hover-glow-flame flex min-h-11 items-center gap-2.5 rounded-xl px-3 text-sm font-medium text-foreground/85 transition-colors hover:bg-surface-2 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent" href="/memes/random" {
                    (lucide("dices", "size-[18px] text-muted", "1.8", DICES))
                    (messages.random)
                    @if locale.code() == "en" { " (in Korean)" }
                }
                @if locale.is_korean() {
                    a class="flex min-h-11 items-center gap-2.5 rounded-xl px-3 text-sm font-medium text-foreground/85 transition-colors hover:bg-surface-2 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent" href="/plus" {
                        (kit::icon(Icon::ShieldCheck, "size-[18px] text-muted"))
                        "MemeCatch Plus"
                    }
                }
            }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(code: &str, path: &str) -> String {
        let frame = Frame {
            locale: Locale::get(code).expect("locale"),
            path_and_query: path,
        };
        header(&frame, false).into_string()
    }

    #[test]
    fn the_language_options_say_which_choices_navigate() {
        let html = render("ko", "/about");
        assert!(html.contains(r#"<option value="ko" selected data-dest="/about">"#));
        assert!(html.contains(r#"<option value="ja" data-dest="/ja">"#));
        assert!(html.contains(r#"<option value="ar">"#));
        assert_eq!(html.matches("<option ").count(), 19);
        // The home offers only the languages with a home page.
        assert_eq!(render("ko", "/").matches("<option ").count(), 5);
    }

    #[test]
    fn the_english_and_korean_picker_names_are_complete() {
        let en = Locale::get("en").unwrap();
        let ko = Locale::korean();
        for option in Locale::all() {
            let english = option_name(en, option);
            let korean = option_name(ko, option);
            assert!(english.is_ascii() && english != option.code());
            assert!(korean.chars().any(|c| ('가'..='힣').contains(&c)));
        }
        let ja = Locale::get("ja").unwrap();
        assert_eq!(option_name(ja, ko), "한국어");
    }

    #[test]
    fn the_header_speaks_the_frame_language() {
        let html = render("ja", "/ja/rankings");
        assert!(html.contains("ログイン"));
        assert!(html.contains(r#"action="/ja/search""#));
        assert!(html.contains(r#"href="/login?next=%2Fja%2Frankings""#));
        let korean = render("ko", "/slang");
        assert!(korean.contains(r#"aria-current="page" class="hover-glow-flame"#));
    }

    #[test]
    fn the_header_links_no_closed_page_and_has_the_category_menu() {
        let korean = render("ko", "/");
        for closed in [
            "/community",
            "/rankings",
            "/news",
            "/quiz",
            "/studio",
            "/meme-cards",
            "/global",
            "/submit",
        ] {
            assert!(!korean.contains(&format!(r#"href="{closed}""#)), "{closed}");
        }
        assert!(korean.contains(r#"href="/weekly""#));
        assert!(korean.contains(r#"aria-controls="header-hubs-panel""#));
        for hub in [
            "/slang",
            "/collections/challenge",
            "/collections/song",
            "/collections/image",
            "/timeline",
        ] {
            assert!(korean.contains(&format!(r#"href="{hub}""#)), "{hub}");
        }
        let english = render("en", "/");
        assert!(!english.contains(r#"href="/community""#));
        assert!(english.contains(r#"href="/en/explore""#));
    }

    fn current_links(html: &str, href: &str) -> usize {
        let target = format!(r#"href="{href}""#);
        html.split("<a ")
            .skip(1)
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .filter(|tag| tag.contains(&target) && tag.contains(r#"aria-current="page""#))
            .count()
    }

    #[test]
    fn english_discovery_marks_the_actual_edition_in_desktop_and_menu() {
        for (path, guides, explore) in [
            ("/en/guides", 2, 0),
            ("/en/guides/korean-texting?from=home", 2, 0),
            ("/en/explore?sort=recent", 0, 2),
            ("/", 0, 0),
            ("/guides", 0, 0),
            ("/explore", 0, 0),
            ("/en/guides-extra", 0, 0),
        ] {
            let html = render("en", path);
            assert_eq!(current_links(&html, "/en/guides"), guides, "{path}");
            assert_eq!(current_links(&html, "/en/explore"), explore, "{path}");
            assert_eq!(current_links(&html, "/#starter"), 0, "{path}");
        }
        // Non-English frames keep their existing discovery matching.
        assert_eq!(current_links(&render("ko", "/weekly"), "/weekly"), 2);
        assert_eq!(current_links(&render("ko", "/explore"), "/explore"), 2);
        assert_eq!(
            current_links(&render("ja", "/ja/explore"), "/ja/explore"),
            1
        );
    }

    #[test]
    fn the_works_list_is_linked_only_when_a_work_hub_is_public() {
        let frame = Frame {
            locale: Locale::get("ko").expect("locale"),
            path_and_query: "/",
        };
        assert!(
            !header(&frame, false)
                .into_string()
                .contains(r#"href="/works""#)
        );
        // The category menu and the mobile menu.
        assert_eq!(
            header(&frame, true)
                .into_string()
                .matches(r#"href="/works""#)
                .count(),
            2
        );
    }
}
