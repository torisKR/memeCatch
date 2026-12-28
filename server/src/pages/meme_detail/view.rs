//! The body of the Korean meme page (02 §6.2): one column of 768px, in this
//! order — breadcrumb, answer card, original scene, meaning, slot D1,
//! origin, its work, usage, caution, context signals, other scenes, market
//! passport, sources, editorial block, slot D2 — then the related memes at
//! the site's width. What is read comes before more videos. A block without
//! data is not drawn.

use maud::{Markup, html};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

use super::sources::{HOUSE_ORIGINAL_LABEL, origin_year_label};
use super::{MemeDocument, UsageExample};
use super::{appendix, dictionary_citation, export, sections};
use crate::pages::i18n::Locale;
use crate::pages::kit::{self, Icon};
use crate::pages::labels::{self, SafetyLevel};
use crate::pages::records::{self, Recorded};
use crate::pages::works;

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
    pub usage_video: Option<&'static records::Video>,
    pub usage_examples: &'a [UsageExample],
    pub review: Option<Recorded>,
    pub conversation: Option<&'static records::Conversation>,
    /// JSON-LD blocks, in page order.
    pub json_ld: Markup,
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

#[derive(Deserialize)]
struct CautionReading {
    title: String,
    question: String,
    reading: String,
    label: String,
    href: String,
}

static CAUTION_READINGS: LazyLock<HashMap<String, CautionReading>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/editorial/caution-readings.json"
    ))
    .expect("valid caution readings")
});

fn caution_reading(id: &str, title: &str) -> Markup {
    let Some(note) = CAUTION_READINGS.get(id).filter(|n| n.title == title) else {
        return html! {};
    };
    html! {
        aside class="usage-reading" data-caution-reading {
            h3 { (kit::lead(Icon::BookOpen, &note.question)) }
            p data-korean-body class=(BODY) { (note.reading) }
            a class="font-semibold text-accent-text underline underline-offset-4" href=(note.href) target="_blank" rel="noopener noreferrer" {
                (note.label) " ↗"
            }
        }
    }
}

mod essay;

