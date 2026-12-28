//! The text edition has no scene, media gallery, third-party preview or ad
//! slot. The original evidence, corrections and conversation remain accessible.
use maud::{Markup, html};

use super::{
    CopyStyle, DetailView, alias_line, breadcrumb, copy_button, export, save_button, share_button,
    usage_records,
};
use crate::pages::essays::Essay;
use crate::pages::i18n::Locale;
use crate::pages::kit::{self, Icon};
use crate::pages::{dates, records};

fn citation(essay: &Essay, href: &str, title: &str, day: Option<&str>) -> Markup {
    html! {
        p class="essay-cite" data-track="meme_source_opened" data-track-short-id=(essay.id) data-track-from="essay" {
            a href=(href) target="_blank" rel="noopener noreferrer" {
                (kit::icon(Icon::Link, "size-4"))
                span { (title) span class="sr-only" { " (새 창)" } }
                @if let Some(day) = day {
                    time datetime=(day) { (day.replace('-', ".")) }
                }
            }
        }
    }
}

fn comparison(e: &Essay, id: &str) -> Markup {
    html! {
        section aria-labelledby="meme-usage" data-detail-order="usage" class="essay-comparison" {
            h2 id="meme-usage" data-index-title="말투 비교" { "같은 상황, 다른 말투" }
            p class="essay-setup" { (e.compare) }
            p class="essay-credit" { "밈캐치가 쓴 예문" }
            div class="essay-pair" data-essay-compare data-reply-id=(id) {
                @for [when, line, why] in &e.answers {
                    div {
                        h3 { (when) }
                        p class="essay-line" { (line) }
                        p { (why) }
                        (copy_button(line, &format!("{when} 예문 복사"), CopyStyle::Mini))
                    }
                }
                span class="sr-only" role="status" data-reply-status {}
            }
        }
    }
}

pub(super) fn article(view: &DetailView<'_>, e: &Essay) -> Markup {
    let meme = view.meme;
    html! {
        main class="mx-auto max-w-site px-4 py-5 pb-14" data-meme-id=(meme.id) {
            (view.json_ld)
            article class="essay" data-essay=(e.id) {
                (breadcrumb(meme))
                (view.context_nav)
                header class="essay-intro" {
                    div class="essay-label" {
                        span class="essay-eyebrow" { "밈 해설" }
                        span { (e.category) " · " (e.setting) }
                    }
                    h1 class="meme-detail-title-title" { (e.headline) }
                    p id="meme-summary" data-korean-lead { (e.lead) }
                    div class="essay-meta" {
                        a href="#meme-editorial" { "밈캐치 편집" }
                        @if let Some(date) = dates::parse(&e.reviewed) {
                            time datetime=(e.reviewed) { (dates::korean_date(date)) }
                        }
                        a href="#meme-sources" { "출처 보기" }
                    }
                }
                section class="essay-body" aria-labelledby="meme-meaning" data-detail-order="meaning" {
                    h2 id="meme-meaning" data-index-title="뜻과 유래" { (e.origin_heading) }
                    p data-korean-body { (e.origin) }
                    p data-korean-body { (e.interpretation) }
                    (citation(e, &e.source, &e.source_label, None))
                }
                section class="essay-body" aria-labelledby="essay-reuse" data-detail-order="reuse" {
                    h2 id="essay-reuse" data-index-title="실제 쓰임" { (e.reuse_heading) }
                    p data-korean-body { (e.reuse) }
                    (citation(e, &e.record, &e.record_label, Some(&e.day)))
                }
                (comparison(e, &meme.id))
                section class="essay-body" aria-labelledby="meme-caution" data-detail-order="caution" {
                    h2 id="meme-caution" data-index-title="쓸 때 주의" { "이럴 때는 한 번 더 생각해요" }
                    p data-korean-body { (e.note) }
                }
                @if let Some(c) = view.conversation {
                    details class="essay-fold" {
                        summary { "다른 상황의 답장과 평소 말투 비교" }
                        (records::detail_example(&meme.id, c))
                    }
                }
                div class="essay-actions" {
                    (save_button(&meme.id, Locale::korean()))
                    (share_button(view.path, &e.title, "공유", None))
                    (export::button(&meme.short_id, Locale::korean()))
                    (copy_button(&format!("{} — {}", e.title, e.lead), "밈 명칭 및 요약 복사", CopyStyle::Pill))
                }
                (view.blocks.related)
                section class="essay-notes" aria-labelledby="meme-origin" data-detail-order="origin" {
                    h2 id="meme-origin" data-index-title="근거" { "어디까지 확인했나요?" }
                    p { (e.limit) }
                    (alias_line("별칭", &meme.aliases))
                    details class="essay-fold" {
                        summary { "유래와 인용 기록 더 읽기" }
                        p data-korean-body class="whitespace-pre-line" { (meme.origin) }
                        @if let Some(note) = &meme.usage_note { p data-korean-body { (note) } }
                    }
                    details class="essay-fold" {
                        summary data-usage-basis { "실제로 쓰인 기록 " (view.usage_examples.iter().filter(|example| example.record.is_some()).count()) "건" }
                        (usage_records(view.usage_examples, None))
                    }
                }
                (view.blocks.sources)
                (view.blocks.editorial)
                (view.blocks.goods)
            }
        }
    }
}
