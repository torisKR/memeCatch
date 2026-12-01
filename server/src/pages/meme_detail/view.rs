//! The body of the Korean meme page (02 §6.2): one column of 768px, in this
//! order — breadcrumb, answer card, original scene, other scenes, meaning,
//! slot D1, origin, usage, caution, context signals, market passport,
//! sources, editorial block, slot D2 — then the related memes at the site's
//! width. A block without data is not drawn.

use maud::{Markup, html};

use super::sources::{HOUSE_ORIGINAL_LABEL, origin_year_label};
use super::{MemeDocument, UsageExample};
use super::{appendix, export, sections, signal_trace};
use crate::pages::i18n::Locale;
use crate::pages::kit::{self, Icon};
use crate::pages::labels::{self, Lifecycle, SafetyLevel};

const SAVED_CLASS: &str = "border-accent bg-accent-soft text-accent shadow-[0_0_0_1px_color-mix(in_srgb,var(--flame-500)_22%,transparent),0_8px_32px_-8px_color-mix(in_srgb,var(--flame-500)_42%,transparent)]";
const UNSAVED_CLASS: &str = "border-border bg-surface text-foreground";
const HEADING: &str = "text-lg font-bold [word-break:keep-all]";
const BODY: &str = "mt-1.5 whitespace-pre-line text-base leading-relaxed [word-break:keep-all]";
/// Characters of the origin compared with the start of the meaning.
const ORIGIN_PREFIX_CHARS: usize = 25;

/// `components/share-button.tsx`: `edition` is an edition's site name and
/// "copied" status, which `ui/page.js` uses instead of the Korean ones.
pub fn share_button(path: &str, title: &str, label: &str, edition: Option<(&str, &str)>) -> Markup {
    html! {
        button type="button" class="hover-glow-flame inline-flex min-h-11 items-center gap-1.5 rounded-full border border-border bg-surface px-4 text-sm font-semibold transition-colors hover:border-accent hover:text-accent active:scale-[0.97]" data-share=(path) data-share-title=(title) data-share-site=[edition.map(|(site, _)| site)] data-share-copied=[edition.map(|(_, copied)| copied)] {
            svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                circle cx="6" cy="12" r="2.5" {}
                circle cx="17" cy="6" r="2.5" {}
                circle cx="17" cy="18" r="2.5" {}
                path d="m8.3 10.8 6.4-3.6M8.3 13.2l6.4 3.6" {}
            }
            (label)
        }
        p role="status" aria-live="polite" class="sr-only" {}
    }
}

/// `components/save-button.tsx` before it knows the visitor, in the page's
/// language. `ui/save.js` swaps the two class lists and the label, and opens
/// the frame's sign-in dialog.
pub fn save_button(meme_id: &str, locale: Locale) -> Markup {
    let copy = serde_json::to_string(locale.save()).expect("save copy serializes");
    html! {
        div {
            button type="button" aria-pressed="false" class="inline-flex min-h-11 w-full items-center justify-center gap-2 rounded-xl border px-4 text-base font-semibold transition-colors border-border bg-surface text-foreground" data-save-meme=(meme_id) data-save-copy=(copy) data-saved-class=(SAVED_CLASS) data-unsaved-class=(UNSAVED_CLASS) {
                svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true" {
                    path d="M6 4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v17l-6-4-6 4V4Z" stroke-linecap="round" stroke-linejoin="round" {}
                }
                (locale.save().save_button)
            }
            p role="status" aria-live="polite" class="mt-1 min-h-5 text-center text-sm text-muted" {}
        }
    }
}

pub struct DetailView<'a> {
    pub meme: &'a MemeDocument,
    /// `memePathFrom(short_id, slug)`.
    pub path: &'a str,
    pub usage_examples: &'a [UsageExample],
    /// JSON-LD blocks, in page order.
    pub json_ld: Markup,
    /// The AdSense client, when this document may carry ads and the loader
    /// is switched on. Nothing is rendered for it: the loader is added in the
    /// browser, on the live host only (`ui/page.js`).
    pub ads_client: Option<&'a str>,
    /// `ContextNav`, from the request's query.
    pub context_nav: Markup,
    /// The original scene (`mod.rs` `deliver`).
    pub scene: Markup,
    pub other_scenes: Markup,
    /// Slots D1 (after the meaning) and D2 (before the related memes).
    pub slots: (Markup, Markup),
    pub blocks: sections::Blocks,
}