pub fn main(view: &DetailView<'_>) -> Markup {
    if let Some(feature) = view.blocks.essay {
        return essay::article(view, feature);
    }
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
    let sensitive = meme.safety_level == "red";
    let records = recorded(view.usage_examples).count();
    let show_examples = !sensitive && view.usage_examples.iter().any(|e| e.record.is_none());
    let review = &view.review;
    let conversation = view.conversation;
    html! {
        main class="mx-auto max-w-site px-4 py-5 pb-14" data-meme-id=(meme.id) {
            (view.json_ld)
            article class="mx-auto max-w-3xl space-y-6" {
                (breadcrumb(meme))
                (view.context_nav)
                (answer_card(meme, view.path, view.blocks.work.as_ref().map(|(work, _)| *work), records, review.is_some()))
                (view.scene)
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
                        } @else if meme.is_curated_clip() {
                            p class="mt-1.5 text-sm font-semibold text-foreground" data-clip-credit {
                                "클립 선정·해설은 밈캐치가 맡았습니다. 출처에 적힌 채널은 영상을 게시한 곳이며 최초 촬영자는 확인하지 못했습니다."
                            }
                        }
                        @if let Some(origin) = origin {
                            p data-korean-body class=(BODY) { (origin) }
                        }
                    }
                }
                @if let Some((work, hub)) = &view.blocks.work {
                    (works::work_block(work, hub.as_deref()))
                }
                @if conversation.is_some() || usage_note.is_some() || records > 0 || show_examples {
                    section aria-labelledby="meme-usage" data-detail-order="usage" class="space-y-3" {
                        h2 id="meme-usage" class=(HEADING) { (kit::lead(Icon::MessageCircle, if sensitive { "사건을 전할 때" } else if conversation.is_some() { "이렇게 써요" } else if records > 0 && review.is_none() { "관련 기록" } else { "쓰임과 맥락" })) }
                        @if sensitive { (caution_reading(&meme.short_id, &meme.title)) }
                        @if let Some(c) = conversation { (records::detail_example(&meme.id, c)) }
                        @if conversation.is_some() && review.is_none() && records > 0 {
                            h3 class="font-bold" { "관련 기록" }
                        }
                        @if let Some(feature) = review {
                            div class="usage-reading" {
                                h3 { (kit::lead(Icon::Quote, "다른 자리에서 이렇게 쓰였어요")) }
                                p { (feature.reading) }
                                @let example = &view.usage_examples[feature.featured_index];
                                @if let Some(record) = &example.record {
                                    blockquote cite=(record.url) { (example.text) }
                                    a href=(record.url) target="_blank" rel="noopener noreferrer" {
                                        (kit::icon(Icon::Link, "size-4"))
                                        (record.place) " · " (record.observed_on.replace('-', "."))
                                    }
                                    @if let Some(link) = records::reprint(&meme.short_id, &record.url) {
                                        div {
                                            a href=(link.url) target="_blank" rel="noopener noreferrer" data-reprint {
                                                (kit::icon(Icon::Link, "size-4"))
                                                (link.label)
                                            }
                                        }
                                    }
                                }
                                @if let Some(video) = view.usage_video {
                                    p data-video-reading { (video.note) }
                                    a href=(format!("https://www.youtube.com/watch?v={}", video.id)) target="_blank" rel="noopener noreferrer" {
                                        (kit::icon(Icon::Play, "size-4"))
                                        (video.channel) " 영상 제목 · " (video.day.replace('-', "."))
                                    }
                                }
                            }
                        }
                        @if records > 0 {
                            p class="flex items-center gap-1.5 text-sm font-semibold text-muted" data-usage-basis {
                                (kit::icon(Icon::Eye, "size-4"))
                                span {
                                    @if let Some(feature) = review {
                                        "출처 " (feature.count) "개 · "
                                    }
                                    "공개 기록 " (records) "건 · 긴 제목은 일부만 인용"
                                }
                            }
                        }
                        @if let Some(note) = usage_note {
                            p data-korean-body class=(BODY) { (note) }
                        }
                        @if let Some(feature) = review {
                            details class="usage-background" {
                                summary { "나머지 공개 기록 보기" }
                                (usage_records(view.usage_examples, Some(feature.featured_index)))
                            }
                        } @else {
                            (usage_records(view.usage_examples, None))
                        }
                        @if show_examples && conversation.is_none() {
                            (usage_examples(view.usage_examples))
                        }
                        @if review.is_some() && !sensitive {
                            (kit::chip_link(Icon::BookCheck, records::PATH, "상황별 예문과 다른 밈의 기록"))
                        }
                    }
                }
                @if let Some(caution) = caution {
                    section aria-labelledby="meme-caution" data-detail-order="caution" {
                        h2 id="meme-caution" class=(HEADING) { (kit::lead(Icon::TriangleAlert, "쓰면 안 되는 상황")) }
                        p data-korean-body class=(BODY) { (caution) }
                    }
                }
                (appendix::context_signals(meme, records > 0))
                (dictionary_citation::section(&meme.short_id))
                (view.other_scenes)
                (view.blocks.passport)
                (view.blocks.sources)
                (view.blocks.editorial)
                (view.slots.1)
                (view.blocks.next_example)
                (view.blocks.goods)
            }
            div class="mt-10" { (view.blocks.related) }
        }
    }
}

