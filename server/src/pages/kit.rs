//! Page furniture shared by the public pages (DESIGN.md §19): line icons
//! and the small components built from them, so that a page shows a state,
//! a fact or an action as a picture with a short label instead of a
//! sentence.
//!
//! The icons are lucide's, drawn as the frame draws its own. An icon here
//! always stands beside a label (visible, or `sr-only`), so it is
//! `aria-hidden`: nothing is said by a picture alone.

use maud::{Markup, PreEscaped, html};

#[derive(Clone, Copy)]
pub enum Icon {
    Activity,
    BookCheck,
    BookOpen,
    Calendar,
    ChevronRight,
    Clock,
    Compass,
    Eye,
    Film,
    Flame,
    Heart,
    History,
    Info,
    Layers,
    Link,
    List,
    MessageCircle,
    MessagesSquare,
    Newspaper,
    PenLine,
    Play,
    Plus,
    Quote,
    RotateCcw,
    Scale,
    Search,
    ShieldCheck,
    ShoppingBag,
    Smile,
    Tag,
    TriangleAlert,
    Upload,
    Users,
}

impl Icon {
    /// The icon's paths: trusted markup, constants of this module.
    const fn paths(self) -> &'static str {
        match self {
            Self::Activity => {
                r#"<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"></path>"#
            }
            Self::BookCheck => {
                r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"></path><path d="m9 9.5 2 2 4-4"></path>"#
            }
            Self::BookOpen => {
                r#"<path d="M12 7v14"></path><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"></path>"#
            }
            Self::Calendar => {
                r#"<path d="M8 2v4"></path><path d="M16 2v4"></path><rect width="18" height="18" x="3" y="4" rx="2"></rect><path d="M3 10h18"></path>"#
            }
            Self::ChevronRight => r#"<path d="m9 18 6-6-6-6"></path>"#,
            Self::Clock => {
                r#"<circle cx="12" cy="12" r="10"></circle><path d="M12 6v6l4 2"></path>"#
            }
            Self::Compass => {
                r#"<circle cx="12" cy="12" r="10"></circle><path d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"></path>"#
            }
            Self::Eye => {
                r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"></path><circle cx="12" cy="12" r="3"></circle>"#
            }
            Self::Film => {
                r#"<rect width="18" height="18" x="3" y="3" rx="2"></rect><path d="M7 3v18M17 3v18M3 7h4m-4 5h18M3 17h4M17 7h4m-4 10h4"></path>"#
            }
            Self::Flame => {
                r#"<path d="M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z"></path>"#
            }
            Self::Heart => {
                r#"<path d="M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"></path>"#
            }
            Self::History => {
                r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path><path d="M3 3v5h5"></path><path d="M12 7v5l4 2"></path>"#
            }
            Self::Info => {
                r#"<circle cx="12" cy="12" r="10"></circle><path d="M12 16v-4"></path><path d="M12 8h.01"></path>"#
            }
            Self::Layers => {
                r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"></path><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"></path><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"></path>"#
            }
            Self::Link => {
                r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"></path><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"></path>"#
            }
            Self::List => {
                r#"<path d="M3 5h.01"></path><path d="M3 12h.01"></path><path d="M3 19h.01"></path><path d="M8 5h13"></path><path d="M8 12h13"></path><path d="M8 19h13"></path>"#
            }
            Self::MessageCircle => {
                r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"></path>"#
            }
            Self::MessagesSquare => {
                r#"<path d="M16 10a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 14.286V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"></path><path d="M20 9a2 2 0 0 1 2 2v10.286a.71.71 0 0 1-1.212.502l-2.202-2.202A2 2 0 0 0 17.172 19H10a2 2 0 0 1-2-2v-1"></path>"#
            }
            Self::Newspaper => {
                r#"<path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 1 1-4 0V9h4"></path><path d="M10 6h8m-8 4h8m-8 4h8m-8 4h8"></path>"#
            }
            Self::PenLine => {
                r#"<path d="M12 19h10M4 15 16 3a2.83 2.83 0 0 1 4 4L8 19l-5 1zM14 5l4 4"></path>"#
            }
            Self::Play => {
                r#"<path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"></path>"#
            }
            Self::Plus => r#"<path d="M5 12h14"></path><path d="M12 5v14"></path>"#,
            Self::Quote => {
                r#"<path d="M3 21c4 0 7-3 7-8V5H2v8h4c0 2-1 4-3 5zM15 21c4 0 7-3 7-8V5h-8v8h4c0 2-1 4-3 5z"></path>"#
            }
            Self::RotateCcw => {
                r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path><path d="M3 3v5h5"></path>"#
            }
            Self::Scale => {
                r#"<path d="m16 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z"></path><path d="m2 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z"></path><path d="M7 21h10"></path><path d="M12 3v18"></path><path d="M3 7h2c2 0 5-1 7-2 2 1 5 2 7 2h2"></path>"#
            }
            Self::Search => {
                r#"<path d="m21 21-4.34-4.34"></path><circle cx="11" cy="11" r="8"></circle>"#
            }
            Self::ShieldCheck => {
                r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"></path><path d="m9 12 2 2 4-4"></path>"#
            }
            Self::ShoppingBag => {
                r#"<path d="M16 10a4 4 0 0 1-8 0"></path><path d="M3.103 6.034h17.794"></path><path d="M3.4 5.467a2 2 0 0 0-.4 1.2V20a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6.667a2 2 0 0 0-.4-1.2l-2-2.667A2 2 0 0 0 17 2H7a2 2 0 0 0-1.6.8z"></path>"#
            }
            Self::Tag => {
                r#"<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"></path><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"></circle>"#
            }
            Self::Smile => {
                r#"<circle cx="12" cy="12" r="10"></circle><path d="M8 14s1.5 2 4 2 4-2 4-2"></path><path d="M9 9h.01"></path><path d="M15 9h.01"></path>"#
            }
            Self::TriangleAlert => {
                r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"></path><path d="M12 9v4"></path><path d="M12 17h.01"></path>"#
            }
            Self::Upload => {
                r#"<path d="M12 3v12"></path><path d="m17 8-5-5-5 5"></path><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>"#
            }
            Self::Users => {
                r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2m20 0v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"></path><circle cx="9" cy="7" r="4"></circle>"#
            }
        }
    }
}

