//! `GET /{locale}/search` (`app/[locale]/search/page.tsx`): the Korean
//! search plus title and alias matches in the English edition.
//! A reviewed translation is shown as its localized card. English shows
//! only reviewed English overlays; other editions retain their labeled
//! Korean-language fallback. Never indexed.
//!
//! The box, the suggestions and the in-place body are B2's (`search.rs`,
//! `ui/search-page.js`), with the edition's copy and its own body route
//! (`/_axum/{locale}/search/body`).

use std::collections::HashMap;
use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use maud::{Markup, html};
use serde::Deserialize;
use serde_json::{Value, json};

use super::document::{self, Head, ShareImage};
use super::explore::{self, Item};
use super::home::edition::EDITIONS;
use super::home::localized;
use super::i18n::{Locale, contains_non_english_script};
use super::meme_card::{self, MIN_LISTING};
use super::search::{self, GRID, Tone};
use super::{DYNAMIC_PAGE_CACHE, html_in, path_and_query};
use crate::AppState;
use crate::routes::public::labels::meme_path;
use crate::routes::public::localized::{LocalizedMeme, search as localized_search};

/// `getTrendingMemes(8)`, of which six are the fallback grid.
const FALLBACK_CARDS: usize = 6;

#[derive(Deserialize)]
struct Summary {
    one: String,
    /// With `{query}` and `{count}`.
    other: String,
}

/// `GLOBAL_SEARCH_COPY` (`server/i18n/locale-search.json`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Copy {
    title: String,
    description: String,
    result_section: String,
    result_summary: Summary,
    fallback_label: String,
    no_result_label: String,
    no_result_title: String,
    no_result_description: String,
    /// With `{query}`.
    submit: String,
    trending_title: String,
    input: Value,
}

/// The empty-coverage panel's copy of `LOCALIZED_EXPLORE_COPY`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExploreCopy {
    eyebrow: String,
    empty_title: String,
    empty_description: String,
    original_explore: String,
}

static COPY: LazyLock<HashMap<String, Copy>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../i18n/locale-search.json")).expect("locale-search.json")
});

static EXPLORE_COPY: LazyLock<HashMap<String, ExploreCopy>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../i18n/locale-explore.json"))
        .expect("locale-explore.json")
});

pub fn paths() -> Vec<String> {
    EDITIONS
        .iter()
        .map(|code| format!("/{code}/search"))
        .collect()
}

pub fn body_paths() -> Vec<String> {
    EDITIONS
        .iter()
        .map(|code| format!("/_axum/{code}/search/body"))
        .collect()
}

/// The edition a path names: its first segment, or the one after `/_axum`.
fn edition(path: &str) -> Option<&'static str> {
    let mut segments = path.trim_start_matches('/').split('/');
    let first = segments.next().unwrap_or_default();
    let code = if first == "_axum" {
        segments.next().unwrap_or_default()
    } else {
        first
    };
    EDITIONS.into_iter().find(|edition| *edition == code)
}

impl Copy {
    /// `resultSummary(query, count)`.
    fn summary(&self, query: &str, count: usize) -> String {
        if count == 1 {
            self.result_summary.one.replace("{query}", query)
        } else {
            self.result_summary
                .other
                .replace("{count}", &count.to_string())
                .replace("{query}", query)
        }
    }

    /// Keep the user's actual input and lookup intact, but do not repeat
    /// foreign-script input as ordinary English result/submit copy.
    fn display_summary(&self, code: &str, query: &str, count: usize) -> String {
        if code == "en" && contains_non_english_script(query) {
            if count == 1 {
                "1 result.".to_owned()
            } else {
                format!("{count} results.")
            }
        } else {
            self.summary(query, count)
        }
    }

    fn display_submit(&self, code: &str, query: &str) -> String {
        if code == "en" && contains_non_english_script(query) {
            "Submit this meme".to_owned()
        } else {
            self.submit.replace("{query}", query)
        }
    }
}

/// Preserve the exact query when the visitor explicitly chooses Korean
/// search. Non-English editions retain the established archive link.
fn original_search_destination(code: &str, query: &str) -> String {
    if code == "en" {
        format!(
            "/search?q={}",
            crate::routes::public::js::encode_uri_component(query)
        )
    } else {
        "/explore".to_owned()
    }
}

/// `shouldOfferLocalizedSearchRecovery`: Korean results, none translated,
/// and the translations were read.
fn offers_original(query: &str, results: usize, localized: Option<usize>) -> bool {
    !query.is_empty() && results > 0 && localized == Some(0)
}