/// Home › the category's hub › this meme. A category without a hub has
/// no middle step.
fn breadcrumb(meme: &MemeDocument) -> Markup {
    const LINK: &str = "inline-flex min-h-11 min-w-11 items-center underline-offset-4 hover:text-foreground hover:underline";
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
/// the signal and what can be done with it. The entrance and
/// the glow are CSS animations (`ui/site.css`).
fn answer_card(
    meme: &MemeDocument,
    path: &str,
    work: Option<&works::Work>,
    records: usize,
    reviewed: bool,
) -> Markup {
    let safety = SafetyLevel::parse(&meme.safety_level);
    html! {
        section aria-label="정답 카드" class="answer-card-in rounded-3xl border border-border bg-surface p-5 shadow-sm sm:p-8" {
            div class="flex items-start justify-between gap-3" {
                h1 class="meme-detail-title-title min-w-0 flex-1 whitespace-normal text-3xl font-extrabold leading-[1.15] tracking-[-0.03em] md:text-5xl" { (meme.title) }
                @if meme.safety_level != "red" {
                    (copy_button(&format!("{}: {}", meme.title, meme.summary), "밈 명칭 및 요약 복사", CopyStyle::Pill))
                }
            }
            p id="meme-summary" data-korean-lead class="mt-1.5 text-lg leading-relaxed text-foreground [word-break:keep-all]" { (meme.summary) }
            (alias_line("별칭", &meme.aliases))
            // What kind of meme and from when, at a glance.
            @let category = labels::category_tag(&meme.category, "");
            @let year = origin_year_label(meme.origin_year, &meme.year_precision);
            @if category.is_some() || year.is_some() || work.is_some() {
                dl class="mt-3 flex flex-wrap items-center gap-2" {
                    @if let Some(tag) = category {
                        div { dt class="sr-only" { "분류" } dd { (tag) } }
                    }
                    @if let Some(year) = year { (kit::fact(Icon::Calendar, "처음 나온 해", &year)) }
                    @if let Some(work) = work { (kit::fact(Icon::Film, "작품", &work.title)) }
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
                    (signal_basis(records, reviewed))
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

/// What the signal rests on: the usage records further down, or only the
/// meaning and origin, which the editorial policy explains.
fn signal_basis(records: usize, reviewed: bool) -> Markup {
    let (mark, href, label) = if records > 0 {
        (
            Icon::Eye,
            "#meme-usage",
            format!(
                "{} {records}건",
                if reviewed {
                    "사용 기록"
                } else {
                    "관련 자료"
                }
            ),
        )
    } else {
        (
            Icon::BookOpen,
            "/editorial#signal",
            "뜻·유래로 판단".to_owned(),
        )
    };
    html! {
        a href=(href) data-signal-basis class="ml-auto inline-flex min-h-11 shrink-0 items-center gap-1.5 rounded-full px-3 text-sm font-semibold underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current" {
            (kit::icon(mark, "size-4"))
            span class="sr-only" { "판정 근거: " }
            (label)
        }
    }
}

pub(super) fn alias_line(label: &str, aliases: &[String]) -> Markup {
    html! {
        @if !aliases.is_empty() {
            dl class="mt-2 flex gap-2 text-sm text-muted" data-meme-aliases {
                dt class="font-semibold" { (label) }
                dd { (aliases.join(" · ")) }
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

fn recorded(
    examples: &[UsageExample],
) -> impl Iterator<Item = (&UsageExample, &super::UsageRecord)> {
    examples
        .iter()
        .filter_map(|example| Some((example, example.record.as_ref()?)))
}

/// The uses that were seen: what was written and how it was meant, then the
/// day and the page it can be checked on.
fn usage_records(examples: &[UsageExample], featured: Option<usize>) -> Markup {
    html! {
        @if recorded(examples).next().is_some() {
            ul class="divide-y divide-border rounded-xl border border-border px-4" data-usage-records {
                @for (example, record) in examples.iter().enumerate().filter_map(|(i, e)| {
                    (Some(i) != featured).then_some((e, e.record.as_ref()?))
                }) {
                    li class="py-3" {
                        p class="font-medium" { (example.text) }
                        div class="flex flex-wrap items-center gap-x-3 text-sm text-muted" {
                            span class="inline-flex items-center gap-1.5 font-semibold text-foreground" {
                                span aria-hidden="true" class="size-1.5 rounded-full bg-accent" {}
                                span class="sr-only" { "쓰임: " }
                                (example.situation)
                            }
                            span class="inline-flex items-center gap-1.5" {
                                (kit::icon(Icon::Calendar, "size-3.5"))
                                time datetime=(record.observed_on) { (record.observed_on.replace('-', ".")) }
                            }
                            a href=(record.url) target="_blank" rel="noopener noreferrer" class="inline-flex min-h-11 items-center gap-1.5 underline decoration-border underline-offset-2 hover:text-foreground hover:decoration-accent" {
                                (kit::icon(Icon::Link, "size-3.5"))
                                (record.place)
                            }
                        }
                    }
                }
            }
        }
    }
}

/// `components/usage-examples.tsx`: each invented example's situation, then
/// its sentence (or the conversation it was said in) with a copy button.
fn usage_examples(examples: &[UsageExample]) -> Markup {
    let invented: Vec<&UsageExample> = examples.iter().filter(|e| e.record.is_none()).collect();
    html! {
        @if !invented.is_empty() {
            ul class="space-y-3" {
                @for example in invented {
                    li class="rounded-xl border border-border/80 bg-surface-2/60 p-4 sm:p-5" {
                        div class="flex items-center justify-between gap-3" {
                            span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-foreground" {
                                span aria-hidden="true" class="size-1.5 rounded-full bg-accent" {}
                                span class="sr-only" { "상황: " }
                                (example.situation)
                            }
                            span class="inline-flex shrink-0 items-center gap-1 text-xs font-semibold text-muted" {
                                (kit::icon(Icon::PenLine, "size-3.5"))
                                "예문"
                            }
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
    fn a_seen_use_links_to_its_page_and_an_invented_one_says_so() {
        let example = |record| UsageExample {
            situation: "야구".to_owned(),
            text: "아직 배고프다".to_owned(),
            dialogue: Vec::new(),
            record,
        };
        let seen = [example(Some(super::super::UsageRecord {
            url: "https://news.example/1".to_owned(),
            observed_on: "2025-05-08".to_owned(),
            place: "테스트 신문".to_owned(),
            reuse_note: None,
        }))];
        let html = usage_records(&seen, None).into_string();
        assert!(html.contains(r#"href="https://news.example/1""#));
        assert!(html.contains(r#"<time datetime="2025-05-08">2025.05.08</time>"#));
        assert!(usage_examples(&seen).into_string().is_empty());

        let invented = [example(None)];
        assert!(usage_records(&invented, None).into_string().is_empty());
        assert!(usage_examples(&invented).into_string().contains("예문"));

        assert!(
            signal_basis(1, true)
                .into_string()
                .contains("사용 기록 1건")
        );
        assert!(
            signal_basis(0, false)
                .into_string()
                .contains("뜻·유래로 판단")
        );
    }

    #[test]
    fn incident_guidance_is_sourced_and_never_a_copyable_recommendation() {
        assert_eq!(CAUTION_READINGS.len(), 5);
        for (id, item) in CAUTION_READINGS.iter() {
            let body = caution_reading(id, &item.title).into_string();
            assert!(body.contains("data-caution-reading"));
            assert!(body.contains(&item.question) && body.contains(&item.reading));
            assert!(item.href.starts_with("https://"));
            assert!(!body.contains("data-copy"));
            assert!(caution_reading(id, "renamed").into_string().is_empty());
        }
    }

    #[test]
    fn a_featured_use_does_not_hide_its_siblings_on_the_same_page() {
        let mut examples = vec![UsageExample {
            situation: "직접 작성".to_owned(),
            text: "예문".to_owned(),
            dialogue: vec![],
            record: None,
        }];
        examples.extend((0..7).map(|index| UsageExample {
            situation: format!("상황{index}"),
            text: format!("사례{index}"),
            dialogue: vec![],
            record: Some(super::super::UsageRecord {
                url: format!("https://news.example/{}", index % 3),
                observed_on: "2025-05-08".to_owned(),
                place: "신문".to_owned(),
                reuse_note: (index == 3).then(|| "다른 사진을 넣어 장면을 바꿨다.".to_owned()),
            }),
        }));
        let feature = Recorded::from_examples("test", &examples).unwrap();
        assert_eq!(
            (feature.count, feature.cases, feature.featured_index),
            (3, 7, 4)
        );
        let rest = usage_records(&examples, Some(feature.featured_index)).into_string();
        assert_eq!(rest.matches("<li ").count(), 6);
        for i in 0..7 {
            assert_eq!(rest.contains(&format!("사례{i}")), i != 3);
        }
        assert!(!rest.contains("예문"));
    }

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
