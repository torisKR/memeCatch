//! The site's pages, as finished HTML (Maud templates), with
//! `page-assets` (the stylesheet, the scripts and the frame in another
//! language). `routes::PAGE_ROUTE_IDS` lists their route ids.

pub mod about;
pub mod account;
pub mod admin;
pub mod ads;
pub mod cache;
pub mod chrome;
pub mod collections;
pub mod community;
pub mod content_depth;
pub mod dates;
pub mod directory;
pub mod directory_order;
pub mod document;
pub mod documents;
pub mod editor;
pub mod error;
pub(crate) mod essays;
pub mod explore;
pub mod global;
pub mod goods;
pub mod home;
pub mod hubs;
pub mod i18n;
pub mod json_ld;
pub mod kit;
pub mod labels;
pub mod locale_explore;
pub mod locale_search;
pub mod meme_card;
pub mod meme_cards;
pub mod meme_detail;
pub mod news;
pub mod not_found;
pub mod plus;
pub mod quiz;
pub mod rankings;
pub mod records;
pub mod retired;
pub mod search;
pub mod slang;
pub mod studio;
pub mod timeline;
pub(crate) mod video_audit;
pub mod weekly;
pub mod works;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::Router;
use axum::extract::{Path, Query, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_LANGUAGE, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use maud::Markup;
use sha2::{Digest, Sha256};

use self::cache::{Freshness, Keyed, Timed};
use self::chrome::Frame;
use self::document::Site;
use self::i18n::Locale;
use crate::AppState;
use crate::config::Config;
use crate::routes::Routes;
use crate::routes::public::csp_report::now_ms;
use crate::routes::public::explore_previews::Previews;
use crate::routes::public::rankings::RankingsVisibility;

/// Built by `scripts/build-ui.mjs`: the stylesheet from `ui/site.css` and
/// `app/globals.css`, the script from `ui/*.js` and the `lib/` modules it uses.
const SITE_CSS: &str = include_str!("../../assets/site.css");
const SITE_JS: &str = include_str!("../../assets/site.js");
/// The scripts of single pages (`PAGE_FILES` of the same build).
const PAGE_JS: [(&str, &str); 14] = [
    ("admin", include_str!("../../assets/pages/admin.js")),
    (
        "community-new",
        include_str!("../../assets/pages/community-new.js"),
    ),
    ("explore", include_str!("../../assets/pages/explore.js")),
    ("gallery", include_str!("../../assets/pages/gallery.js")),
    (
        "meme-cards",
        include_str!("../../assets/pages/meme-cards.js"),
    ),
    ("my", include_str!("../../assets/pages/my.js")),
    ("quiz", include_str!("../../assets/pages/quiz.js")),
    (
        "search-page",
        include_str!("../../assets/pages/search-page.js"),
    ),
    ("studio", include_str!("../../assets/pages/studio.js")),
    ("submit", include_str!("../../assets/pages/submit.js")),
    ("support", include_str!("../../assets/pages/support.js")),
    ("home", include_str!("../../assets/pages/home.js")),
    (
        "home-scene",
        include_str!("../../assets/pages/home-scene.js"),
    ),
    ("card-deck", include_str!("../../assets/pages/card-deck.js")),
];
/// The stylesheets of single pages (`PAGE_STYLES` of the same build).
const PAGE_CSS: [(&str, &str); 2] = [
    ("home", include_str!("../../assets/pages/home.css")),
    ("gallery", include_str!("../../assets/pages/gallery.css")),
];
const ASSET_PREFIX: &str = "/_axum/";

// `Cache-Control` of a page rendered on request.
pub(crate) const DYNAMIC_PAGE_CACHE: &str =
    "private, no-cache, no-store, max-age=0, must-revalidate";
// The file name carries a hash of the content, so it never changes.
const IMMUTABLE_ASSET_CACHE: &str = "public, max-age=31536000, immutable";
// The frame in another language for one page (`GET /_axum/frame/{locale}`).
// It changes only with a deploy, which restarts the process.
const FRAME_FRAGMENT_TTL: Duration = Duration::from_secs(3600);
// Its key carries a path from the request, so the cap bounds what any number
// of paths can hold: about 30 KB a fragment, so some 130 of them.
const FRAME_FRAGMENT_MAX_BYTES: usize = 4 * 1024 * 1024;
// A path longer than this is not a page of this site.
const FRAME_PATH_MAX: usize = 2048;

/// What every native page needs besides the database. Cheap to clone.
#[derive(Clone)]
pub struct Pages(Arc<Shared>);

pub struct Shared {
    pub site: Site,
    ga4: admin::ga4::Cache,
    css_name: String,
    js_name: String,
    /// File name and content of each page script.
    page_js: Vec<(String, &'static str)>,
    /// File name and content of each page stylesheet.
    page_css: Vec<(String, &'static str)>,
    /// The memes the sitemap lists, 가나다순 (`directory.rs`, `about.rs`).
    pub(self) directory: Timed<directory::Directory>,
    /// The four cards of the retired product pages.
    retired_cards: Timed<Vec<retired::Card>>,
    /// The decades of /timeline (`timeline.rs`).
    timeline: Timed<timeline::Timeline>,
    /// The lists of /collections/{slug} (`collections.rs`).
    collections: collections::Lists,
    /// Rendered frame fragments by (locale, path and query).
    frames: Keyed<(&'static str, String), Arc<str>>,
    /// The board of /rankings, which /llms.txt reads too (`rankings.rs`).
    pub rankings: Arc<RankingsVisibility>,
    /// The recent memes and the battle of the home page (`home.rs`).
    home: Timed<home::Data>,
    /// The reviewed translations of each edition's home (`home/edition.rs`).
    home_editions: Keyed<&'static str, home::edition::Featured>,
    pub(crate) sitemap: crate::routes::public::sitemap::SitemapCache,
    /// The products of /goods and of the listed memes' pages (`goods.rs`).
    goods: Timed<crate::goods::Catalog>,
    /// The ids of the discovery index (`explore.rs`).
    discovery: Timed<Arc<Vec<String>>>,
    /// The rate limits and read slots of `/api/explore/previews`, which the
    /// explore page shares.
    pub previews: Arc<Previews>,
    /// What every cache above follows: [`expire_catalog`] expires them all.
    pub freshness: Freshness,
}

/// After an edit to the catalogue (a meme, its sources, translations, the
/// radar's scores): every cached read of the public pages is dropped, so the
/// next request reads the edit.
pub fn expire_catalog(state: &AppState) {
    state.pages.freshness.expire();
}

/// [`expire_catalog`], and the oEmbed answers too: after an edit that may
/// change any page (a meme published or hidden, a video verified).
pub fn expire_public(state: &AppState) {
    expire_catalog(state);
    state.oembed.expire_all();
}

impl Pages {
    pub fn new(config: &Config) -> Self {
        let freshness = Freshness::default();
        let css_name = format!("site.{}.css", content_hash(SITE_CSS));
        let js_name = format!("site.{}.js", content_hash(SITE_JS));
        let page_js: Vec<(&'static str, String, &'static str)> = PAGE_JS
            .iter()
            .map(|(name, body)| (*name, format!("{name}.{}.js", content_hash(body)), *body))
            .collect();
        let page_css: Vec<(&'static str, String, &'static str)> = PAGE_CSS
            .iter()
            .map(|(name, body)| (*name, format!("{name}.{}.css", content_hash(body)), *body))
            .collect();
        Self(Arc::new(Shared {
            ga4: admin::ga4::Cache::new(),
            site: Site {
                url: config.site_url.clone(),
                ga_id: config.ga_id.clone(),
                posthog_key: config.posthog_key.clone(),
                posthog_host: config.posthog_host.clone(),
                adsense_client: config.adsense_client.clone(),
                ads_loader: config.ads_loader,
                ads_slots: config.ads_slots,
                adsense_slot_inarticle: config.adsense_slot_inarticle.clone(),
                adsense_slot_display: config.adsense_slot_display.clone(),
                css_href: format!("{ASSET_PREFIX}{css_name}"),
                js_href: format!("{ASSET_PREFIX}{js_name}"),
                page_js: page_js
                    .iter()
                    .map(|(name, file, _)| (*name, format!("{ASSET_PREFIX}{file}")))
                    .collect(),
                page_css: page_css
                    .iter()
                    .map(|(name, file, _)| (*name, format!("{ASSET_PREFIX}{file}")))
                    .collect(),
                works_public: Default::default(),
            },
            css_name,
            js_name,
            page_js: page_js
                .into_iter()
                .map(|(_, file, body)| (file, body))
                .collect(),
            page_css: page_css
                .into_iter()
                .map(|(_, file, body)| (file, body))
                .collect(),
            directory: Timed::new(directory::DIRECTORY_TTL, &freshness),
            collections: collections::lists(&freshness),
            timeline: Timed::new(timeline::TIMELINE_TTL, &freshness),
            retired_cards: Timed::new(retired::RETIRED_CARDS_TTL, &freshness),
            sitemap: crate::routes::public::sitemap::SitemapCache::new(&freshness),
            discovery: Timed::new(explore::DISCOVERY_TTL, &freshness),
            goods: Timed::new(goods::GOODS_TTL, &freshness),
            home: home::cache(&freshness),
            home_editions: home::edition::cache(&freshness),
            rankings: Arc::new(RankingsVisibility::new(&freshness)),
            previews: Arc::new(Previews::new(now_ms())),
            frames: Keyed::new(
                FRAME_FRAGMENT_TTL,
                FRAME_FRAGMENT_MAX_BYTES,
                |body| body.len(),
                &freshness,
            ),
            freshness,
        }))
    }
}

impl std::ops::Deref for Pages {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.0
    }
}

fn content_hash(content: &str) -> String {
    hex::encode(&Sha256::digest(content.as_bytes())[..8])
}

pub fn router(state: &AppState) -> Router<AppState> {
    let pages = admin::routes(Routes::new(state))
        .add("page-home", "/ko", get(home::page))
        .add_all(
            "page-locale-home",
            &home::edition::PATHS.map(str::to_owned),
            get(home::edition::page),
        )
        .add("page-about", "/about", get(about::page))
        .add("page-about", "/en/about", get(documents::en_trust::about))
        .add("page-plus", "/plus", get(plus::page))
        .add("page-goods", goods::PATH, get(goods::page))
        .add("page-meme", "/memes/{key}", get(meme_detail::page))
        .add("page-works", works::INDEX_PATH, get(works::index))
        .add("page-work", "/works/{slug}", get(works::page))
        .add_all(
            "page-locale-meme",
            &meme_detail::edition::paths(),
            get(meme_detail::edition::page),
        )
        .add("page-memes", "/memes", get(directory::page))
        .add("page-collections", "/collections", get(collections::index))
        .add("page-weekly", "/weekly", get(weekly::page))
        .add("page-weekly", "/weekly/{slug}", get(weekly::issue_page))
        .add("page-timeline", "/timeline", get(timeline::page))
        .add("page-records", records::PATH, get(records::page))
        .add("page-slang", "/slang", get(slang::page))
        .add("page-explore", "/explore", get(explore::page))
        .add_all(
            "page-locale-explore",
            &locale_explore::paths(),
            get(locale_explore::page),
        )
        .add("page-global", "/global", get(global::page))
        .add("page-meme-cards", "/meme-cards", get(meme_cards::page))
        .add_all(
            "page-locale-meme-cards",
            &home::edition::EDITIONS.map(|code| format!("/{code}/meme-cards")),
            get(meme_cards::localized),
        )
        .add("page-news", "/news", get(news::page))
        .add("page-quiz", "/quiz", get(quiz::page))
        .add("page-rankings", "/rankings", get(rankings::page))
        .add_all(
            "page-locale-rankings",
            &rankings::locale_paths(),
            get(rankings::localized),
        )
        .add("page-search", "/search", get(search::page))
        .add_all(
            "page-locale-search",
            &locale_search::paths(),
            get(locale_search::page),
        )
        .add("page-studio", "/studio", get(studio::page))
        .add(
            "page-studio-classics",
            "/studio/classics",
            get(studio::classics::page),
        )
        .add("page-quiz-result", "/quiz/r/{token}", get(quiz::result))
        .add(
            "page-collection",
            "/collections/{slug}",
            get(collections::list),
        )
        .add("page-contact", "/contact", get(documents::contact::page))
        .add(
            "page-contact",
            "/en/contact",
            get(documents::en_trust::contact),
        )
        .add(
            "page-editorial",
            "/editorial",
            get(documents::editorial::page),
        )
        .add(
            "page-editorial",
            "/en/editorial",
            get(documents::en_trust::editorial),
        )
        .add(
            "page-guides",
            documents::en_guides::INDEX_PATH,
            get(documents::en_guides::list),
        )
        .add(
            "page-guide",
            "/en/guides/{slug}",
            get(documents::en_guides::article),
        )
        .add("page-guides", "/guides", get(documents::guides::list))
        .add(
            "page-guide",
            "/guides/{slug}",
            get(documents::guides::article),
        )
        .add("page-privacy", "/privacy", get(documents::privacy::page))
        .add(
            "page-privacy",
            "/en/privacy",
            get(documents::en_trust::privacy),
        )
        .add("page-terms", "/terms", get(documents::terms::page))
        .add("page-terms", "/en/terms", get(documents::en_trust::terms))
        .add("page-offline", "/offline", get(documents::offline))
        .add(
            "page-originals",
            "/originals",
            get(documents::originals::page),
        )
        .add(
            "page-original-edition",
            "/originals/edition/{slug}",
            get(documents::originals::edition),
        )
        .add(
            "page-missing-meme",
            "/missing-public-meme",
            get(documents::missing_public_meme),
        )
        .add(
            "page-forgot-password",
            "/forgot-password",
            get(account::forgot_password::page),
        )
        .add(
            "page-reset-password",
            "/reset-password",
            get(account::reset_password::page),
        )
        .add("page-login", "/login", get(account::login::page))
        .add("page-my", "/my", get(account::my::page))
        .add("page-support", "/support", get(account::support::page))
        .add("page-submit", "/submit", get(account::submit::page))
        .add("page-community", "/community", get(community::list::page))
        .add(
            "page-community-new",
            "/community/new",
            get(community::new::page),
        )
        .add(
            "page-community-post",
            "/community/{id}",
            get(community::post::page),
        )
        .add(
            "page-onboarding",
            "/onboarding",
            get(account::onboarding::page),
        )
        .add_all(
            "page-retired-products",
            &retired_paths(),
            get(retired::page),
        )
        .build();
    let assets = Routes::new(state)
        .add("page-assets", "/_axum/{file}", get(asset))
        .add("page-assets", "/_axum/frame/{locale}", get(frame_fragment))
        .add("page-my", "/_axum/my/recent", get(account::my::recent))
        .add(
            "page-explore",
            "/_axum/explore/body",
            get(explore::body_fragment),
        )
        .add("page-explore", "/_axum/explore/more", get(explore::more))
        .add(
            "page-explore",
            "/_axum/explore/cards",
            get(explore::cards_fragment),
        )
        .add(
            "page-search",
            "/_axum/search/body",
            get(search::body_fragment),
        )
        .add(
            "page-search",
            "/_axum/search/suggestions",
            get(search::suggestions),
        )
        .add(
            "page-locale-search",
            "/_axum/en/search/suggestions",
            get(locale_search::english_suggestions),
        )
        .add_all(
            "page-locale-search",
            &locale_search::body_paths(),
            get(locale_search::body_fragment),
        )
        .build();
    pages.merge(assets)
}

/// Every path the decision of `retired.rs` can answer, under each prefix it
/// knows.
fn retired_paths() -> Vec<String> {
    let mut paths = vec![
        "/admin/creator-products".to_owned(),
        "/admin/creator-products/{*rest}".to_owned(),
    ];
    for prefix in ["", "/en", "/ja", "/zh", "/zh-tw"] {
        for path in [
            "/retired-products",
            "/products",
            "/products/{*rest}",
            "/go/products",
            "/go/products/{*rest}",
        ] {
            paths.push(format!("{prefix}{path}"));
        }
    }
    paths
}

/// The request target as received: path and query, still percent-encoded.
pub fn path_and_query(request: &Request) -> &str {
    request
        .uri()
        .path_and_query()
        .map_or_else(|| request.uri().path(), |target| target.as_str())
}

#[derive(serde::Deserialize)]
struct FrameQuery {
    path: String,
}

/// The frame of the page at `?path=` in another language, for the language
/// switch (`ui/locale.js`): `chrome::fragment` as JSON.
async fn frame_fragment(
    State(state): State<AppState>,
    Path(code): Path<String>,
    Query(query): Query<FrameQuery>,
) -> Response {
    let Some(locale) = Locale::get(&code) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let path = query.path;
    if !path.starts_with('/') || path.starts_with("//") || path.len() > FRAME_PATH_MAX {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let render = || async {
        let frame = Frame {
            locale,
            path_and_query: &path,
        };
        let works = state.pages.site.works_public.load(Ordering::Relaxed);
        Ok::<_, std::convert::Infallible>(Arc::from(chrome::fragment(&frame, works).to_string()))
    };
    let Ok(body) = state
        .pages
        .frames
        .get_or_load((locale.code(), path.clone()), render)
        .await;
    (
        [
            (CONTENT_TYPE, "application/json"),
            (CACHE_CONTROL, DYNAMIC_PAGE_CACHE),
        ],
        body.to_string(),
    )
        .into_response()
}

/// A permanent redirect (301) to `location`, a path of this site: a page
/// the renewal folded into another (02-plan §5.2).
pub fn moved(location: &str) -> Response {
    (
        StatusCode::MOVED_PERMANENTLY,
        [
            (axum::http::header::LOCATION, location.to_owned()),
            (CACHE_CONTROL, "public, max-age=3600".to_owned()),
        ],
    )
        .into_response()
}

/// A rendered document with the headers of a page rendered on request.
pub fn html(status: StatusCode, document: Markup) -> Response {
    html_cached(status, DYNAMIC_PAGE_CACHE, document)
}

/// The same with the page's own `Cache-Control`.
pub fn html_cached(status: StatusCode, cache_control: &'static str, document: Markup) -> Response {
    html_in(status, cache_control, "ko", document)
}

/// The same for a page in another language: its `Content-Language` is the
/// document's language (`ko`, `en`, `ja`, `zh-Hans`, `zh-Hant`).
pub fn html_in(
    status: StatusCode,
    cache_control: &'static str,
    language: &'static str,
    document: Markup,
) -> Response {
    (
        status,
        [
            (CONTENT_TYPE, "text/html; charset=utf-8"),
            (CONTENT_LANGUAGE, language),
            (CACHE_CONTROL, cache_control),
        ],
        document.into_string(),
    )
        .into_response()
}

async fn asset(
    State(state): State<AppState>,
    Path(file): Path<String>,
    request: Request,
) -> Response {
    let (content_type, body) = if file == state.pages.css_name {
        ("text/css; charset=utf-8", SITE_CSS)
    } else if file == state.pages.js_name {
        ("text/javascript; charset=utf-8", SITE_JS)
    } else if let Some((_, body)) = state.pages.page_js.iter().find(|(name, _)| *name == file) {
        ("text/javascript; charset=utf-8", *body)
    } else if let Some((_, body)) = state.pages.page_css.iter().find(|(name, _)| *name == file) {
        ("text/css; charset=utf-8", *body)
    } else {
        // An older or unknown name.
        return crate::fallback::not_found(&state, &request);
    };
    (
        [
            (CONTENT_TYPE, content_type),
            (CACHE_CONTROL, IMMUTABLE_ASSET_CACHE),
        ],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_bundle_the_build_writes_is_served() {
        // `PAGE_FILES` of scripts/build-ui.mjs: `name: {…}` or `"name": {…}`
        // at its first indent (an entry may spread its `libs` over lines).
        let build = include_str!("../../scripts/build-ui.mjs");
        let start = build.find("const PAGE_FILES = {").expect("PAGE_FILES");
        let block = &build[start..start + build[start..].find("\n};").expect("its end")];
        let names: Vec<&str> = block
            .lines()
            .skip(1)
            .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
            .filter_map(|line| line.trim().split_once(": {"))
            .map(|(name, _)| name.trim_matches('"'))
            .collect();
        let served: Vec<&str> = PAGE_JS.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, served);
    }

    #[test]
    fn every_page_stylesheet_the_build_writes_is_served() {
        // `PAGE_STYLES` of scripts/build-ui.mjs: `name: [...]` lines.
        let build = include_str!("../../scripts/build-ui.mjs");
        let start = build.find("const PAGE_STYLES = {").expect("PAGE_STYLES");
        let block = &build[start..start + build[start..].find("\n};").expect("its end")];
        let names: Vec<&str> = block
            .lines()
            .skip(1)
            .filter_map(|line| line.trim().split_once(": ["))
            .map(|(name, _)| name.trim_matches('"'))
            .collect();
        let served: Vec<&str> = PAGE_CSS.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, served);
    }

    #[test]
    fn asset_names_change_with_their_content() {
        assert_eq!(content_hash("a").len(), 16);
        assert_ne!(content_hash("a"), content_hash("b"));
    }
}
