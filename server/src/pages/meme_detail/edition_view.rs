//! The `<article>` of a translated meme document
//! (`LocalizedMemePage` in app/[locale]/memes/[key]/page.tsx), with the block
//! rules of the Korean one (02 §6.2): the original scene, an origin only when
//! it does not repeat the meaning, context chips only when the contexts
//! differ, one list of sources named in this language, and nothing that
//! says something is not confirmed yet.

use maud::{Markup, html};

use super::edition::{EditionDocument, presentation_aliases, presentation_prose};
use super::edition_copy::{self, Detail};
use super::{appendix, export, sources, view};
use crate::pages::content_depth::SourceRow;
use crate::pages::dates;
use crate::pages::home::copy as home_copy;
use crate::pages::i18n::{
    EN_TEXT_REVIEW, Locale, contains_non_english_script, edition_display_title,
};

const PANEL: &str = "glass-panel relative overflow-hidden rounded-2xl p-5 sm:p-7";

/// The language a version link names.
fn language_name(page: &str, code: &str) -> &'static str {
    if page == "en" {
        return match code {
            "zh-tw" => "Traditional Chinese",
            "zh" => "Simplified Chinese",
            "ja" => "Japanese",
            _ => "English",
        };
    }
    match code {
        "zh-tw" => "繁體中文",
        "zh" => "简体中文",
        "ja" => "日本語",
        _ => "English",
    }
}

fn prose(id: &str, heading: &str, text: &str, extra: Markup) -> Markup {
    html! {
        section aria-labelledby=(id) class=(PANEL) {
            div aria-hidden="true" class="instrument-grid pointer-events-none absolute inset-0" {}
            div class="relative" {
                h2 id=(id) class="text-2xl font-black tracking-tight" { (heading) }
                p class="mt-3 whitespace-pre-line leading-relaxed" { (text) }
                (extra)
            }
        }
    }
}

/// The context chips, in this language; nothing unless the contexts differ.
fn contexts(copy: &Detail, value: &serde_json::Value) -> Markup {
    let rows = appendix::signals(value, false);
    html! {
        @if !rows.is_empty() {
            div class="mt-5 border-t border-border pt-4" {
                h3 class="text-sm font-bold" { (copy.context) }
                dl class="mt-3 grid gap-2 sm:grid-cols-2" {
                    @for (key, _, level) in &rows {
                        div class="flex items-center justify-between gap-3 rounded-xl bg-surface-2 px-3 py-2 text-sm" data-context-signal=(key) {
                            dt { (copy.contexts.get(*key).map_or(*key, String::as_str)) }
                            dd class="font-semibold" { (level.and_then(|level| copy.safety.get(level.token())).map_or("", String::as_str)) }
                        }
                    }
                }
            }
        }
    }
}

/// A text that is not blank.
fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.trim().is_empty())
}

/// What a source is called in this language: namu.wiki by its name here
/// (never "나무위키"), else its title, its publisher or its domain.
fn source_label(code: &str, copy: &Detail, source: &SourceRow, url: &str) -> String {
    let domain = sources::domain(url).unwrap_or_default();
    if domain == "namu.wiki" || domain.ends_with(".namu.wiki") {
        return copy.namu_wiki.clone();
    }
    let audit = &crate::pages::video_audit::AUDIT;
    let video = crate::pages::video_audit::url_id(url);
    let metadata = video.as_deref().and_then(|id| audit.details(id));
    let title = filled(&source.title)
        .filter(|title| metadata.is_none() || !sources::bare_youtube_title(title, &domain));
    let audited_title = metadata.map(|details| details.title.as_str());
    let creator = filled(&source.creator_name);
    if code == "en" {
        // A raw source title may have no English translation. Use its real
        // reviewed publisher or domain, retaining the same source URL.
        let english =
            |value: &&str| !contains_non_english_script(value) && !value.trim().is_empty();
        return title
            .filter(english)
            .or_else(|| audited_title.filter(english))
            .or_else(|| creator.filter(english))
            .map(str::to_owned)
            .or_else(|| {
                (!domain.is_empty() && !contains_non_english_script(&domain)).then_some(domain)
            })
            .unwrap_or_else(|| "Source".to_owned());
    }
    title
        .or(audited_title)
        .or(creator)
        .map_or(domain, str::to_owned)
}

