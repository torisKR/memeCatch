//! English pillar guides hub (`/en/guides`) and article pages (`/en/guides/{slug}`).
//! Conversations are original editorial examples, not quotations. Meme links
//! resolve dynamically against live reviewed English translations so dead links
//! are never emitted.

use std::collections::HashMap;
use std::sync::LazyLock;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;
use sqlx::Row;
use unicode_normalization::UnicodeNormalization;

use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::document::{self, Head, ShareImage, Site};
use crate::pages::home::localized;
use crate::pages::{content_depth, html_in, i18n::Locale, json_ld, path_and_query};
use crate::routes::public::{js, js_date, labels::meme_path};

pub const INDEX_PATH: &str = "/en/guides";
pub const TEXTING_PATH: &str = "/en/guides/korean-texting";
pub const LIST_REVISED_ON: &str = "2026-12-30";
pub const DATE: &str = "2026-12-30";
const LIST_TITLE: &str = "Korean Meme & Slang Guides in English";
const LIST_DESCRIPTION: &str = "Read English guides to K-pop memes, K-drama quotes, everyday Korean slang, and Korean texting shorthand, complete with bilingual examples and sources.";
const LINK: &str = "text-accent-text underline underline-offset-4";

#[derive(Deserialize)]
pub struct EnGuide {
    pub slug: String,
    pub topic: String,
    pub title: String,
    pub description: String,
    pub updated: String,
    #[serde(default)]
    pub english_only_examples: bool,
    pub intro: String,
    pub sections: Vec<Section>,
    pub sources: Vec<Source>,
}

#[derive(Deserialize)]
pub struct Section {
    pub heading: String,
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub exchanges: Vec<Exchange>,
    #[serde(default)]
    pub terms: Vec<String>,
    #[serde(default)]
    search_answers: Vec<SearchAnswer>,
    #[serde(default)]
    pub meme_links: Vec<MemeLink>,
}

/// Concise English lookup copy for an explicit subset of a section's existing terms.
/// Original spellings remain search-only, never interpolated into the rendered answer.
#[derive(Deserialize)]
struct SearchAnswer {
    terms: Vec<String>,
    text: String,
}

#[derive(Deserialize)]
pub struct Exchange {
    pub title: String,
    pub line: String,
    pub meaning: String,
    pub reply: String,
    pub gloss: String,
    pub note: String,
}

#[derive(Deserialize)]
pub struct MemeLink {
    pub short_id: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct Source {
    pub title: String,
    pub publisher: String,
    pub url: String,
}

static EN_GUIDES: LazyLock<Vec<EnGuide>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/editorial/en-guides.json"))
        .expect("data/editorial/en-guides.json parses")
});

pub fn guides() -> &'static [EnGuide] {
    &EN_GUIDES
}

pub fn slugs() -> impl Iterator<Item = &'static str> {
    EN_GUIDES.iter().map(|guide| guide.slug.as_str())
}

pub fn revised_on(slug: &str) -> Option<&'static str> {
    EN_GUIDES
        .iter()
        .find(|guide| guide.slug == slug)
        .map(|guide| guide.updated.as_str())
}

fn search_key(value: &str) -> String {
    value
        .nfkc()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Match only explicit editor-supplied guide terms (English, romanized, or Hangul).
pub(crate) fn answer(query: &str) -> Option<Markup> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 {
        return None;
    }
    let key = search_key(trimmed);
    let term = key.strip_suffix("meaning").unwrap_or(&key);
    if term.is_empty() {
        return None;
    }
    EN_GUIDES.iter().find_map(|guide| {
        let (index, section) = guide
            .sections
            .iter()
            .enumerate()
            .find(|(_, section)| section.terms.iter().any(|t| search_key(t) == term))?;
        let intro = section.paragraphs.first()?;
        let intro = section
            .search_answers
            .iter()
            .find(|answer| answer.terms.iter().any(|t| search_key(t) == term))
            .map_or(intro.as_str(), |answer| answer.text.as_str());
        Some(html! {
            section class="mt-7 rounded-2xl border border-border bg-surface p-5" aria-labelledby="en-guide-answer" data-en-guide-answer {
                p class="text-xs font-bold uppercase tracking-[0.12em] text-muted" { (guide.topic) " guide" }
                h2 class="mt-1 text-lg font-bold" id="en-guide-answer" { (section.heading) }
                p class="mt-2 leading-relaxed" { (intro) }
                div class="context-links mt-3" {
                    a href=(format!("/en/guides/{}#guide-part-{}", guide.slug, index + 1)) {
                        "Read examples & sources in the guide →"
                    }
                }
            }
        })
    })
}

fn display_date(iso: &str) -> String {
    let Some(parts) = iso.split('-').collect::<Vec<_>>().try_into().ok() else {
        return iso.to_owned();
    };
    let [year, month, day]: [&str; 3] = parts;
    let month_name = match month {
        "01" => "January",
        "02" => "February",
        "03" => "March",
        "04" => "April",
        "05" => "May",
        "06" => "June",
        "07" => "July",
        "08" => "August",
        "09" => "September",
        "10" => "October",
        "11" => "November",
        "12" => "December",
        _ => return iso.to_owned(),
    };
    let day = day.trim_start_matches('0');
    format!("{month_name} {day}, {year}")
}

