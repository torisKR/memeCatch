//! `GET /ko`: the home page (02-plan §6.1). Its sections are `front.rs`;
//! `edition.rs` is the same page in the translated editions. The page has
//! a progressive TV dial. Search and the links work before the scene loads.

pub mod copy;
pub mod edition;
mod front;

use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};

use super::document::{self, Head, ShareImage, Site};
use super::meme_card::CardMeme;
use super::{directory, explore, html_cached, json_ld, path_and_query, records, weekly, works};
use crate::AppState;

/// The `Cache-Control`: the browser checks every visit, so HTML kept from before a deploy never links CSS the deploy removed.
const CACHE: &str = "public, max-age=0, must-revalidate, s-maxage=300";
/// How long the recent memes and the issue are kept; a catalogue edit
/// drops them at once (`pages::expire_catalog`).
pub const HOME_TTL: Duration = Duration::from_secs(300);
/// The newest image-backed memes read to mix `front::RECENT` of them.
const RECENT_POOL: usize = 18;

/// What the page reads from the database.
#[derive(Clone)]
pub struct Data {
    /// `None` when the discovery index or the list could not be read.
    recent: Option<Vec<(CardMeme, Markup)>>,
    /// The latest issue and its public items; `None` without an issue or
    /// when they could not be read.
    weekly: Option<front::Weekly>,
}

/// `localizedPath(path, locale)`.
pub fn localized(code: &str, path: &str) -> String {
    match (code, path) {
        ("en", "/") => "/".to_owned(),
        (_, "/") => format!("/{code}"),
        ("ko", _) => path.to_owned(),
        _ => format!("/{code}{path}"),
    }
}

async fn fetch(state: &AppState) -> Data {
    let recent = explore::recent_image_cards(state, RECENT_POOL)
        .await
        .map(|cards| {
            let scenes = cards
                .into_iter()
                .filter(|(_, card)| !front::is_phrase_card(card))
                .collect();
            front::recent_mix(scenes, |(meme, _)| meme)
        });
    let weekly = match weekly::issues().first().copied() {
        Some(issue) => weekly::public_items(&state.db, issue)
            .await
            .map(|items| (issue, items)),
        None => None,
    };
    Data { recent, weekly }
}

/// The page's data, kept while it read completely.
async fn load(state: &AppState) -> Data {
    state
        .pages
        .home
        .get_or_load(|| async {
            let data = fetch(state).await;
            let complete =
                data.recent.is_some() && (weekly::issues().is_empty() || data.weekly.is_some());
            if complete { Ok(data) } else { Err(data) }
        })
        .await
        .unwrap_or_else(|partial| partial)
}

/// The `<head>` of `/` and of `/{locale}` (`buildLocalizedMetadata` with
/// every edition available).
fn head(site: &Site, code: &'static str) -> Head {
    let seo = &copy::copy(code).seo;
    let korean = code == "ko";
    Head {
        title: seo.default_title.clone(),
        title_absolute: true,
        description: Some(seo.description.clone()),
        canonical: Some(localized(code, "/")),
        languages: LANGUAGE_PATHS
            .map(|(lang, path)| (lang.to_owned(), path.to_owned()))
            .to_vec(),
        image: Some(if korean {
            ShareImage::site_default(site)
        } else {
            ShareImage::edition_default(site, code)
        }),
        alternate_locales: true,
        edition: (!korean).then_some(code),
        // The changing gallery contains external media. The account
        // verification meta tag is independent of ad inventory.
        ads: None,
        script: Some("home"),
        stylesheet: Some("home"),
        ..Head::default()
    }
}

pub(crate) const LANGUAGE_PATHS: [(&str, &str); 6] = [
    ("ko", "/ko"),
    ("en", "/"),
    ("ja", "/ja"),
    ("zh-Hans", "/zh"),
    ("zh-Hant", "/zh-tw"),
    ("x-default", "/"),
];

/// The width and spacing of the page's `<main>`.
const MAIN: &str = "home-page mx-auto w-full max-w-site px-4 pb-10 text-foreground";

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let (data, catalog) = tokio::join!(load(&state), directory::load(&state.pages, &state.db));
    let catalog = catalog
        .as_deref()
        .map(|catalog| &**catalog)
        .unwrap_or_default();
    let works_href = works::any_public_hub(catalog).then_some(works::INDEX_PATH);
    let site = &state.pages.site;
    let copy = copy::copy("ko");
    let seo = &copy.seo;
    let cards: Vec<Markup> = data
        .recent
        .iter()
        .flatten()
        .map(|(_, card)| card.clone())
        .collect();
    let main = html! {
        main class=(MAIN) {
            (json_ld::home_website(site, "/ko", &seo.site_name, "ko", "/search"))
            (json_ld::home_glossary(site, "/ko", json_ld::GLOSSARY_NAME, &seo.glossary_description, "ko"))
            (front::view("ko", copy, data.weekly.as_ref(), &cards, super::essays::front(catalog), records::home_section(catalog), works_href))
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head(site, "ko"), path_and_query(&request), main),
    )
}

/// The cache of `Shared`.
pub fn cache(freshness: &super::cache::Freshness) -> super::cache::Timed<Data> {
    super::cache::Timed::new(HOME_TTL, freshness)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_localized_as_localized_path_does() {
        assert_eq!(localized("ko", "/search"), "/search");
        assert_eq!(localized("en", "/"), "/");
        assert_eq!(
            localized("zh-tw", "/explore?sort=recent"),
            "/zh-tw/explore?sort=recent"
        );
    }
}
