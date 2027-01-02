//! What Plus changes, drawn for `/plus`: one switch between a reader
//! without Plus and one with it. A meme document loses the ad slots of
//! `pages::ads`, the export card of `og::export_card` loses its watermark,
//! and a folded table says the same screen by screen.
//!
//! The two radio buttons hold the state and `ui/globals.css` (`.plus-compare`)
//! reads it, so the switch works before the script has run.

use std::sync::OnceLock;

use maud::{Markup, PreEscaped, html};

use crate::og::export_card::{ExportCard, Format, Template};
use crate::og::svg_open;
use crate::pages::kit::{self, Icon};

/// Each screen: without Plus, with it. The ad counts are the placements of
/// `ads::Placement`; a screen `ads::Page` does not name carries none.
const SCREENS: &[(&str, &str, &str)] = &[
    ("홈", "최근 밈 아래 1곳", "광고 없음"),
    ("밈 문서", "뜻 아래와 관련 밈 위, 최대 2곳", "광고 없음"),
    ("주간호", "두 번째·네 번째 밈 뒤, 최대 2곳", "광고 없음"),
    ("가이드", "본문 사이 최대 3곳", "광고 없음"),
    ("작품별 밈 모음", "목록 아래 1곳", "광고 없음"),
    ("찾기·분류·연표 등", "광고 없음", "광고 없음"),
    ("저장한 밈 카드", "catchmeme.com 표시", "표시 없음"),
    ("내보내기 한도", "시간당 30회", "시간당 60회"),
    ("카드 화질", "기본", "기본 또는 HD"),
];

const BAR: &str = "h-1.5 rounded-full bg-border";
/// The slot `ads::slot` reserves: 280px on a phone's 358px column.
const AD: &str = "grid aspect-[358/280] place-items-center rounded-md border border-dashed border-muted bg-[repeating-linear-gradient(135deg,var(--surface-2)_0_6px,transparent_6px_12px)]";
const OPTION: &str = "relative grid min-h-11 min-w-24 cursor-pointer place-items-center rounded-full px-5 text-sm font-bold";
/// The card's bottom right corner, where the watermark is drawn.
const CORNER: &str = "920 555 280 75";

fn part(label: &str, bars: &[&str]) -> Markup {
    html! {
        div class="mt-3 space-y-1.5" {
            p class="text-xs font-bold" { (label) }
            @for width in bars { div class=(format!("{BAR} {width}")) {} }
        }
    }
}

/// One slot; the switch folds it away.
fn ad() -> Markup {
    html! {
        div class="plus-ad" {
            div { div class=(AD) { span class="rounded bg-surface px-1.5 text-xs font-semibold text-muted" { "광고" } } }
        }
    }
}

/// What rolls from the reader without Plus to the one with it.
fn roll(free: &str, plus: &str) -> Markup {
    html! {
        span class="plus-roll font-bold text-foreground" {
            span class="plus-roll__strip" { span { (free) } span { (plus) } }
        }
    }
}

/// A meme document in small: the sections in the page's order, and the two
/// slots where `meme_detail` puts them.
fn document() -> Markup {
    html! {
        div class="plus-doc rounded-xl border border-border bg-surface p-3" aria-hidden="true" {
            div class="h-3 w-3/4 rounded-full bg-foreground" {}
            div class="mt-3 grid aspect-video place-items-center rounded-md bg-surface-2 text-muted" { (kit::icon(Icon::Play, "size-5")) }
            (part("뜻", &["w-full", "w-11/12", "w-2/3"]))
            (ad())
            (part("유래", &["w-full", "w-4/5"]))
            (part("이렇게 써요", &["w-11/12", "w-3/5"]))
            (part("출처", &["w-2/3"]))
            (ad())
            div class="mt-3 space-y-1.5" {
                p class="text-xs font-bold" { "같은 분류의 밈" }
                div class="grid grid-cols-2 gap-1.5" {
                    div class="h-9 rounded-md bg-surface-2" {}
                    div class="h-9 rounded-md bg-surface-2" {}
                }
            }
        }
    }
}

/// The paths of one export card, as the export route draws it.
fn card_paths(watermark: bool) -> String {
    let card = ExportCard {
        title: "원영적 사고 / 럭키비키".to_owned(),
        summary: "어떤 상황이든 행운으로 받아들이는 초긍정적 태도".to_owned(),
        safety: "green".to_owned(),
        locale: "ko".to_owned(),
        template: Template::Classic,
        format: Format::Card,
        watermark,
    };
    let (width, height) = Format::Card.size();
    let svg = card.svg();
    svg.strip_prefix(svg_open(width, height).as_str())
        .and_then(|rest| rest.strip_suffix("</svg>"))
        .unwrap_or_default()
        .to_owned()
}

/// The card without its watermark, and the watermark: the card draws it last.
fn card_parts() -> (String, String) {
    let base = card_paths(false);
    let mark = card_paths(true)
        .strip_prefix(base.as_str())
        .unwrap_or_default()
        .to_owned();
    (base, mark)
}

