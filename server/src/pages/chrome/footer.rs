//! `components/site-footer.tsx` and `components/bottom-nav.tsx`.

use maud::{Markup, PreEscaped, html};
use time::OffsetDateTime;

use super::{Frame, current};
use crate::pages::i18n::routing::{localized_static_path, parse_locale_path};

/// `CONTACT_EMAIL` in lib/site.ts.
const CONTACT_EMAIL: &str = "toris@toris.kr";
const FOOTER_LINK: &str = "-mx-1 inline-flex min-h-11 min-w-11 items-center px-1 font-medium text-muted underline decoration-transparent decoration-2 underline-offset-4 transition-[color,text-decoration-color] hover:text-foreground hover:decoration-flame-500 focus-visible:decoration-flame-500";

pub fn footer(frame: &Frame) -> Markup {
    let locale = frame.locale;
    let m = locale.messages();
    // 02-plan §5.1, with the index of every meme first. Contact and the
    // corrections log are Korean pages with Korean labels only.
    let links = if locale.code() == "en" {
        [
            ("/en/about", m.about.as_str()),
            ("/en/editorial", m.editorial.as_str()),
            ("/en/guides", m.guides.as_str()),
            ("/en/privacy", m.privacy.as_str()),
            ("/en/terms", m.terms.as_str()),
            ("/en/contact", "Contact"),
            ("/feed.xml", "RSS"),
        ]
    } else {
        [
            ("/about", m.about.as_str()),
            ("/editorial", m.editorial.as_str()),
            ("/guides", m.guides.as_str()),
            ("/privacy", m.privacy.as_str()),
            ("/terms", m.terms.as_str()),
            ("/feed.xml", "RSS"),
            ("", ""),
        ]
    };
    html! {
        footer data-frame="footer" class="mt-16 border-t border-border bg-surface-2" {
            div class="mx-auto max-w-site px-4 py-8" {
                div class="archive-signature" {
                    (super::brand_tile("size-7"))
                    span { (m.brand) }
                }
                nav aria-label=(m.footer_nav) {
                    ul class="flex flex-wrap gap-x-5 gap-y-2 text-sm" {
                        @if locale.is_korean() {
                            li { a class=(FOOTER_LINK) href="/memes" { "밈 전체 목록" } }
                        }
                        @for (href, label) in links {
                            @if !href.is_empty() {
                                li { a class=(FOOTER_LINK) href=(href) { (label) } }
                            }
                            @if locale.is_korean() && href == "/editorial" {
                                li { a class=(FOOTER_LINK) href="/editorial#corrections" { "정정 기록" } }
                            }
                            @if locale.is_korean() && href == "/guides" {
                                li { a class=(FOOTER_LINK) href="/contact" { "문의" } }
                            }
                            @if locale.is_korean() && href == "/privacy" {
                                li hidden data-consent-link {
                                    button type="button" class=(FOOTER_LINK) { "광고·쿠키 설정" }
                                }
                            }
                            @if locale.is_korean() && href == "/terms" {
                                li { a class=(FOOTER_LINK) href="/plus" { "MemeCatch Plus" } }
                                li { a class=(FOOTER_LINK) href="/goods" { "밈 상품" } }
                            }
                        }
                    }
                }
                div class="mt-3 text-[13px] leading-relaxed text-muted" {
                    details class="group" open {
                        summary class="flex min-h-11 cursor-pointer list-none items-center justify-between gap-3 font-medium text-foreground sm:hidden [&::-webkit-details-marker]:hidden" {
                            (m.legal_summary)
                            svg viewBox="0 0 24 24" class="h-4 w-4 shrink-0 text-muted transition-transform duration-200 group-open:rotate-180" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                                path d="m7 10 5 5 5-5" {}
                            }
                        }
                        div class="space-y-1.5 pb-2 leading-normal sm:pb-0" {
                            p class="break-keep leading-normal" {
                                (m.legal2) " "
                                a href=(format!("mailto:{CONTACT_EMAIL}")) class="underline underline-offset-2 hover:text-foreground" { (CONTACT_EMAIL) }
                            }
                        }
                    }
                    p class="stat-mono mt-2" { "© " (OffsetDateTime::now_utc().year()) " " (m.brand) }
                }
            }
        }
    }
}

struct Tab {
    href: String,
    label: String,
    icon: &'static str,
    nofollow: bool,
    active: bool,
}

const HOME_ICON: &str = r#"<path d="M3 10.5 12 3l9 7.5V21H3z" stroke-linejoin="round"></path>"#;
const NEWSPAPER_ICON: &str = r#"<path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 1 1-4 0V9h4" stroke-linejoin="round"></path><path d="M10 6h8m-8 4h8m-8 4h8" stroke-linecap="round"></path>"#;
const COMPASS_ICON: &str = r#"<circle cx="12" cy="12" r="9"></circle><path d="m15.5 8.5-2 5-5 2 2-5z" stroke-linejoin="round"></path>"#;
const USER_ICON: &str = r#"<circle cx="12" cy="8" r="4"></circle><path d="M4 21c1.5-4 5-5.5 8-5.5s6.5 1.5 8 5.5" stroke-linecap="round"></path>"#;