/// English does not show an untranslated Korean-language card, including
/// autocomplete and trending suggestions.
fn shows_card(code: &str, has_translation: bool) -> bool {
    code != "en" || has_translation
}

struct Body {
    results: usize,
    trending_titles: Vec<String>,
    markup: Markup,
}

fn destination<'a>(
    code: &str,
    item: &'a Item,
    translation: Option<&'a LocalizedMeme>,
) -> (&'a meme_card::CardMeme, String) {
    match translation {
        Some(meme) => (
            &meme.card,
            localized(code, &meme_path(&meme.short_id, &meme.slug)),
        ),
        None => (&item.meme, item.meme.path()),
    }
}

fn cell(code: &str, copy: &Copy, item: &Item, translation: Option<&LocalizedMeme>) -> Markup {
    if !shows_card(code, translation.is_some()) {
        return html! {};
    }
    let (meme, href) = destination(code, item, translation);
    let card = meme_card::card_priority(meme, Some(&href), false, code);
    html! {
        li class="min-w-0" {
            div lang=[translation.is_none().then_some("ko")] class="flex h-full flex-col gap-2" {
                @if translation.is_none() {
                    span class="text-xs font-semibold text-muted" { (copy.fallback_label) }
                }
                (card)
            }
        }
    }
}

/// `getLocalizedSearchMemesResult` of the results and the trending memes:
/// `None` when the translations or the discovery index were not read.
async fn translations(
    state: &AppState,
    code: &'static str,
    cards: &[&Item],
) -> Option<HashMap<String, LocalizedMeme>> {
    let ids: Vec<&str> = cards
        .iter()
        .map(|item| item.meme.short_id.as_str())
        .collect();
    if ids.iter().all(|id| id.is_empty()) {
        return Some(HashMap::new());
    }
    let discovery = explore::discovery(state).await?;
    localized_search(&state.db, code, &ids, &discovery, false)
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "localized search not read"))
        .ok()
}

struct Lookup {
    results: Vec<Item>,
    translated: Option<HashMap<String, LocalizedMeme>>,
    /// Korean-language matches before removing untranslated English cards.
    original_matches: usize,
}

async fn lookup(
    state: &AppState,
    code: &'static str,
    query: &str,
    trending: &[Item],
) -> Option<Lookup> {
    let mut originals = if query.is_empty() {
        Vec::new()
    } else {
        match search::search_memes(&state.db, query).await {
            Ok(results) => results,
            Err(error) => {
                tracing::warn!(%error, "search_memes failed");
                return None;
            }
        }
    };
    let mut results = if code == "en" && !query.is_empty() && query.encode_utf16().count() <= 120 {
        search::english_matches(&state.db, query)
            .await
            .inspect_err(|error| tracing::warn!(%error, "English title lookup failed"))
            .ok()?
    } else {
        Vec::new()
    };
    let all: Vec<&Item> = results.iter().chain(&originals).chain(trending).collect();
    let translated = translations(state, code, &all).await;
    if code == "en" && translated.is_none() {
        // An unreadable translation catalogue is not proof of no English
        // matches, and must never cause Korean-language fallback.
        return None;
    }
    let original_matches = originals.len();
    // A rejected translation must never cause its original to appear for an English-only match.
    let reviewed = |item: &Item| {
        translated
            .as_ref()
            .is_some_and(|map| map.contains_key(&item.meme.short_id))
    };
    results.retain(reviewed);
    originals.retain(|item| shows_card(code, reviewed(item)));
    results.extend(originals);
    let mut seen = std::collections::HashSet::new();
    results.retain(|item| seen.insert(item.key()));
    results.truncate(search::LIMIT);
    Some(Lookup {
        results,
        translated,
        original_matches,
    })
}

pub async fn english_suggestions(State(state): State<AppState>, request: Request) -> Response {
    let query = search::query_of(request.uri().query());
    if query.is_empty() || query.encode_utf16().count() > 64 {
        return axum::Json(json!([])).into_response();
    }
    let Some(Lookup {
        results,
        translated: Some(translations),
        ..
    }) = lookup(&state, "en", &query, &[]).await
    else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            [(axum::http::header::CACHE_CONTROL, "no-store")],
        )
            .into_response();
    };
    let items = results
        .iter()
        .filter_map(|item| {
            // Do not disclose a Korean-language title/summary as an English
            // suggestion even if a caller passes an untranslated candidate.
            let translation = translations.get(&item.meme.short_id)?;
            let (meme, href) = destination("en", item, Some(translation));
            Some(json!({
                "short_id": meme.short_id, "title": translation.display_title("en"),
                "summary": translation.display_summary("en"), "category": meme.category,
                "href": href
            }))
        })
        .take(6)
        .collect::<Vec<_>>();
    axum::Json(items).into_response()
}