/// Resolve live reviewed English meme paths for the given `short_id`s in one query.
async fn resolve_english_links(db: &Db, short_ids: &[String]) -> HashMap<String, String> {
    if short_ids.is_empty() {
        return HashMap::new();
    }
    let ids = short_ids.to_vec();
    let sql = "\
        select m.short_id, m.slug, to_json(m.updated_at) #>> '{}' as meme_updated_at, \
               t.localized_slug, t.title, t.summary, t.description, t.origin, \
               t.usage_note, t.caution, t.usage_examples::text as usage_examples, \
               to_json(t.source_updated_at) #>> '{}' as source_updated_at \
          from public.memes m \
          join public.meme_translations t on t.meme_id = m.id and t.locale = 'en' \
         where m.short_id = any($1::text[]) \
           and m.moderation_status in ('approved', 'limited') \
           and t.status = 'reviewed'";
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move { sqlx::query(sql).bind(ids).fetch_all(tx).await })
        })
        .await;
    let Ok(rows) = rows else {
        return HashMap::new();
    };
    let mut map = HashMap::new();
    for row in rows {
        let Ok(short_id) = row.try_get::<String, _>("short_id") else {
            continue;
        };
        let Ok(ko_slug) = row.try_get::<String, _>("slug") else {
            continue;
        };
        let meme_updated: Option<String> = row.try_get("meme_updated_at").ok().flatten();
        let source_updated: Option<String> = row.try_get("source_updated_at").ok().flatten();
        let synced = meme_updated
            .as_deref()
            .and_then(js_date::parse_ms)
            .is_some_and(|ms| source_updated.as_deref().and_then(js_date::parse_ms) == Some(ms));
        if !synced {
            continue;
        }
        let title: String = row.try_get("title").unwrap_or_default();
        let summary: String = row.try_get("summary").unwrap_or_default();
        let description: String = row.try_get("description").unwrap_or_default();
        let origin: String = row.try_get("origin").unwrap_or_default();
        if [&title, &summary, &description, &origin]
            .iter()
            .any(|s| js::trim(s).is_empty())
        {
            continue;
        }
        let usage_note: Option<String> = row.try_get("usage_note").ok().flatten();
        let caution: Option<String> = row.try_get("caution").ok().flatten();
        let examples_raw: Option<String> = row.try_get("usage_examples").ok().flatten();
        let usage_examples = examples_raw
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(serde_json::Value::Null);
        let prose = content_depth::localized_prose_chars(&content_depth::LocalizedText {
            description: &description,
            origin: &origin,
            usage_note: usage_note.as_deref(),
            caution: caution.as_deref(),
            usage_examples: &usage_examples,
        });
        if prose < content_depth::MIN_PROSE_CHARS_INDEX {
            continue;
        }
        let localized_slug: Option<String> = row.try_get("localized_slug").ok().flatten();
        let slug = localized_slug
            .as_deref()
            .map(js::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&ko_slug);
        map.insert(
            short_id.clone(),
            localized("en", &meme_path(&short_id, slug)),
        );
    }
    map
}

pub async fn list(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let locale = Locale::get("en").expect("en locale");
    let head = Head {
        title: LIST_TITLE.to_owned(),
        description: Some(LIST_DESCRIPTION.to_owned()),
        canonical: Some(INDEX_PATH.to_owned()),
        languages: vec![
            ("ko".to_owned(), "/guides".to_owned()),
            ("en".to_owned(), INDEX_PATH.to_owned()),
            ("x-default".to_owned(), INDEX_PATH.to_owned()),
        ],
        edition: Some("en"),
        image: Some(ShareImage::edition_default(site, "en")),
        ads: None,
        ..Head::default()
    };
    let links: Vec<(String, String)> = EN_GUIDES
        .iter()
        .map(|guide| (guide.title.clone(), format!("/en/guides/{}", guide.slug)))
        .collect();
    let main = html! {
        main lang="en" dir="ltr" class="mx-auto w-full max-w-site px-4 pb-16 pt-10 text-foreground" {
            (json_ld::collection_page(site, LIST_TITLE, Some(LIST_DESCRIPTION), INDEX_PATH, links.len(), 0, &links))
            div class="max-w-3xl" {
                a href="/" class=(LINK) { "MemeCatch" }
                h1 class="page-title mt-2" { (LIST_TITLE) }
                p class="page-lede" { (LIST_DESCRIPTION) }
                p class="mt-2 text-sm text-muted" {
                    "Updated " time datetime=(LIST_REVISED_ON) { (display_date(LIST_REVISED_ON)) }
                }
                ul class="mt-10 grid gap-6 sm:grid-cols-2" {
                    @for guide in EN_GUIDES.iter() {
                        li class="rounded-2xl border border-border bg-surface p-5" {
                            p class="text-xs font-bold uppercase tracking-[0.12em] text-accent-text" { (guide.topic) }
                            h2 class="mt-2 text-xl font-bold leading-snug" {
                                a class="underline decoration-transparent underline-offset-4 hover:decoration-current" href=(format!("/en/guides/{}", guide.slug)) {
                                    (guide.title)
                                }
                            }
                            p class="mt-2 text-sm leading-relaxed text-muted" { (guide.description) }
                            div class="context-links mt-3" {
                                a href=(format!("/en/guides/{}", guide.slug)) { "Read guide →" }
                            }
                        }
                    }
                }
                div class="context-links mt-10" {
                    a href="/en/explore" { "Explore translated memes" }
                    a href="/en/editorial" { "Editorial policy" }
                    a href="/en/about#editor" { "About the editor" }
                    (korean_guides_link())
                }
            }
        }
    };
    html_in(
        StatusCode::OK,
        "public, max-age=0, s-maxage=300",
        "en",
        document::page_in(site, &head, path_and_query(&request), main, locale),
    )
}