/// One icon, sized and coloured by `class`.
pub fn icon(icon: Icon, class: &str) -> Markup {
    html! {
        svg viewBox="0 0 24 24" class=(format!("shrink-0 {class}")) fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            (PreEscaped(icon.paths()))
        }
    }
}

/// A label led by its icon: the inside of a heading, a tab or a link.
pub fn lead(mark: Icon, label: &str) -> Markup {
    html! {
        span class="inline-flex items-center gap-2" {
            (icon(mark, "size-[1.15em] text-accent-text"))
            (label)
        }
    }
}

/// One fact of a `dl`: what it is for assistive technology, the icon and the
/// value for the eye.
pub fn fact(mark: Icon, name: &str, value: &str) -> Markup {
    html! {
        div class="inline-flex min-h-7 items-center gap-1.5 rounded-full bg-surface-2 px-2.5 py-1 text-[13px] font-semibold leading-none text-foreground" {
            dt class="sr-only" { (name) }
            (icon(mark, "size-3.5 text-muted"))
            dd { (value) }
        }
    }
}

/// A link as a pill with its icon.
pub fn chip_link(mark: Icon, href: &str, label: &str) -> Markup {
    html! {
        a href=(href) class="archive-link inline-flex min-h-11 items-center gap-2 rounded-full border border-border bg-surface px-4 text-sm font-semibold text-foreground transition-colors hover:border-accent hover:text-accent-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
            (icon(mark, "size-4 text-accent-text"))
            (label)
        }
    }
}

/// The ordinary list stays on the page. The client only exposes this
/// control when the optional, keyboard-accessible card viewer can run.
pub fn deck_button(code: &str) -> Markup {
    let label = match code {
        "ko" => "한 장씩 보기",
        "ja" => "1枚ずつ見る",
        "zh" => "逐张浏览",
        "zh-tw" => "逐張瀏覽",
        _ => "Browse cards",
    };
    html! {
        button type="button" data-deck-open=(code) class="deck-trigger" aria-haspopup="dialog" title=(label) {
            svg viewBox="0 0 24 24" class="size-[18px]" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" fill="none" aria-hidden="true" {
                rect x="6" y="4" width="12" height="16" rx="2.5" {}
                path d="m3.5 6-2 1.1 1.8 10.6m17.2-11.7 2 1.1-1.8 10.6" stroke-linecap="round" {}
            }
            (label)
        }
    }
}

/// How something works, as the steps it takes, in order.
pub fn steps(label: &str, items: &[(Icon, &str)]) -> Markup {
    html! {
        ol aria-label=(label) class="flex items-start" {
            @for (index, (mark, text)) in items.iter().enumerate() {
                @if index > 0 {
                    li aria-hidden="true" class="mt-2.5 text-muted" { (icon(Icon::ChevronRight, "size-4")) }
                }
                li class="flex min-w-0 flex-1 flex-col items-center gap-1.5 text-center" {
                    span class="grid size-9 place-items-center rounded-full bg-accent-soft text-accent-text" { (icon(*mark, "size-[18px]")) }
                    span class="text-xs font-semibold leading-tight text-foreground [word-break:keep-all]" { (text) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_is_never_the_only_thing_said() {
        let html = fact(Icon::Calendar, "처음 나온 해", "2003년").into_string();
        assert!(html.contains(r#"<dt class="sr-only">처음 나온 해</dt>"#));
        assert!(html.contains("<dd>2003년</dd>"));
        assert!(html.contains(r#"aria-hidden="true""#));
        for (mark, label) in [
            (Icon::BookOpen, "뜻"),
            (Icon::Newspaper, "이번 주"),
            (Icon::Clock, "내용 검토"),
            (Icon::ShieldCheck, "사용 안전"),
            (Icon::PenLine, "편집 정보"),
            (Icon::Users, "독자"),
            (Icon::Film, "원본 장면"),
            (Icon::Quote, "인용"),
        ] {
            let html = lead(mark, label).into_string();
            assert!(html.contains(r#"aria-hidden="true""#));
            assert!(html.ends_with(&format!("{label}</span>")));
        }
    }

    #[test]
    fn steps_keep_their_order_and_hide_the_arrows() {
        let html = steps("방법", &[(Icon::Heart, "가"), (Icon::BookCheck, "나")]).into_string();
        assert!(html.starts_with(r#"<ol aria-label="방법""#));
        assert_eq!(html.matches("<li").count(), 3);
        assert_eq!(html.matches(r#"<li aria-hidden="true""#).count(), 1);
        assert!(html.find("가").expect("first") < html.find("나").expect("second"));
    }
}
