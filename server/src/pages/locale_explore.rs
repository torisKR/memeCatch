//! `GET /{locale}/explore` (`app/[locale]/explore/page.tsx`): the reviewed
//! translations of an edition, as cards (`getLocalizedExploreMemes`). It is
//! indexable only when the list meets the sitemap minimum and the address has no query.

use std::collections::HashMap;
use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, PreEscaped, html};
use serde::Deserialize;
use serde_json::json;

use super::document::{self, Head, ShareImage, Site};
use super::home::edition::EDITIONS;
use super::home::localized;
use super::i18n::Locale;
use super::meme_card;
use super::{DYNAMIC_PAGE_CACHE, html_in, path_and_query};
use crate::AppState;
use crate::routes::public::labels::meme_path;
use crate::routes::public::localized::{EXPLORE_ITEMS, explore_is_indexable, explored};
use crate::routes::public::sitemap::explore_languages;

/// `LOCALIZED_EXPLORE_COPY` (`server/i18n/locale-explore.json`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Copy {
    title: String,
    description: String,
    intro: String,
    read: String,
    home: String,
    original_explore: String,
    empty_title: String,
    empty_description: String,
    unavailable_title: String,
    unavailable_description: String,
    /// With `{count}`.
    result_summary: String,
}

static COPY: LazyLock<HashMap<String, Copy>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../i18n/locale-explore.json"))
        .expect("locale-explore.json")
});

/// `MOBILE_CARD_CLEARANCE` of components/mobile-card-clearance.ts.
const MOBILE_CARD_CLEARANCE: &str = "max-md:pb-[calc(4.5rem+4rem+1rem)]";

pub fn paths() -> Vec<String> {
    EDITIONS
        .iter()
        .map(|code| format!("/{code}/explore"))
        .collect()
}

/// `hasQuery`: any parameter with a value.
fn has_query(pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(_, value)| !value.is_empty())
}

fn page_path(path: &str, recent: bool, page: usize, category: Option<&str>) -> String {
    let mut query = Vec::new();
    if let Some(cat) = category.filter(|c| !c.is_empty() && *c != "all") {
        query.push(format!("category={cat}"));
    }
    if recent {
        query.push("sort=recent".to_owned());
    }
    if page > 1 {
        query.push(format!("page={page}"));
    }
    if query.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", query.join("&"))
    }
}

const EN_CATEGORIES: [(&str, &str); 6] = [
    ("all", "All"),
    ("phrase", "Slang & Phrases"),
    ("challenge", "K-Pop & Challenges"),
    ("song", "Songs"),
    ("comment", "Drama Scenes"),
    ("image", "Meme Videos"),
];

/// `ExploreJsonLd`.
fn json_ld(site: &Site, code: &str, copy: &Copy) -> Markup {
    let data = json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": copy.title,
        "description": copy.description,
        "url": site.absolute(&format!("/{code}/explore")),
        "inLanguage": code,
        "isPartOf": { "@type": "WebSite", "name": "MemeCatch", "url": site.absolute(&localized(code, "/")) },
    });
    let text = data.to_string().replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(text)) } }
}

/// An unreadable English archive is not a successful search with zero results.
fn archive_result(copy: &Copy, code: &str, available: bool, count: usize) -> (StatusCode, String) {
    if code == "en" && !available {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "Translated memes".to_owned(),
        )
    } else {
        (
            StatusCode::OK,
            copy.result_summary.replace("{count}", &count.to_string()),
        )
    }
}