/// The card, and its bottom right corner enlarged. The switch fades the
/// watermark in both.
fn card(base: &str, mark: &str) -> Markup {
    let (width, height) = Format::Card.size();
    html! {
        div aria-hidden="true" {
            svg viewBox=(format!("0 0 {width} {height}")) class="block h-auto w-full rounded-lg border border-border" {
                g id="plus-card-base" { (PreEscaped(base)) }
                g class="plus-mark" { g id="plus-card-mark" { (PreEscaped(mark)) } }
            }
            p class="mt-3 text-xs text-muted" { "오른쪽 아래 확대" }
            svg viewBox=(CORNER) class="mt-1 block h-auto w-full rounded-lg border border-border" {
                (PreEscaped(r##"<use href="#plus-card-base"></use><use class="plus-mark" href="#plus-card-mark"></use>"##))
            }
        }
    }
}

fn option(id: &str, label: &str, checked: bool) -> Markup {
    html! {
        label class=(OPTION) {
            input type="radio" name="plus-view" id=(id) class="sr-only" checked[checked];
            (label)
        }
    }
}

/// `ads_live`: whether a reader without Plus meets ads today (`ads::live`).
/// A member starts on their own side of the switch.
pub(super) fn section(ads_live: bool, member: bool) -> Markup {
    // ponytail: the card is laid out once, on the first request for the
    // page; move it to the blocking pool if that request shows up slow.
    static CARD: OnceLock<(String, String)> = OnceLock::new();
    let (base, mark) = CARD.get_or_init(card_parts);
    html! {
        section class="plus-compare mt-10" aria-labelledby="plus-compare" data-plus-compare {
            h2 id="plus-compare" class="text-xl font-bold" { (kit::lead(Icon::Eye, "무엇이 달라지나요")) }
            @if !ads_live {
                p class="mt-3 flex items-start gap-2 rounded-xl bg-surface-2 px-4 py-3 text-sm" {
                    (kit::icon(Icon::Info, "mt-0.5 size-4 text-muted"))
                    span { "지금은 무료 화면에도 광고가 없어요. 아래는 광고를 켰을 때예요." }
                }
            }
            div class="plus-switch mt-5" role="radiogroup" aria-label="무료와 Plus 바꿔 보기" {
                span class="plus-switch__pill" aria-hidden="true" {}
                (option("plus-view-free", "무료", !member))
                (option("plus-view-plus", "Plus", member))
            }
            div class="plus-say mt-4 max-w-xl break-keep text-base" {
                p class="plus-say__free" { "광고 최대 2곳 · 카드에 catchmeme.com 표시 · 기본 화질, 시간당 30회" }
                p class="plus-say__plus" { "광고·광고 스크립트 없음 · 카드 표시 없음 · HD 선택, 시간당 60회" }
            }
            div class="mt-6 grid items-start gap-8 sm:grid-cols-[minmax(0,17rem)_minmax(0,20rem)]" {
                figure class="max-w-[17rem]" {
                    figcaption class="mb-3 flex items-baseline justify-between gap-3" {
                        span class="font-bold" { "밈 문서" }
                        span class="text-sm text-muted" aria-hidden="true" { "광고 " (roll("2", "0")) "곳" }
                    }
                    (document())
                }
                figure class="max-w-[17rem] sm:max-w-xs" {
                    figcaption class="mb-3 flex items-baseline justify-between gap-3" {
                        span class="font-bold" { "저장한 밈 카드" }
                        span class="text-sm text-muted" aria-hidden="true" { "표시 " (roll("있음", "없음")) }
                    }
                    (card(base, mark))
                }
            }
            details class="mt-10" {
                summary class="min-h-11 cursor-pointer py-2 font-bold" { "화면별로 보면" }
                table class="plus-table mt-3 w-full break-keep text-left text-sm" {
                    thead {
                        tr {
                            th scope="col" class="w-[32%] py-2 pr-3 font-semibold text-muted" { "화면" }
                            th scope="col" class="py-2 pr-3 font-semibold" { "무료" }
                            th scope="col" class="w-[24%] py-2 font-semibold" { "Plus" }
                        }
                    }
                    tbody {
                        @for (screen, free, plus) in SCREENS {
                            tr class="border-t border-border align-top" {
                                th scope="row" class="py-2.5 pr-3 font-semibold" { (screen) }
                                td class="py-2.5 pr-3" { (free) }
                                td class="py-2.5" { (plus) }
                            }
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

    #[test]
    fn the_document_has_the_two_ad_slots() {
        assert_eq!(document().into_string().matches("plus-ad").count(), 2);
    }

    #[test]
    fn the_card_is_the_export_card_and_its_watermark_apart() {
        let (base, mark) = card_parts();
        assert!(!base.is_empty() && !base.contains("<svg"));
        // Every text is glyph paths: the watermark is one more of them.
        assert_eq!(mark.matches("<path").count(), 1);
    }

    #[test]
    fn the_section_says_when_ads_are_off_and_starts_on_the_viewers_side() {
        let off = section(false, false).into_string();
        assert!(off.contains("무료 화면에도 광고가 없어요"));
        assert!(off.contains(r#"id="plus-view-free" class="sr-only" checked"#));
        assert!(off.contains(r##"href="#plus-card-mark""##) && off.contains("화면별로 보면"));
        let member = section(true, true).into_string();
        assert!(!member.contains("무료 화면에도 광고가 없어요"));
        assert!(member.contains(r#"id="plus-view-plus" class="sr-only" checked"#));
        assert!(member.contains("시간당 30회") && member.contains("시간당 60회"));
        assert!(member.contains("기본 또는 HD"));
    }
}