async fn body(state: &AppState, code: &'static str, query: &str) -> Option<Body> {
    let trending = search::trending(&state.db).await;
    let Lookup {
        results,
        translated,
        original_matches,
    } = lookup(state, code, query, &trending).await?;
    let empty = HashMap::new();
    let by_id = translated.as_ref().unwrap_or(&empty);
    let visible_trending: Vec<_> = trending
        .iter()
        .filter(|item| shows_card(code, by_id.contains_key(&item.meme.short_id)))
        .collect();
    let localized_results = translated.as_ref().map(|items| {
        results
            .iter()
            .filter(|item| items.contains_key(&item.meme.short_id))
            .count()
    });
    let copy = &COPY[code];
    let explore = &EXPLORE_COPY[code];
    let guide = if code == "en" && !query.is_empty() {
        super::documents::en_guides::answer(query)
    } else {
        None
    };
    let offer_original = offers_original(
        query,
        if code == "en" {
            original_matches
        } else {
            results.len()
        },
        localized_results,
    );
    let (recovery_eyebrow, recovery_title, recovery_description, recovery_link) = if code == "en" {
        (
            "English translation unavailable",
            "No reviewed English translation available",
            "Matching Korean-language entries were found, but no current reviewed English translation was found for these matches.",
            "Search Korean-language entries",
        )
    } else {
        (
            explore.eyebrow.as_str(),
            explore.empty_title.as_str(),
            explore.empty_description.as_str(),
            explore.original_explore.as_str(),
        )
    };
    let needs_fallback =
        query.is_empty() || (results.is_empty() && guide.is_none() && !offer_original);
    let cell = |item: &Item| cell(code, copy, item, by_id.get(&item.meme.short_id));
    let markup = html! {
        @if let Some(guide) = guide { (guide) }
        @if !query.is_empty() && !results.is_empty() {
            section aria-label=(copy.result_section) class="mt-8" {
                div class="archive-head" {
                    p class="ph-no-capture text-base text-muted" { (copy.display_summary(code, query, results.len())) }
                    @if results.len() > 1 { (crate::pages::kit::deck_button(code)) }
                }
                // `TrackedBlock`: ui/page.js reports the card followed.
                div data-track="search_result_click" {
                    ul class=(GRID) {
                        @for item in &results { (cell(item)) }
                    }
                }
            }
        }
        @if offer_original {
            (search::status_panel(
                Tone::Waiting,
                false,
                recovery_eyebrow,
                recovery_title,
                recovery_description,
                html! {
                    div class="flex flex-wrap gap-3" {
                        a href=(original_search_destination(code, query)) data-localized-search-original-action="true" class="inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-5 text-sm font-bold transition-colors hover:border-accent hover:text-accent focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent" { (recovery_link) }
                    }
                },
            ))
        }
        @if !query.is_empty() && results.is_empty() && !offer_original {
            (search::status_panel(
                Tone::Missing,
                true,
                &copy.no_result_label,
                &copy.no_result_title,
                &copy.no_result_description,
                search::submit_link(query, &copy.display_submit(code, query)),
            ))
        }
        @if needs_fallback && visible_trending.len() >= MIN_LISTING {
            section aria-labelledby="search-trending" class="mt-8" {
                div class="archive-head" {
                    h2 id="search-trending" class="text-xl font-bold" { (copy.trending_title) }
                    (crate::pages::kit::deck_button(code))
                }
                ul class=(GRID) {
                    @for item in visible_trending.iter().take(FALLBACK_CARDS) { (cell(item)) }
                }
            }
        }
    };
    Some(Body {
        results: results.len(),
        trending_titles: visible_trending
            .iter()
            .map(|item| {
                by_id
                    .get(&item.meme.short_id)
                    .map_or(item.meme.title.as_str(), |m| m.display_title(code))
                    .to_owned()
            })
            .collect(),
        markup,
    })
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let Some(code) = edition(request.uri().path()) else {
        return super::not_found::locale_response(
            &state.pages.site,
            super::path_and_query(&request),
        );
    };
    let query = search::query_of(request.uri().query());
    let Some(body) = body(&state, code, &query).await else {
        if code == "en" {
            return super::error::english_response(
                &state.pages.site,
                super::path_and_query(&request),
                super::error::EnglishState::SearchUnavailable,
            );
        }
        return super::error::response(&state.pages.site, super::path_and_query(&request));
    };
    let copy = &COPY[code];
    let site = &state.pages.site;
    let locale = Locale::get(code).expect("an edition is a locale");
    let head = Head {
        title: copy.title.clone(),
        description: Some(copy.description.clone()),
        robots: Some("noindex, follow"),
        canonical: Some(format!("/{code}/search")),
        image: Some(ShareImage::edition_default(site, code)),
        script: Some("search-page"),
        edition: Some(code),
        ..Head::default()
    };
    let config = json!({
        "query": query,
        "results": body.results,
        "body": format!("/_axum/{code}/search/body"),
        "suggestions": (code == "en").then_some("/_axum/en/search/suggestions"),
    });
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-14 pt-6" data-search-page=(config) {
            h1 class="page-title" { (copy.title) }
            p class="page-lede" { (copy.description) }
            (search::input(&query, &body.trending_titles, Some(&copy.input)))
            (body.markup)
        }
    };
    html_in(
        StatusCode::OK,
        DYNAMIC_PAGE_CACHE,
        locale.info().lang.as_str(),
        document::page_in(site, &head, path_and_query(&request), main, locale),
    )
}