/// The text with spaces and punctuation left out: what two texts are
/// compared by.
fn letters(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The origin only repeats the meaning: all of it is in the meaning, or both
/// start with the same 25 characters (spaces and punctuation aside).
pub fn origin_repeats_meaning(origin: &str, description: &str) -> bool {
    let origin = letters(origin);
    let description = letters(description);
    if origin.is_empty() {
        return false;
    }
    description.contains(&origin)
        || (origin.chars().count() >= ORIGIN_PREFIX_CHARS
            && origin
                .chars()
                .take(ORIGIN_PREFIX_CHARS)
                .eq(description.chars().take(ORIGIN_PREFIX_CHARS)))
}

pub fn main(view: &DetailView<'_>) -> Markup {
    let meme = view.meme;
    let usage_note = meme
        .usage_note
        .as_deref()
        .filter(|note| !note.trim().is_empty());
    let caution = meme
        .caution
        .as_deref()
        .filter(|text| !text.trim().is_empty());
    let origin = (!meme.origin.trim().is_empty()
        && !origin_repeats_meaning(&meme.origin, &meme.description))
    .then_some(meme.origin.as_str());
    html! {
        main class="mx-auto max-w-site px-4 py-5 pb-14" data-meme-id=(meme.id) data-ads=[view.ads_client] {
            (view.json_ld)
            article class="mx-auto max-w-3xl space-y-6" {
                (breadcrumb(meme))
                (view.context_nav)
                (answer_card(meme, view.path))
                (view.scene)
                (view.other_scenes)
                // T3: the work block (`works::work_block`) goes here, when the
                // meme is linked to a work.
                @if !meme.description.is_empty() {
                    section aria-labelledby="meme-meaning" data-detail-order="meaning" {
                        h2 id="meme-meaning" class=(HEADING) { (kit::lead(Icon::BookOpen, "뜻")) }
                        p data-korean-body class=(BODY) { (meme.description) }
                    }
                }
                (view.slots.0)
                @if origin.is_some() || meme.is_house_original() {
                    section aria-labelledby="meme-origin" data-detail-order="origin" {
                        h2 id="meme-origin" class=(HEADING) {
                            (kit::lead(Icon::History, if meme.is_house_original() { "어떻게 만들었나요?" } else { "유래" }))
                        }
                        @if meme.is_house_original() {
                            p class="mt-1.5 text-sm font-semibold text-foreground" { (HOUSE_ORIGINAL_LABEL) }
                        }
                        @if let Some(origin) = origin {
                            p data-korean-body class=(BODY) { (origin) }
                        }
                    }
                }
                @if usage_note.is_some() || !view.usage_examples.is_empty() {
                    section aria-labelledby="meme-usage" data-detail-order="usage" class="space-y-3" {
                        h2 id="meme-usage" class=(HEADING) { (kit::lead(Icon::MessageCircle, "이렇게 써요")) }
                        @if let Some(note) = usage_note {
                            p data-korean-body class=(BODY) { (note) }
                        }
                        (usage_examples(view.usage_examples))
                    }
                }
                @if let Some(caution) = caution {
                    section aria-labelledby="meme-caution" data-detail-order="caution" {
                        h2 id="meme-caution" class=(HEADING) { (kit::lead(Icon::TriangleAlert, "쓰면 안 되는 상황")) }
                        p data-korean-body class=(BODY) { (caution) }
                    }
                }
                (appendix::context_signals(meme))
                // T4: the standard dictionary block
                // (`dictionary_citation::section`) goes here.
                (view.blocks.passport)
                (view.blocks.sources)
                (view.blocks.editorial)
                (view.slots.1)
            }
            div class="mt-10" { (view.blocks.related) }
        }
    }
}

/// Home › the category's hub › this meme. A category without a hub has
/// no middle step.
fn breadcrumb(meme: &MemeDocument) -> Markup {
    const LINK: &str = "inline-flex min-h-11 items-center underline-offset-4 hover:text-foreground hover:underline";
    html! {
        nav aria-label="이동 경로" class="text-sm text-muted" {
            ol class="flex flex-wrap items-center gap-x-1.5" {
                li { a href="/" class=(LINK) { "홈" } }
                @if let Some((label, path)) = labels::category_hub(&meme.category) {
                    li aria-hidden="true" { (kit::icon(Icon::ChevronRight, "size-3.5")) }
                    li { a href=(path) class=(LINK) { (label) } }
                }
                li aria-hidden="true" { (kit::icon(Icon::ChevronRight, "size-3.5")) }
                li class="min-w-0 truncate text-foreground" aria-current="page" { (meme.title) }
            }
        }
    }
}

/// `components/answer-card.tsx`: name, one-line meaning, kind and year,
/// the signal, the lifecycle, and what can be done with it. The entrance and
/// the glow are CSS animations (`ui/site.css`).
fn answer_card(meme: &MemeDocument, path: &str) -> Markup {
    let safety = SafetyLevel::parse(&meme.safety_level);
    let lifecycle = Lifecycle::parse(&meme.lifecycle_status);
    html! {
        section aria-label="정답 카드" class="answer-card-in rounded-3xl border border-border bg-surface p-5 shadow-sm sm:p-8" {
            div class="flex items-start justify-between gap-3" {
                h1 class="meme-detail-title-title min-w-0 flex-1 whitespace-normal text-3xl font-extrabold leading-[1.15] tracking-[-0.03em] md:text-5xl" { (meme.title) }
                (copy_button(&format!("{}: {}", meme.title, meme.summary), "밈 명칭 및 요약 복사", CopyStyle::Pill))
            }
            p id="meme-summary" data-korean-lead class="mt-1.5 text-lg leading-relaxed text-foreground [word-break:keep-all]" { (meme.summary) }
            // What kind of meme and from when, at a glance.
            @let category = labels::category_tag(&meme.category, "");
            @let year = origin_year_label(meme.origin_year, &meme.year_precision);
            @if category.is_some() || year.is_some() {
                dl class="mt-3 flex flex-wrap items-center gap-2" {
                    @if let Some(tag) = category {
                        div { dt class="sr-only" { "분류" } dd { (tag) } }
                    }
                    @if let Some(year) = year { (kit::fact(Icon::Calendar, "처음 나온 해", &year)) }
                    // T3: the work chip goes here, when the meme has a work.
                }
            }
            @if meme.doc_class == "event" {
                p class="mt-3 inline-flex items-center gap-1.5 rounded-full bg-safety-gray-bg px-3 py-1 text-sm font-semibold text-safety-gray" {
                    (kit::icon(Icon::Newspaper, "size-4"))
                    "밈이 아니라 인터넷 문화 사건 기록이에요"
                }
            }
            div class="relative mt-4" {
                span aria-hidden="true" class="answer-card-glow pointer-events-none absolute inset-0 rounded-2xl" style=(format!("box-shadow:0 0 24px 4px var(--safety-{})", safety.token())) {}
                p class=(format!("safety-pulse instrument-grid flex min-h-14 items-center gap-3 rounded-2xl px-5 py-3.5 shadow-[0_0_0_1px_color-mix(in_srgb,currentColor_38%,transparent),0_0_10px_-2px_color-mix(in_srgb,currentColor_55%,transparent)] {}", safety.tone())) {
                    span aria-hidden="true" class="grid size-9 shrink-0 place-items-center rounded-full bg-[color-mix(in_srgb,currentColor_14%,transparent)] text-2xl leading-none" {
                        (safety.icon("size-6"))
                    }
                    span class="flex min-w-0 flex-col" {
                        span class="text-sm font-medium opacity-80" { "사용 안전 신호" }
                        span class="text-xl font-bold leading-tight" { (safety.label()) }
                    }
                }
            }
            div class="mt-4 flex items-center gap-4" {
                p class="flex shrink-0 items-center gap-1.5 text-sm text-muted" {
                    (kit::icon(Icon::Activity, "size-4"))
                    span class="sr-only" { "유행 단계 " }
                    strong class="font-bold text-foreground" { (lifecycle.label()) }
                }
                div class="min-w-0 flex-1" {
                    (signal_trace::large(lifecycle))
                }
            }
            div class="mt-5 flex flex-wrap items-start gap-2 border-t border-border pt-4" {
                div class="min-w-[10rem] flex-1" { (save_button(&meme.id, Locale::korean())) }
                (share_button(path, &meme.title, "공유", None))
                (export::button(&meme.short_id, Locale::korean()))
            }
        }
    }
}

#[derive(Clone, Copy)]
enum CopyStyle {
    Pill,
    Mini,
    MiniInBubble,
}

/// `components/copy-text-button.tsx` before a click. `site.js` copies
/// `data-copy` to the clipboard.
fn copy_button(text: &str, aria_label: &str, style: CopyStyle) -> Markup {
    const BASE: &str = "inline-flex items-center justify-center font-medium transition-all active:scale-95 select-none focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent";
    const MINI: &str = "min-h-11 min-w-11 px-2 text-xs rounded-md border border-border/80 bg-surface text-muted hover:text-foreground hover:border-accent/50";
    let class = match style {
        CopyStyle::Pill => format!(
            "{BASE} min-h-11 px-3 py-1.5 text-xs rounded-full border border-border bg-surface text-foreground shadow-xs hover:border-accent/50 hover:bg-accent/5 shrink-0 mt-0.5"
        ),
        CopyStyle::Mini => format!("{BASE} {MINI} shrink-0"),
        // Fainter until its speech bubble is hovered.
        CopyStyle::MiniInBubble => {
            format!("{BASE} {MINI} shrink-0 opacity-80 group-hover:opacity-100")
        }
    };
    html! {
        button type="button" aria-label=(aria_label) title=(aria_label) class=(class) data-copy=(text) {
            svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="lucide lucide-copy h-3.5 w-3.5 shrink-0 opacity-70" aria-hidden="true" {
                rect width="14" height="14" x="8" y="8" rx="2" ry="2" {}
                path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" {}
            }
            @if matches!(style, CopyStyle::Pill) {
                span class="ml-1" { "복사" }
            }
        }
    }
}

#[cfg(test)]
pub(in crate::pages) fn analytics_controls_fixture(site: &crate::pages::document::Site) -> Markup {
    use crate::pages::document::{Head, page};

    let path = "/memes/fixture1-example";
    page(
        site,
        &Head::default(),
        path,
        html! {
            main data-meme-id="00000000-0000-4000-8000-000000000001" {
                (copy_button("예시 캡션", "밈 명칭 및 요약 복사", CopyStyle::Pill))
                (share_button(path, "예시 밈", "공유", None))
            }
        },
    )
}

/// `components/usage-examples.tsx`: each example's situation, then its
/// sentence (or the conversation it was said in) with a copy button.
fn usage_examples(examples: &[UsageExample]) -> Markup {
    html! {
        @if !examples.is_empty() {
            ul class="space-y-3" {
                @for example in examples {
                    li class="rounded-xl border border-border/80 bg-surface-2/60 p-4 sm:p-5" {
                        span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-foreground" {
                            span aria-hidden="true" class="size-1.5 rounded-full bg-accent" {}
                            span class="sr-only" { "상황: " }
                            (example.situation)
                        }
                        div class="mt-3 space-y-3" {
                            @if example.dialogue.is_empty() {
                                div class="group flex w-full items-center justify-between gap-3 rounded-2xl rounded-tl-xs border border-border bg-surface p-3.5 text-sm leading-relaxed text-foreground shadow-xs sm:text-base" {
                                    p class="break-words font-medium" { (example.text) }
                                    (copy_button(&example.text, "예문 복사", CopyStyle::Mini))
                                }
                            } @else {
                                @for line in &example.dialogue {
                                    @let is_user = line.speaker == "나" || line.speaker.contains("사용자");
                                    div class=(if is_user { "flex flex-col items-end" } else { "flex flex-col items-start" }) {
                                        span class="mb-1 px-1 text-xs font-semibold text-muted" { (line.speaker) }
                                        div class=(format!("group relative flex max-w-[88%] items-center gap-2 rounded-2xl px-4 py-2.5 text-sm leading-relaxed shadow-xs sm:max-w-[78%] sm:text-base {}", if is_user { "rounded-tr-xs border border-accent/40 bg-accent/15 font-medium text-foreground" } else { "rounded-tl-xs border border-border bg-surface text-foreground" })) {
                                            p class="flex-1 break-words" { (line.line) }
                                            @if is_user {
                                                (copy_button(&line.line, "밈 답변 복사", CopyStyle::MiniInBubble))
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_origin_that_only_repeats_the_meaning_is_left_out() {
        let meaning = "회의가 길어질 때 쓰는 말. 2021년 커뮤니티에서 퍼졌다.";
        assert!(origin_repeats_meaning(
            "2021년 커뮤니티에서 퍼졌다",
            meaning
        ));
        assert!(origin_repeats_meaning(
            " 회의가 길어질 때, 쓰는 말! ",
            meaning
        ));
        let long = "가나다라마바사아자차카타파하가나다라마바사아자차카타파하";
        assert!(origin_repeats_meaning(
            &format!("{long} 그 뒤 방송에서 다시 쓰였다."),
            &format!("{long} 지금도 쓴다.")
        ));
        assert!(!origin_repeats_meaning(
            "2019년 예능 프로그램의 한 장면에서 시작됐다.",
            meaning
        ));
        assert!(!origin_repeats_meaning("", meaning));
    }
}