/// The four tabs of 02-plan §5.1: 홈 · 이번 주 · 찾기 · MY. Submitting a meme
/// is reached from MY and from a meme page.
fn tabs(frame: &Frame) -> [Tab; 4] {
    let locale = frame.locale;
    let m = locale.messages();
    let code = locale.code();
    let current_path = parse_locale_path(frame.pathname()).1;
    let target_active = |target: &str| {
        let target = parse_locale_path(target).1;
        let target = target.split('?').next().unwrap_or_default().to_owned();
        current_path == target || current_path.starts_with(&format!("{target}/"))
    };
    let home = match code {
        "ko" => "홈",
        "ja" => "ホーム",
        "zh" => "首页",
        "zh-tw" => "首頁",
        "ar" => "الرئيسية",
        _ => "Home",
    };
    let week = match code {
        "ko" => "이번 주",
        "ja" => "今週",
        "zh" => "本周",
        "zh-tw" => "本週",
        "ar" => "هذا الأسبوع",
        _ => "This week",
    };
    let find = match code {
        "ko" => "찾기",
        _ => m.explore.as_str(),
    };
    let explore = localized_static_path("/explore", code);
    let tab = |href: String, label: &str, icon, nofollow, active| Tab {
        href,
        label: label.to_owned(),
        icon,
        nofollow,
        active,
    };
    [
        tab(
            localized_static_path("/", code),
            home,
            HOME_ICON,
            false,
            current_path == "/" || current_path == "/index",
        ),
        if code == "en" {
            tab(
                "/en/search".to_owned(),
                "Search",
                super::header::SEARCH_ICON,
                false,
                target_active("/search"),
            )
        } else {
            tab(
                "/weekly".to_owned(),
                week,
                NEWSPAPER_ICON,
                false,
                target_active("/weekly"),
            )
        },
        tab(
            explore.clone(),
            find,
            COMPASS_ICON,
            false,
            target_active(&explore),
        ),
        tab(
            "/my".to_owned(),
            &m.my,
            USER_ICON,
            true,
            target_active("/my"),
        ),
    ]
}

pub fn bottom_nav(frame: &Frame) -> Markup {
    html! {
        nav aria-label=(frame.locale.messages().main_nav) data-site-bottom-nav data-frame="bottom-nav" class="fixed inset-x-0 bottom-0 z-40 border-t border-(--foreground)/10 bg-surface/95 backdrop-blur supports-[backdrop-filter]:bg-(--surface)/72 md:hidden" style="padding-bottom:env(safe-area-inset-bottom)" {
            ul class="mx-auto flex min-w-[19.25rem] max-w-2xl items-stretch justify-around" {
                @for tab in tabs(frame) {
                    li class="flex min-w-11 flex-1" {
                        a rel=[tab.nofollow.then_some("nofollow")] aria-current=[current(tab.active)] class={"no-press relative flex min-h-14 min-w-11 flex-1 flex-col items-center justify-center gap-0.5 text-xs " (if tab.active { "text-accent-text font-semibold" } else { "text-muted" })} href=(tab.href) {
                            @if tab.active {
                                // The current tab is marked by a bar as well as its colour.
                                span aria-hidden="true" data-tab-bar class="absolute inset-x-4 top-0 h-0.5 rounded-full bg-accent" {}
                            }
                            svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true" {
                                (PreEscaped(tab.icon))
                            }
                            span class="whitespace-nowrap text-xs leading-none" { (tab.label) }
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
    use crate::pages::i18n::Locale;

    fn frame(code: &str, path: &'static str) -> Frame<'static> {
        Frame {
            locale: Locale::get(code).expect("locale"),
            path_and_query: path,
        }
    }

    #[test]
    fn only_the_korean_footer_lists_every_meme_and_the_contact_page() {
        let korean = footer(&frame("ko", "/about")).into_string();
        assert!(korean.contains(r#"href="/memes""#) && korean.contains("운영·저작권 안내"));
        // Since the goods photos are kept, the notice says only videos are not.
        assert!(
            korean.contains("상품 사진은 표시용 축소본만 보관")
                && !korean.contains("영상·이미지는 저장하지")
        );
        let english = footer(&frame("en", "/about")).into_string();
        assert!(!english.contains(r#"href="/memes""#));
        assert!(english.contains("mailto:toris@toris.kr"));
        for closed in ["/community", "/rankings", "/news", "/quiz", "/studio"] {
            assert!(!korean.contains(&format!(r#"href="{closed}""#)), "{closed}");
        }
        assert!(
            korean.contains(r#"href="/editorial#corrections""#)
                && korean.contains(r#"href="/feed.xml""#)
        );
    }

    #[test]
    fn the_bottom_nav_marks_the_current_tab() {
        let home = bottom_nav(&frame("ko", "/")).into_string();
        assert_eq!(home.matches(r#"aria-current="page""#).count(), 1);
        assert_eq!(home.matches("data-tab-bar").count(), 1);
        assert_eq!(home.matches("<li").count(), 4);
        for closed in [
            "/community",
            "/rankings",
            "/news",
            "/quiz",
            "/studio",
            "/submit",
        ] {
            assert!(!home.contains(&format!(r#"href="{closed}""#)), "{closed}");
        }
        let about = bottom_nav(&frame("ko", "/about")).into_string();
        assert!(!about.contains("aria-current"));
        let arabic = bottom_nav(&frame("ar", "/about")).into_string();
        assert!(arabic.contains("الرئيسية") && arabic.contains("هذا الأسبوع"));
    }
}