/// The label matches the current UI, while hreflang identifies its
/// deliberate language destination.
fn korean_guides_link() -> Markup {
    html! { a href="/guides" hreflang="ko" { "Korean-language guides" } }
}

fn missing_guide(site: &Site, target: &str) -> Response {
    let locale = Locale::get("en").expect("en locale");
    let head = Head {
        title: "English guide not found".to_owned(),
        title_absolute: true,
        robots: Some("noindex, follow"),
        edition: Some("en"),
        ads: None,
        ..Head::default()
    };
    let main = html! {
        main lang="en" dir="ltr" class="mx-auto w-full max-w-3xl px-4 pb-16 pt-10 text-foreground" {
            h1 class="page-title" { "English guide not found" }
            p class="page-lede" { "This guide may have moved or may not be available." }
            div class="context-links mt-6" {
                a href=(INDEX_PATH) { "All English guides" }
                a href="/en/explore" { "Explore translated memes" }
                (korean_guides_link())
            }
        }
    };
    html_in(
        StatusCode::NOT_FOUND,
        "private, no-store",
        "en",
        document::page_in(site, &head, target, main, locale),
    )
}

fn exchange_markup(exchange: &Exchange, english_only: bool) -> Markup {
    html! {
        div class="mt-6 border-t border-border pt-5" {
            h3 class="text-lg font-bold" { (exchange.title) }
            dl class="context-practice" {
                @if english_only {
                    dt class="font-semibold" { "Message" }
                    dd { (exchange.meaning) }
                    dt class="mt-3 font-semibold" { "Reply" }
                    dd { (exchange.gloss) }
                } @else {
                    dt lang="ko" class="font-semibold" { (exchange.line) }
                    dd { (exchange.meaning) }
                    dt lang="ko" class="mt-3 font-semibold" { (exchange.reply) }
                    dd { (exchange.gloss) }
                }
            }
            p class="mt-3 leading-relaxed" { (exchange.note) }
        }
    }
}

fn guide_section_id(index: usize) -> String {
    format!("guide-part-{}", index + 1)
}

/// Direct, descriptive fragment links let readers jump to a relevant answer
/// without reloading or searching for a word again.
fn guide_contents(guide: &EnGuide) -> Markup {
    html! {
        @if guide.sections.len() > 1 {
            nav aria-label="On this page" class="mt-6 rounded-2xl border border-border bg-surface p-5" {
                p class="font-bold" { "On this page" }
                ol class="mt-3 list-decimal space-y-2 pl-5" {
                    @for (index, section) in guide.sections.iter().enumerate() {
                        li { a class=(LINK) href=(format!("#{}", guide_section_id(index))) { (section.heading) } }
                    }
                }
            }
        }
    }
}

fn related_guides(current: &EnGuide) -> Markup {
    html! {
        nav aria-labelledby="related-english-guides" class="mt-10" {
            h2 id="related-english-guides" class="text-xl font-bold" { "More Korean meme & slang guides" }
            ul class="mt-3 list-disc space-y-2 pl-5" {
                @for guide in EN_GUIDES.iter().filter(|guide| guide.slug != current.slug) {
                    li { a class=(LINK) href=(format!("{INDEX_PATH}/{}", guide.slug)) { (guide.title) } }
                }
            }
        }
    }
}