fn unavailable_panel(copy: &Copy, status: StatusCode, target: &str) -> Markup {
    html! {
        div role="alert" class="mt-6 rounded-2xl border border-border bg-surface p-6" {
            p class="font-bold" { (copy.unavailable_title) }
            p class="mt-2 text-sm leading-relaxed text-muted" { (copy.unavailable_description) }
            @if status == StatusCode::SERVICE_UNAVAILABLE {
                a href=(target) class="mt-4 inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-5 text-sm font-bold transition-colors hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent" { "Try again" }
            }
        }
    }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let code = request
        .uri()
        .path()
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    let Some(code) = EDITIONS.into_iter().find(|edition| *edition == code) else {
        return super::not_found::locale_response(
            &state.pages.site,
            super::path_and_query(&request),
        );
    };
    let pairs: Vec<(String, String)> =
        url::form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
    // `parseSort`: the first `sort`.
    let recent = pairs
        .iter()
        .find(|(key, _)| key == "sort")
        .is_some_and(|(_, value)| value == "recent");
    let page = pairs
        .iter()
        .find(|(key, _)| key == "page")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let category = if code == "en" {
        pairs
            .iter()
            .find(|(key, _)| key == "category")
            .map(|(_, value)| value.as_str())
            .filter(|value| {
                EN_CATEGORIES
                    .iter()
                    .any(|(slug, _)| slug == value && *slug != "all")
            })
    } else {
        None
    };
    let target = path_and_query(&request).to_owned();
    let result = explored(&state.db, code, recent, page, category)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "localized explore not read"));
    let available = result.is_ok();
    let mut items = result.unwrap_or_default();
    let next = items.len() > EXPLORE_ITEMS;
    items.truncate(EXPLORE_ITEMS);
    let mut languages = if explore_is_indexable(items.len()) && !has_query(&pairs) {
        explore_languages(&state).await
    } else {
        Vec::new()
    };
    let path = format!("/{code}/explore");
    let indexable = languages.iter().any(|(_, url)| url == &path);
    if !indexable {
        languages.clear();
    }
    let copy = &COPY[code];
    let (status, result_heading) = archive_result(copy, code, available, items.len());
    let (previous_page, next_page) = match code {
        "ja" => ("前のページ", "次のページ"),
        "zh" => ("上一页", "下一页"),
        "zh-tw" => ("上一頁", "下一頁"),
        _ => ("Previous page", "Next page"),
    };
    let site = &state.pages.site;
    let locale = Locale::get(code).expect("an edition is a locale");
    let language = locale.info().lang.as_str();
    let head = Head {
        title: copy.title.clone(),
        description: Some(copy.description.clone()),
        robots: Some(if indexable {
            "index, follow"
        } else {
            "noindex, follow"
        }),
        canonical: Some(path.clone()),
        languages,
        image: Some(ShareImage::edition_default(site, code)),
        edition: Some(code),
        ..Head::default()
    };
    let main = html! {
        main lang=(language) dir="ltr" class="bg-background pb-16 text-foreground" {
            @if indexable { (json_ld(site, code, copy)) }
            section class="border-b border-border px-4 py-12 sm:py-16" {
                div class="mx-auto max-w-site" {
                    h1 class="page-title max-w-3xl" { (copy.title) }
                    p class="mt-5 max-w-2xl text-lg leading-relaxed text-muted" { (copy.description) }
                    p class="mt-3 max-w-2xl text-sm leading-relaxed text-muted" { (copy.intro) }
                    @if code == "en" {
                        nav aria-label="Topic guides" class="context-links mt-3" {
                            a href=(super::documents::en_guides::INDEX_PATH) { "All English guides" }
                            @for guide in super::documents::en_guides::guides() {
                                a href=(format!("/en/guides/{}", guide.slug)) { (guide.topic) }
                            }
                        }
                    }
                    a href=(localized(code, "/search")) class="mt-7 inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-5 text-sm font-bold transition-colors hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent" { (copy.read) }
                }
            }
            section aria-labelledby="localized-explore-results" class="mx-auto max-w-site px-4 py-12" {
                @if code == "en" {
                    nav aria-label="Filter by category" class="mb-6 flex flex-wrap gap-2" {
                        @for (slug, label) in EN_CATEGORIES {
                            @let active = (slug == "all" && category.is_none()) || category == Some(slug);
                            a href=(page_path(&path, recent, 1, (slug != "all").then_some(slug)))
                              aria-current=[active.then_some("page")]
                              class={"inline-flex min-h-11 items-center rounded-full border px-4 text-sm font-semibold transition-colors " (if active { "border-accent bg-accent-soft text-accent" } else { "border-border bg-surface text-foreground hover:border-accent" })} {
                                (label)
                            }
                        }
                    }
                }
                div class="flex flex-wrap items-end justify-between gap-3" {
                    div {
                        h2 id="localized-explore-results" class="text-2xl font-black tracking-tight" {
                            (result_heading)
                        }
                    }
                    @if items.len() > 1 { (super::kit::deck_button(code)) }
                    a href=(localized(code, "/")) class="text-sm font-semibold text-muted underline decoration-border underline-offset-4 hover:text-accent" { (copy.home) }
                }
                @if !available {
                    (unavailable_panel(copy, status, &target))
                } @else if items.is_empty() {
                    div role="status" class="mt-6 rounded-2xl border border-border bg-surface p-6" {
                        p class="font-bold" { (copy.empty_title) }
                        p class="mt-2 text-sm leading-relaxed text-muted" { (copy.empty_description) }
                        a href="/explore" data-localized-explore-original-action="true" class="mt-4 inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-5 text-sm font-bold transition-colors hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent" { (copy.original_explore) }
                    }
                }
                @if !items.is_empty() {
                    ul aria-label=(copy.title) class={"mt-7 grid grid-cols-2 gap-4 lg:grid-cols-3 " (MOBILE_CARD_CLEARANCE)} {
                        @for (index, meme) in items.iter().enumerate() {
                            li class="min-w-0" {
                                (meme_card::card_priority(&meme.card, Some(&localized(code, &meme_path(&meme.short_id, &meme.slug))), index < 6, code))
                            }
                        }
                    }
                }
                @if available && (page > 1 || next) {
                    div class="mt-6 flex gap-3" {
                        @if page > 1 {
                            a rel="prev" class="inline-flex min-h-11 items-center underline" href=(page_path(&path, recent, page - 1, category)) { (previous_page) }
                        }
                        @if next {
                            a rel="next" class="inline-flex min-h-11 items-center underline" href=(page_path(&path, recent, page.saturating_add(1), category)) { (next_page) }
                        }
                    }
                }
            }
        }
    };
    html_in(
        status,
        DYNAMIC_PAGE_CACHE,
        language,
        document::page_in(site, &head, &target, main, locale),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_english_archive_is_not_a_successful_empty_archive() {
        let copy = &COPY["en"];
        assert_eq!(
            archive_result(copy, "en", false, 0),
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Translated memes".to_owned()
            )
        );
        assert_eq!(
            archive_result(copy, "en", true, 0),
            (StatusCode::OK, "0 translated memes".to_owned())
        );
        assert_eq!(
            archive_result(copy, "en", true, 6),
            (StatusCode::OK, "6 translated memes".to_owned())
        );

        for code in ["ja", "zh", "zh-tw"] {
            let copy = &COPY[code];
            for available in [false, true] {
                assert_eq!(
                    archive_result(copy, code, available, 0),
                    (StatusCode::OK, copy.result_summary.replace("{count}", "0"))
                );
            }
        }
    }

    #[test]
    fn only_the_english_failure_panel_offers_an_exact_retry_link() {
        let target = "/en/explore?category=challenge&sort=recent&page=2";
        let panel =
            unavailable_panel(&COPY["en"], StatusCode::SERVICE_UNAVAILABLE, target).into_string();
        assert!(panel.contains("We couldn’t load the archive"));
        assert!(panel.contains("Try again"));
        assert!(
            panel.contains(r#"href="/en/explore?category=challenge&amp;sort=recent&amp;page=2""#)
        );
        for code in ["ja", "zh", "zh-tw"] {
            let panel = unavailable_panel(&COPY[code], StatusCode::OK, target).into_string();
            assert!(!panel.contains("href="));
            assert!(panel.contains(&COPY[code].unavailable_title));
        }
    }
}