/// Non-empty `{situation, text}` entries from a translation's `usage_examples`.
fn example_items(value: &serde_json::Value) -> Vec<(&str, &str)> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let obj = item.as_object()?;
            let situation = obj.get("situation")?.as_str()?.trim();
            let text = obj.get("text")?.as_str()?.trim();
            (!situation.is_empty() && !text.is_empty()).then_some((situation, text))
        })
        .collect()
}

fn examples_section(copy: &Detail, examples: &[(&str, &str)]) -> Markup {
    html! {
        @if !examples.is_empty() {
            section aria-labelledby="meme-examples" class=(PANEL) data-edition-examples {
                div aria-hidden="true" class="instrument-grid pointer-events-none absolute inset-0" {}
                div class="relative" {
                    h2 id="meme-examples" class="text-2xl font-black tracking-tight" { (copy.examples) }
                    ul class="mt-4 space-y-3" {
                        @for (situation, text) in examples {
                            li class="rounded-xl border border-border/80 bg-surface-2/60 p-4" {
                                span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-foreground" {
                                    span aria-hidden="true" class="size-1.5 rounded-full bg-accent" {}
                                    (situation)
                                }
                                p class="mt-2.5 leading-relaxed" { (text) }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn source_list(code: &str, copy: &Detail, links: &[(&str, &SourceRow)]) -> Markup {
    html! {
        section aria-labelledby="meme-sources" class="rounded-2xl border border-border bg-surface-2 p-5" {
            h2 id="meme-sources" class="text-lg font-bold" { (copy.sources) }
            ol class="mt-3 space-y-2" {
                @for (index, (url, source)) in links.iter().enumerate() {
                    li class="flex gap-3 text-sm" {
                        span aria-hidden="true" class="stat-mono shrink-0 pt-3 text-xs text-muted" { (format!("{:02}", index + 1)) }
                        a href=(url) target="_blank" rel="noopener noreferrer" class="inline-flex min-h-11 items-center gap-1 font-semibold underline decoration-border underline-offset-4 [overflow-wrap:anywhere] hover:text-accent" {
                            (source_label(code, copy, source, url))
                            span aria-hidden="true" { "↗" }
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn article(doc: &EditionDocument<'_>) -> Markup {
    let (code, meme, translation) = (doc.code, doc.meme, doc.translation);
    let copy = edition_copy::detail(code);
    let seo = &home_copy::copy(code).seo;
    let locale = Locale::get(code).expect("an edition is a locale");
    let category = seo
        .categories
        .get(&meme.category)
        .map_or("", String::as_str);
    let date = |value: Option<&str>| {
        value
            .and_then(|text| dates::parse(text).map(|time| (text, time)))
            .map(|(text, time)| (text.to_owned(), dates::edition_date(code, time)))
    };
    let published = date(meme.published_at.as_deref());
    let modified = date(doc.modified);
    let display_title = edition_display_title(code, translation.title(), &meme.title);
    let summary = presentation_prose(code, &meme.short_id, translation.summary());
    let meaning = presentation_prose(code, &meme.short_id, translation.description());
    let aliases = presentation_aliases(code, &translation.aliases);
    let usage_note =
        filled(&translation.usage_note).map(|note| presentation_prose(code, &meme.short_id, note));
    let caution =
        filled(&translation.caution).map(|note| presentation_prose(code, &meme.short_id, note));
    let examples = if meme.safety_level == "red" {
        Vec::new()
    } else {
        example_items(&translation.usage_examples)
            .into_iter()
            .map(|(situation, text)| {
                (
                    presentation_prose(code, &meme.short_id, situation),
                    presentation_prose(code, &meme.short_id, text),
                )
            })
            .collect::<Vec<_>>()
    };
    let example_refs: Vec<(&str, &str)> = examples
        .iter()
        .map(|(situation, text)| (situation.as_ref(), text.as_ref()))
        .collect();
    let origin = Some(translation.origin())
        .filter(|origin| !origin.trim().is_empty())
        .filter(|origin| !view::origin_repeats_meaning(origin, translation.description()))
        .map(|origin| presentation_prose(code, &meme.short_id, origin));
    let wording_under_review = doc.english_core_under_review
        || (code == "en"
            && (usage_note.as_deref() == Some(EN_TEXT_REVIEW)
                || caution.as_deref() == Some(EN_TEXT_REVIEW)
                || example_refs.iter().any(|(situation, text)| {
                    *situation == EN_TEXT_REVIEW || *text == EN_TEXT_REVIEW
                })));
    let source_links: Vec<(&str, &SourceRow)> = doc
        .source_links
        .iter()
        .filter_map(|source| Some((source.source_url.as_deref()?, source)))
        .collect();
    html! {
        article lang=(locale.info().lang) dir="ltr" class="mx-auto max-w-3xl px-4 py-8 pb-16 text-foreground" {
            (doc.json_ld)
            nav aria-label="Breadcrumb" class="mb-6 text-sm text-muted" {
                a href=(crate::pages::home::localized(code, "/")) class="inline-flex min-h-11 min-w-11 items-center underline-offset-4 hover:text-foreground hover:underline" { (copy.home) }
                span aria-hidden="true" class="mx-2" { "/" }
                span aria-current="page" { (display_title) }
            }
            header class="border-b border-border pb-8" {
                div class="flex flex-wrap items-center gap-2 text-xs font-bold uppercase tracking-[0.1em]" {
                    span class="rounded-full bg-accent-soft px-3 py-1.5 text-accent" { (category) }
                    span class="rounded-full bg-surface-2 px-3 py-1.5 text-muted" { (copy.safety.get(&meme.safety_level).map_or("", String::as_str)) }
                    @if wording_under_review {
                        span class="rounded-full bg-surface-2 px-3 py-1.5 text-muted" { "English wording under review" }
                    } @else {
                        span class="rounded-full bg-safety-green-bg px-3 py-1.5 text-safety-green" { (copy.reviewed) }
                    }
                }
                div class="meme-detail-title-frame" {
                    h1 class="meme-detail-title-title mt-5 whitespace-normal font-black leading-tight tracking-[-0.03em]" { (display_title) }
                }
                @if code != "en" {
                    div class="mt-4" {
                        p class="text-xs font-semibold uppercase tracking-[0.14em] text-muted" { (copy.original_title) }
                        p lang="ko" dir="ltr" class="mt-1 text-lg font-bold" { (meme.title) }
                    }
                }
                p id="meme-summary" class="mt-6 text-xl font-medium leading-relaxed" { (summary.as_ref()) }
                (view::alias_line(match code {
                    "ja" => "別名",
                    "zh" => "别名",
                    "zh-tw" => "別名",
                    _ => "Also known as",
                }, &aliases))
                p class="mt-4 flex flex-wrap gap-x-4 gap-y-1 text-sm text-muted" {
                    @if let Some(year) = super::sources::definite_year(meme.origin_year, &meme.year_precision) {
                        span { (copy.born.replace("{year}", &year.to_string())) }
                    }
                    @if code == "en" {
                        a href="/en/about#editor" class="underline underline-offset-4" { "Editor · Toris" }
                        a href="/en/editorial" class="underline underline-offset-4" { "Editorial policy" }
                    }
                    @if let Some((text, day)) = &published {
                        span { (copy.published) ": " time datetime=(text) { (day) } }
                    }
                    @if let Some((text, day)) = &modified {
                        span { (copy.updated) ": " time datetime=(text) { (day) } }
                    }
                }
            }
            nav aria-label=(copy.language) class="border-b border-border py-5" {
                p class="mb-2 text-xs font-bold uppercase tracking-[0.12em] text-muted" { (copy.language) }
                ul class="flex flex-wrap gap-2" {
                    li {
                        a href=(meme.path()) hreflang="ko" lang=(if code == "en" { "en" } else { "ko" }) class="inline-flex min-h-11 items-center rounded-full border border-border px-3 text-sm font-semibold hover:border-accent" { (copy.korean) }
                    }
                    @for version in &doc.versions {
                        li {
                            a href=(version.path) hreflang=(version.hreflang) aria-current=[(version.code == code).then_some("page")] class="inline-flex min-h-11 items-center rounded-full border border-border px-3 text-sm font-semibold hover:border-accent aria-[current=page]:border-accent aria-[current=page]:bg-accent-soft aria-[current=page]:text-accent" { (language_name(code, version.code)) }
                        }
                    }
                }
            }
            div class="mt-6 flex flex-wrap items-start gap-2" {
                div class="min-w-[10rem] flex-1" { (view::save_button(&meme.id, locale)) }
                (view::share_button(&doc.canonical, display_title, &copy.share, Some((&seo.site_name, &copy.share_copied_status))))
                (export::button(&meme.short_id, locale))
            }
            div class="mt-8 space-y-6" {
                (doc.scene)
                @if !translation.description().is_empty() {
                    (prose("meme-description", &copy.description, meaning.as_ref(), html! {}))
                }
                @if let Some(origin) = origin {
                    (prose("meme-origin", &copy.origin, origin.as_ref(), html! {}))
                }
                @if let Some(note) = usage_note {
                    (prose("meme-usage", &copy.usage, note.as_ref(), contexts(copy, &meme.usage_context)))
                }
                (examples_section(copy, &example_refs))
                @if let Some(caution) = caution {
                    section aria-labelledby="meme-caution" class="rounded-2xl border border-safety-yellow bg-safety-yellow-bg p-5 text-safety-yellow sm:p-7" {
                        h2 id="meme-caution" class="text-xl font-black" { (copy.caution) }
                        p class="mt-2 whitespace-pre-line leading-relaxed" { (caution.as_ref()) }
                    }
                }
                (doc.passport)
                @if !source_links.is_empty() {
                    (source_list(code, copy, &source_links))
                }
                @if code == "en" {
                    aside aria-label="Editorial corrections" class="rounded-2xl border border-border bg-surface p-4" {
                        p class="text-sm leading-relaxed text-muted" {
                            "Spotted an inaccurate translation or broken source? Share the page link and a public source."
                        }
                        div class="context-links" {
                            a href="/en/contact#correction" { "Suggest a correction" }
                        }
                    }
                    div class="context-links" {
                        a href="/en/guides" { "Read English K-meme guides →" }
                        a href="/en/explore" { "Explore more translated memes →" }
                    }
                }
                (doc.related)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_items_skip_blank_entries() {
        let value = serde_json::json!([
            {"situation": " Texting a friend ", "text": " Ohiryeo joa! "},
            {"situation": " ", "text": "Ignored"},
            {"situation": "Missing text"},
        ]);
        assert_eq!(
            example_items(&value),
            vec![("Texting a friend", "Ohiryeo joa!")]
        );
        let rendered =
            examples_section(edition_copy::detail("en"), &example_items(&value)).into_string();
        assert!(rendered.contains("In a conversation"));
        assert!(rendered.contains("Ohiryeo joa!"));
        assert!(
            examples_section(edition_copy::detail("en"), &[])
                .into_string()
                .is_empty()
        );
    }

    #[test]
    fn english_source_label_prefers_known_creator_or_domain_over_raw_korean_title() {
        let korean = SourceRow {
            title: Some("무대를 뒤집어 놓으셨다".to_owned()),
            creator_name: Some("MBCentertainment".to_owned()),
            ..SourceRow::default()
        };
        let copy = edition_copy::detail("en");
        assert_eq!(
            source_label("en", copy, &korean, "https://example.org/original"),
            "MBCentertainment"
        );
        let without_creator = SourceRow {
            creator_name: Some("한국 방송".to_owned()),
            ..korean
        };
        assert_eq!(
            source_label("en", copy, &without_creator, "https://example.org/original"),
            "example.org"
        );
        let links = [("https://example.org/original", &without_creator)];
        let body = source_list("en", copy, &links).into_string();
        assert!(body.contains("https://example.org/original"));
        assert!(!contains_non_english_script(&body));
    }

    #[test]
    fn a_source_is_named_in_the_page_language() {
        let wiki = SourceRow {
            title: Some("나무위키 - 문서".to_owned()),
            creator_name: Some("나무위키".to_owned()),
            ..SourceRow::default()
        };
        for code in ["en", "ja", "zh", "zh-tw"] {
            let label = source_label(
                code,
                edition_copy::detail(code),
                &wiki,
                "https://namu.wiki/w/x",
            );
            assert!(!label.contains("나무위키"), "{code}: {label}");
        }
        let web = SourceRow {
            platform: Some("Web".to_owned()),
            ..SourceRow::default()
        };
        assert_eq!(
            source_label(
                "en",
                edition_copy::detail("en"),
                &web,
                "https://www.news.example.org/a"
            ),
            "news.example.org"
        );
    }
}