/// `GET /_axum/{locale}/search/body?q=`: what follows the box.
pub async fn body_fragment(State(state): State<AppState>, request: Request) -> Response {
    let Some(code) = edition(request.uri().path()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let query = search::query_of(request.uri().query());
    match body(&state, code, &query).await {
        Some(body) => search::fragment(body.results, body.markup),
        None if code == "en" => (
            StatusCode::SERVICE_UNAVAILABLE,
            [(axum::http::header::CACHE_CONTROL, "no-store")],
        )
            .into_response(),
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edition_is_the_first_segment_or_the_one_after_axum() {
        assert_eq!(edition("/en/search"), Some("en"));
        assert_eq!(edition("/_axum/zh-tw/search/body"), Some("zh-tw"));
        assert_eq!(edition("/ko/search"), None);
    }

    #[test]
    fn english_counts_one_result_in_the_singular() {
        let copy = &COPY["en"];

        assert_eq!(copy.summary("a{count}", 1), "1 result for “a{count}”.");
        assert_eq!(copy.summary("a{count}", 2), "2 results for “a{count}”.");
        assert_eq!(COPY["ja"].summary("x", 1), "「x」の検索結果 1件");
    }

    #[test]
    fn english_foreign_script_query_is_not_repeated_in_ordinary_copy() {
        let copy = &COPY["en"];
        for query in ["카드", "English (한국어)", "㉠", "English 日本語"] {
            assert_eq!(copy.display_summary("en", query, 1), "1 result.");
            assert_eq!(copy.display_summary("en", query, 2), "2 results.");
            assert_eq!(copy.display_submit("en", query), "Submit this meme");
        }
        assert_eq!(
            copy.display_summary("en", "Edition art1", 1),
            "1 result for “Edition art1”."
        );
        assert_eq!(copy.display_submit("en", "zzzqqq"), "Submit “zzzqqq”");
        assert_eq!(
            COPY["ja"].display_summary("ja", "밈", 1),
            COPY["ja"].summary("밈", 1)
        );
        assert_eq!(
            COPY["ja"].display_submit("ja", "밈"),
            COPY["ja"].submit.replace("{query}", "밈")
        );

        let query = "밈 & /?";
        assert_eq!(
            original_search_destination("en", query),
            "/search?q=%EB%B0%88%20%26%20%2F%3F"
        );
        assert_eq!(original_search_destination("ja", query), "/explore");
        let link = search::submit_link(query, &copy.display_submit("en", query)).into_string();
        assert!(link.contains(r#"href="/submit?name=%EB%B0%88%20%26%20%2F%3F""#));
        assert!(link.contains(">Submit this meme<"));
        assert!(!link.contains("밈"));
    }

    #[test]
    fn english_results_and_trending_require_a_reviewed_overlay() {
        assert!(!shows_card("en", false));
        assert!(shows_card("en", true));
        assert!(shows_card("ja", false));
        assert!(shows_card("zh", false));
        assert!(shows_card("zh-tw", false));
    }

    #[test]
    fn the_original_explore_is_offered_only_for_untranslated_results() {
        assert!(offers_original("q", 2, Some(0)));
        assert!(!offers_original("q", 2, Some(1)));
        assert!(!offers_original("q", 2, None));
        assert!(!offers_original("q", 0, Some(0)));
        assert!(!offers_original("", 2, Some(0)));
    }
}