pub async fn article(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let Some(guide) = EN_GUIDES.iter().find(|guide| guide.slug == slug) else {
        return missing_guide(&state.pages.site, path_and_query(&request));
    };
    let path = format!("/en/guides/{}", guide.slug);
    let site = &state.pages.site;
    let locale = Locale::get("en").expect("en locale");
    let needed: Vec<String> = guide
        .sections
        .iter()
        .flat_map(|section| section.meme_links.iter().map(|link| link.short_id.clone()))
        .collect();
    let live_links = resolve_english_links(&state.db, &needed).await;
    let head = Head {
        title: guide.title.clone(),
        description: Some(guide.description.clone()),
        canonical: Some(path.clone()),
        edition: Some("en"),
        article: true,
        image: Some(ShareImage::edition_default(site, "en")),
        ads: None,
        ..Head::default()
    };
    let main = html! {
        main lang="en" dir="ltr" class="mx-auto w-full max-w-3xl px-4 pb-16 pt-10 text-foreground" {
            article {
                nav aria-label="Breadcrumb" class="text-sm text-muted" {
                    a href="/" class=(LINK) { "MemeCatch" }
                    span aria-hidden="true" class="mx-2" { "/" }
                    a href=(INDEX_PATH) class=(LINK) { "Guides" }
                }
                h1 class="page-title mt-2" { (guide.title) }
                p class="mt-3 text-sm text-muted" {
                    "By MemeCatch · "
                    time datetime=(guide.updated) { (display_date(&guide.updated)) }
                }
                (json_ld::article(site, &path, &guide.title, Some(&guide.updated), Some(&guide.updated)))
                p class="page-lede" { (guide.intro) }
                (guide_contents(guide))
                @for (index, section) in guide.sections.iter().enumerate() {
                    section class="mt-8" {
                        h2 id=(guide_section_id(index)) class="text-xl font-bold" { (section.heading) }
                        @for paragraph in &section.paragraphs {
                            p class="mt-3 leading-relaxed" { (paragraph) }
                        }
                        @for exchange in &section.exchanges {
                            (exchange_markup(exchange, guide.english_only_examples))
                        }
                        @let resolved: Vec<(&str, &str)> = section
                            .meme_links
                            .iter()
                            .filter_map(|link| {
                                Some((live_links.get(&link.short_id)?.as_str(), link.label.as_str()))
                            })
                            .collect();
                        @if !resolved.is_empty() {
                            ul class="mt-4 list-disc space-y-1.5 pl-5" {
                                @for (href, label) in resolved {
                                    li {
                                        a class=(LINK) href=(href) { (label) }
                                    }
                                }
                            }
                        }
                    }
                }
                h2 class="mt-10 text-xl font-bold" { "Sources and editing" }
                @if !guide.sources.is_empty() {
                    ul class="mt-3 list-disc space-y-1.5 pl-5 leading-relaxed" {
                        @for source in &guide.sources {
                            li {
                                a class=(LINK) href=(source.url) target="_blank" rel="noopener noreferrer" { (source.title) }
                                " "
                                span class="text-muted" { "— " (source.publisher) }
                            }
                        }
                    }
                }
                p class="mt-4 leading-relaxed text-muted" {
                    "The sample chats and suggested replies were written for this guide with AI assistance and reviewed against the linked public references."
                }
                (related_guides(guide))
                div class="context-links mt-4" {
                    a href=(INDEX_PATH) { "All English guides" }
                    @if guide.english_only_examples {
                        (korean_guides_link())
                    }
                    a href="/en/explore" { "Explore Korean memes" }
                    a href="/en/editorial" { "Editorial policy" }
                    a href="/en/about#editor" { "About the editor" }
                    a href="/en/contact" { "Suggest a correction" }
                }
            }
        }
    };
    html_in(
        StatusCode::OK,
        "public, max-age=0, s-maxage=300",
        "en",
        document::page_in(site, &head, path_and_query(&request), main, locale),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn korean_guides_link_is_an_explicit_english_label() {
        let body = korean_guides_link().into_string();
        assert_eq!(
            body,
            r#"<a href="/guides" hreflang="ko">Korean-language guides</a>"#
        );
    }

    fn contains_hangul(value: &str) -> bool {
        value.chars().any(|c| {
            matches!(c,
                '\u{1100}'..='\u{11ff}' |
                '\u{3130}'..='\u{318f}' |
                '\u{a960}'..='\u{a97f}' |
                '\u{ac00}'..='\u{d7ff}' |
                '\u{ffa0}'..='\u{ffdc}'
            )
        })
    }

    #[test]
    fn texting_english_guide_displays_english_and_keeps_original_aliases() {
        let guide = guides()
            .iter()
            .find(|guide| guide.slug == "korean-texting")
            .unwrap();
        assert!(guide.english_only_examples);
        for copy in [&guide.title, &guide.description, &guide.intro, &guide.topic] {
            assert!(!contains_hangul(copy));
        }
        for source in &guide.sources {
            assert!(!contains_hangul(&source.title));
            assert!(!contains_hangul(&source.publisher));
        }
        let mut example_count = 0;
        for section in &guide.sections {
            assert!(!contains_hangul(&section.heading));
            for paragraph in &section.paragraphs {
                assert!(!contains_hangul(paragraph));
            }
            for link in &section.meme_links {
                assert!(!contains_hangul(&link.label));
            }
            for example in &section.exchanges {
                assert!(contains_hangul(&example.line));
                assert!(contains_hangul(&example.reply));
                let english = exchange_markup(example, true).into_string();
                assert!(!contains_hangul(&english));
                assert!(english.contains(">Message<"));
                assert!(english.contains(">Reply<"));
                assert!(!english.contains("lang=\"ko\""));
                let original = exchange_markup(example, false).into_string();
                assert!(contains_hangul(&original));
                assert!(original.contains("lang=\"ko\""));
                example_count += 1;
            }
        }
        assert_eq!(example_count, 5);
        for alias in [
            "ㅋㅋ",
            "ㅎㅎ",
            "ㅋㅋㅋ",
            "ㅎㅎㅎ",
            "kkk",
            "kekeke",
            "korean laughter",
            "korean texting",
            "ㅠㅠ",
            "ㅜㅜ",
            "ㅇㅇ",
            "ㄱㅅ",
            "ㅈㅅ",
            "ㄴㅇㄱ",
            "korean chat slang",
            "yu yu",
        ] {
            let answer = answer(alias).unwrap().into_string();
            assert!(answer.contains("korean-texting"));
            assert!(!contains_hangul(&answer));
        }
    }

    #[test]
    fn texting_search_distinguishes_the_two_laughs_without_echoing_the_query() {
        let guide = EN_GUIDES
            .iter()
            .find(|g| g.slug == "korean-texting")
            .unwrap();
        let section = &guide.sections[0];
        let target = r#"href="/en/guides/korean-texting#guide-part-1""#;
        let first = answer("ㅋㅋ").unwrap().into_string();
        let second = answer("ㅎㅎ").unwrap().into_string();
        assert_ne!(first, second);
        assert!(first.contains("keu-keu"));
        assert!(first.contains("casual lol"));
        assert!(!first.contains("ha-ha"));
        assert!(second.contains("ha-ha"));
        assert!(second.contains("gentler chuckle or smile"));
        assert!(!second.contains("keu-keu"));

        for (aliases, expected) in [(["ㅋㅋ", "ㅋㅋㅋ"], &first), (["ㅎㅎ", "ㅎㅎㅎ"], &second)]
        {
            for alias in aliases {
                for query in [alias.to_owned(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    assert_eq!(&rendered, expected);
                    assert!(rendered.contains(target));
                    assert!(!contains_hangul(&rendered));
                }
            }
        }
        for term in ["kkk", "kekeke", "korean laughter", "korean texting"] {
            let general = answer(term).unwrap().into_string();
            assert!(general.contains(&html! { (section.paragraphs[0]) }.into_string()));
            assert!(general.contains(target));
            assert_ne!(general, first);
            assert_ne!(general, second);
        }
        assert!(answer("ㅋㅋㅋㅋ").is_none());
        assert!(answer("ㅎㅎㅎㅎ").is_none());
        assert!(answer("unrelated phrase").is_none());
    }

    #[test]
    fn kpop_english_guide_displays_english_and_keeps_original_source() {
        let guide = guides()
            .iter()
            .find(|guide| guide.slug == "kpop-memes-and-slang")
            .unwrap();
        assert!(guide.english_only_examples);
        for copy in [&guide.title, &guide.description, &guide.intro, &guide.topic] {
            assert!(!contains_hangul(copy));
        }
        for source in &guide.sources {
            assert!(!contains_hangul(&source.title));
            assert!(!contains_hangul(&source.publisher));
        }

        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/editorial/en-guides.json"))
                .unwrap();
        let original = raw
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["slug"].as_str() == Some("kpop-memes-and-slang"))
            .unwrap();
        let old_sources = original["original_copy"]["sources"].as_array().unwrap();
        assert_eq!(old_sources.len(), 4);
        assert_eq!(guide.sources.len(), 11);
        for (source, prior) in guide.sources.iter().zip(old_sources) {
            assert_eq!(source.url, prior["url"].as_str().unwrap());
            assert_eq!(source.publisher, prior["publisher"].as_str().unwrap());
        }

        let mut example_count = 0;
        let mut alias_count = 0;
        let mut link_count = 0;
        for (index, section) in guide.sections.iter().enumerate() {
            assert!(!contains_hangul(&section.heading));
            for paragraph in &section.paragraphs {
                assert!(!contains_hangul(paragraph));
            }
            for link in &section.meme_links {
                assert!(!contains_hangul(&link.label));
                link_count += 1;
            }
            for example in &section.exchanges {
                assert!(contains_hangul(&example.line));
                assert!(contains_hangul(&example.reply));
                let english = exchange_markup(example, true).into_string();
                assert!(!contains_hangul(&english));
                assert!(english.contains(">Message<"));
                assert!(english.contains(">Reply<"));
                assert!(english.contains(&html! { (example.meaning) }.into_string()));
                assert!(english.contains(&html! { (example.gloss) }.into_string()));
                assert!(!english.contains("lang=\"ko\""));
                let original = exchange_markup(example, false).into_string();
                assert!(contains_hangul(&original));
                assert!(original.contains("lang=\"ko\""));
                example_count += 1;
            }
            for alias in &section.terms {
                for query in [alias.clone(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    let target = format!(
                        r#"href="/en/guides/kpop-memes-and-slang#guide-part-{}""#,
                        index + 1
                    );
                    assert!(rendered.contains(&target), "{query}");
                    assert!(!contains_hangul(&rendered));
                }
                alias_count += 1;
            }
        }
        assert_eq!(example_count, 2);
        assert_eq!(link_count, 8);
        assert_eq!(alias_count, 25);
    }

    #[test]
    fn kpop_search_answers_explain_the_matching_reference() {
        let cases: &[(&[&str], &str)] = &[
            (
                &["wonyoungism", "lucky vicky", "럭키비키", "원영적 사고"],
                "Lucky Vicky",
            ),
            (&["외모 췍"], "Visual Check"),
            (&["꽃길만 걷자"], "warm wish"),
            (&["kpop memes", "k-pop slang"], "fandom vocabulary"),
            (&["hype boy"], "NewJeans"),
            (&["shy shy shy", "샤샤샤"], "Sana"),
            (&["gangnam style"], "PSY"),
            (
                &["you’re under arrest", "arrest you challenge", "체포하겠어"],
                "former criminal profiler",
            ),
            (&["kpop dance challenge"], "short videos"),
            (&["ipdeok", "입덕"], "Ipdeok means"),
            (&["taldeok", "탈덕"], "Taldeok means"),
            (&["choeae", "최애"], "Choeae means"),
            (&["bonjin", "본진"], "Bonjin means"),
            (&["kpop fandom slang"], "K-pop fandom words"),
        ];
        for &(aliases, expected) in cases {
            for &alias in aliases {
                for query in [alias.to_string(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    assert!(rendered.contains(expected), "{query}: {expected}");
                    assert!(!contains_hangul(&rendered));
                }
            }
        }
        assert!(
            !answer("외모 췍")
                .unwrap()
                .into_string()
                .contains("Lucky Vicky")
        );
        assert!(
            !answer("꽃길만 걷자")
                .unwrap()
                .into_string()
                .contains("Lucky Vicky")
        );
        assert!(!answer("최애").unwrap().into_string().contains("Ipdeok"));
        assert!(!answer("본진").unwrap().into_string().contains("Ipdeok"));
    }

    #[test]
    fn kdrama_english_guide_displays_english_and_keeps_original_source() {
        let guide = guides()
            .iter()
            .find(|guide| guide.slug == "kdrama-memes-and-quotes")
            .unwrap();
        assert!(guide.english_only_examples);
        for copy in [&guide.title, &guide.description, &guide.intro, &guide.topic] {
            assert!(!contains_hangul(copy));
        }
        for source in &guide.sources {
            assert!(!contains_hangul(&source.title));
            assert!(!contains_hangul(&source.publisher));
        }
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/editorial/en-guides.json"))
                .unwrap();
        let original = raw
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["slug"].as_str() == Some("kdrama-memes-and-quotes"))
            .unwrap();
        let old_sources = original["original_copy"]["sources"].as_array().unwrap();
        assert_eq!(old_sources.len(), 4);
        // This count/order is for the proposed retain-all-original-links branch;
        // if an editor instead retires two unavailable links to the audit,
        // revise this assertion to the approved exact list and count.
        assert_eq!(guide.sources.len(), 15);
        for (source, prior) in guide.sources.iter().zip(old_sources) {
            assert_eq!(source.url, prior["url"].as_str().unwrap());
            assert_eq!(source.publisher, prior["publisher"].as_str().unwrap());
        }
        let mut examples = 0;
        let mut aliases = 0;
        let mut links = 0;
        for (index, section) in guide.sections.iter().enumerate() {
            assert!(!contains_hangul(&section.heading));
            for paragraph in &section.paragraphs {
                assert!(!contains_hangul(paragraph));
            }
            for link in &section.meme_links {
                assert!(!contains_hangul(&link.label));
                links += 1;
            }
            for example in &section.exchanges {
                assert!(contains_hangul(&example.line));
                assert!(contains_hangul(&example.reply));
                let english = exchange_markup(example, true).into_string();
                assert!(!contains_hangul(&english));
                assert!(english.contains(">Message<"));
                assert!(english.contains(">Reply<"));
                assert!(english.contains(&html! { (example.meaning) }.into_string()));
                assert!(english.contains(&html! { (example.gloss) }.into_string()));
                assert!(!english.contains("lang=\"ko\""));
                let original = exchange_markup(example, false).into_string();
                assert!(contains_hangul(&original));
                assert!(original.contains("lang=\"ko\""));
                examples += 1;
            }
            for alias in &section.terms {
                for query in [alias.clone(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    let target = format!(
                        r#"href="/en/guides/kdrama-memes-and-quotes#guide-part-{}""#,
                        index + 1
                    );
                    assert!(rendered.contains(&target), "{query}");
                    assert!(!contains_hangul(&rendered));
                }
                aliases += 1;
            }
        }
        assert_eq!(examples, 2);
        assert_eq!(links, 9);
        assert_eq!(aliases, 18);
    }

    #[test]
    fn kdrama_search_answers_explain_the_matching_reference() {
        let cases: &[(&[&str], &str)] = &[
            (&["goblin quote", "날이 좋아서"], "Goblin is associated"),
            (&["yeonjin", "연진아"], "The Glory"),
            (&["추앙해요"], "My Liberation Notes"),
            (&["합시다 러브"], "Mr. Sunshine"),
            (&["kdrama memes", "k-drama quotes"], "dramatic references"),
            (&["sseoaengnim", "쓰앵님", "sky castle"], "teacher address"),
            (
                &["폭싹 속았수다", "when life gives you tangerines"],
                "Jeju expression",
            ),
            (&["kimchi slap", "김치 싸대기"], "Everybody Say Kimchi"),
            (&["secret garden sit up"], "Secret Garden"),
            (&["홍시 맛이 나서", "dae jang geum"], "Jewel in the Palace"),
        ];
        for &(group, expected) in cases {
            for &alias in group {
                for query in [alias.to_string(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    assert!(rendered.contains(expected), "{query}: {expected}");
                    assert!(!contains_hangul(&rendered));
                }
            }
        }
        for alias in ["yeonjin", "연진아", "추앙해요", "합시다 러브"] {
            assert!(
                !answer(alias)
                    .unwrap()
                    .into_string()
                    .contains("Goblin is associated")
            );
        }
        assert!(
            !answer("폭싹 속았수다")
                .unwrap()
                .into_string()
                .contains("Sseoaeng-nim")
        );
        assert!(
            !answer("홍시 맛이 나서")
                .unwrap()
                .into_string()
                .contains("Secret Garden")
        );
    }

    #[test]
    fn everyday_slang_english_guide_displays_english_and_preserves_counterexample() {
        let guide = guides()
            .iter()
            .find(|guide| guide.slug == "korean-slang-essentials")
            .unwrap();
        assert!(guide.english_only_examples);
        for copy in [&guide.title, &guide.description, &guide.intro, &guide.topic] {
            assert!(!contains_hangul(copy));
        }
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/editorial/en-guides.json"))
                .unwrap();
        let original = raw
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["slug"].as_str() == Some("korean-slang-essentials"))
            .unwrap();
        let old_sources = original["original_copy"]["sources"].as_array().unwrap();
        assert_eq!(old_sources.len(), 4);
        assert_eq!(guide.sources.len(), 13);
        for (source, prior) in guide.sources.iter().zip(old_sources) {
            assert_eq!(source.url, prior["url"].as_str().unwrap());
            assert_eq!(source.publisher, prior["publisher"].as_str().unwrap());
        }
        for index in [0, 2] {
            assert!(
                guide.sources[index]
                    .title
                    .contains("link availability unverified")
            );
        }
        for source in &guide.sources {
            assert!(!contains_hangul(&source.title));
            assert!(!contains_hangul(&source.publisher));
        }

        let sample = &guide.sections[0].exchanges[0];
        assert!(sample.title.starts_with("Counterexample:"));
        assert!(sample.note.contains("not a recommended use"));
        assert!(
            sample
                .note
                .contains("not giving an overly analytical reply")
        );
        assert_eq!(
            sample.meaning,
            "I was feeling down so I ordered fried chicken."
        );
        assert_eq!(sample.gloss, "Are you a T? Just enjoy it first!");
        let old_sample = &original["original_copy"]["sections"][0]["exchanges"][0];
        assert_eq!(
            old_sample["title"].as_str(),
            Some("Teasing an overly logical reply")
        );

        let mut examples = 0;
        let mut aliases = 0;
        let mut links = 0;
        for (index, section) in guide.sections.iter().enumerate() {
            assert!(!contains_hangul(&section.heading));
            for paragraph in &section.paragraphs {
                assert!(!contains_hangul(paragraph));
            }
            for link in &section.meme_links {
                assert!(!contains_hangul(&link.label));
                links += 1;
            }
            for example in &section.exchanges {
                assert!(contains_hangul(&example.line));
                assert!(contains_hangul(&example.reply));
                let english = exchange_markup(example, true).into_string();
                assert!(!contains_hangul(&english));
                assert!(english.contains(">Message<"));
                assert!(english.contains(">Reply<"));
                assert!(english.contains(&html! { (example.meaning) }.into_string()));
                assert!(english.contains(&html! { (example.gloss) }.into_string()));
                assert!(!english.contains("lang=\"ko\""));
                let original = exchange_markup(example, false).into_string();
                assert!(contains_hangul(&original));
                assert!(original.contains("lang=\"ko\""));
                examples += 1;
            }
            for alias in &section.terms {
                for query in [alias.clone(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    let target = format!(
                        r#"href="/en/guides/korean-slang-essentials#guide-part-{}""#,
                        index + 1
                    );
                    assert!(rendered.contains(&target), "{query}");
                    assert!(!contains_hangul(&rendered));
                }
                aliases += 1;
            }
        }
        assert_eq!(examples, 3);
        assert_eq!(links, 10);
        assert_eq!(aliases, 22);
    }

    #[test]
    fn everyday_slang_search_answers_explain_the_matching_expression() {
        let cases: &[(&[&str], &str)] = &[
            (&["neo t ya", "너 t야"], "decision-making preferences"),
            (&["맑눈광"], "surprising intensity"),
            (&["jungkkeokma", "중꺾마"], "refusing to give up"),
            (&["latte is horse", "라떼는 말이야"], "wordplay"),
            (&["ohiryeo joa", "오히려 좋아"], "even better"),
            (&["korean slang"], "food debates"),
            (&["perilla leaf debate", "깻잎 논쟁"], "marinated leaves"),
            (&["bumeok", "부먹"], "pouring sauce"),
            (&["jjikmeok", "찍먹"], "dipping each piece"),
            (&["some", "썸"], "before two people officially"),
            (&["cider", "사이다"], "relieves built-up frustration"),
            (&["muyaho", "무야호"], "playful cheer"),
        ];
        for &(group, expected) in cases {
            for &alias in group {
                for query in [alias.to_string(), format!(" {alias} meaning ")] {
                    let rendered = answer(&query).unwrap().into_string();
                    assert!(rendered.contains(expected), "{query}: {expected}");
                    assert!(!contains_hangul(&rendered));
                }
            }
        }
        assert_ne!(
            answer("bumeok").unwrap().into_string(),
            answer("jjikmeok").unwrap().into_string()
        );
        assert_ne!(
            answer("some").unwrap().into_string(),
            answer("cider").unwrap().into_string()
        );
        assert!(
            !answer("muyaho")
                .unwrap()
                .into_string()
                .contains("Perilla Leaf Debate")
        );
    }

    #[test]
    fn guide_search_answers_are_unique_existing_section_terms() {
        for guide in EN_GUIDES.iter() {
            for section in &guide.sections {
                let mut seen = std::collections::HashSet::new();
                for answer in &section.search_answers {
                    assert!(!answer.terms.is_empty());
                    assert!(!answer.text.trim().is_empty());
                    assert!(!contains_hangul(&answer.text));
                    for alias in &answer.terms {
                        let key = search_key(alias);
                        assert!(!key.is_empty());
                        assert!(section.terms.iter().any(|t| search_key(t) == key));
                        assert!(seen.insert(key), "duplicate lookup answer for {alias}");
                    }
                }
            }
        }
    }

    #[test]
    fn each_english_guide_links_to_its_actual_sections_and_other_guides() {
        for guide in EN_GUIDES.iter() {
            let contents = guide_contents(guide).into_string();
            assert!(contents.contains(r#"aria-label="On this page""#));
            for (index, section) in guide.sections.iter().enumerate() {
                let target = format!(r##"href="#{}""##, guide_section_id(index));
                assert_eq!(contents.matches(&target).count(), 1, "{target}");
                assert!(contents.contains(&html! { (section.heading) }.into_string()));
            }
            assert_eq!(contents.matches("<li>").count(), guide.sections.len());
            let related = related_guides(guide).into_string();
            assert_eq!(related.matches("<li>").count(), EN_GUIDES.len() - 1);
            for sibling in EN_GUIDES.iter() {
                let target = format!(r#"href="{INDEX_PATH}/{}""#, sibling.slug);
                let expected = usize::from(sibling.slug != guide.slug);
                assert_eq!(related.matches(&target).count(), expected, "{target}");
                if expected == 1 {
                    assert!(related.contains(&html! { (sibling.title) }.into_string()));
                }
            }
        }
    }

    #[test]
    fn all_english_guides_have_valid_metadata_and_unique_terms() {
        assert_eq!(EN_GUIDES.len(), 4);
        assert_eq!(slugs().next(), Some("korean-texting"));
        let mut seen_slugs = std::collections::HashSet::new();
        let mut seen_terms = std::collections::HashSet::new();
        for guide in EN_GUIDES.iter() {
            assert!(
                seen_slugs.insert(&guide.slug),
                "duplicate slug {}",
                guide.slug
            );
            assert!(
                (80..=160).contains(&guide.description.chars().count()),
                "{}: desc len {}",
                guide.slug,
                guide.description.chars().count()
            );
            assert!(!guide.sources.is_empty(), "{}", guide.slug);
            for src in &guide.sources {
                assert!(src.url.starts_with("https://"), "{}", src.url);
            }
            for section in &guide.sections {
                for term in &section.terms {
                    let key = search_key(term);
                    assert!(!key.is_empty(), "empty term in {}", guide.slug);
                    assert!(seen_terms.insert(key), "duplicate term {term}");
                }
            }
        }
        assert!(
            answer("wonyoungism")
                .unwrap()
                .into_string()
                .contains("kpop-memes-and-slang")
        );
        assert!(
            answer("ㅋㅋ")
                .unwrap()
                .into_string()
                .contains("korean-texting")
        );
        assert!(
            answer("kimchi slap meaning")
                .unwrap()
                .into_string()
                .contains("kdrama-memes-and-quotes")
        );
        assert!(
            answer("ohiryeo joa")
                .unwrap()
                .into_string()
                .contains("korean-slang-essentials")
        );
        assert!(answer("unrelated phrase").is_none());
        assert!(answer("").is_none());
    }
}
