//! `GET /collections`: the category hubs (`hubs.rs`), the timeline and the
//! editorial lists that meet the rule of 02-plan §5. `GET
//! /collections/{slug}`: a hub, a list, or a permanent redirect for the
//! lists the renewal folded into other pages (02-plan §5.2).
//!
//! A list stays only while it has an editorial introduction of 400
//! characters and eight public memes; until then it is `noindex`, linked
//! from nowhere and left out of the sitemap.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::html;
use serde::Deserialize;

use super::cache::{Freshness, Keyed};
use super::document::{self, Head, ShareImage};
use super::kit::{self, Icon};
use super::meme_card::{self, CardMeme};
use super::{html_cached, hubs, json_ld, path_and_query};
use crate::AppState;
use crate::db::Db;

const COLLECTIONS_JSON: &str = include_str!("../../i18n/collections.json");
const INDEX_TITLE: &str = "밈 분류 — 유행어·챌린지·밈송·짤";
const WORKS_TITLE: &str = "작품에서 나온 밈";
const INDEX_DESCRIPTION: &str = "유행어·줄임말, 챌린지, 밈송, 짤·장면 네 분류와 연도별 연표로 밈캐치의 공개 밈을 찾아보세요. 분류마다 편집 소개와 출처, 연대별 목록이 있습니다.";
/// The `Cache-Control` of the index.
const INDEX_CACHE: &str = "s-maxage=3600, stale-while-revalidate=31532400";
/// The `Cache-Control` of a list: a day at the CDN.
const LIST_CACHE: &str = "s-maxage=86400, stale-while-revalidate=31449600";
/// `LIMIT`: the indexable memes a list links.
const LIMIT: usize = 48;
/// A list stays with an introduction this long and this many memes.
const MIN_INTRO_CHARS: usize = 400;
const MIN_MEMES: usize = 8;
// A list is read again after five minutes, or at once after a catalogue
// edit (`pages::expire_catalog`).
pub const LIST_TTL: Duration = Duration::from_secs(300);
// Four hubs of up to 400 lines and three lists of 48 cards.
pub const LIST_MAX_BYTES: usize = 4 * 1024 * 1024;
/// The lists folded into other pages, and where they went (02-plan §5.2).
const MOVED: [(&str, &str); 6] = [
    ("latest", "/weekly"),
    ("classic", "/timeline#y1990s"),
    ("2000s", "/timeline#y2000s"),
    ("2010s", "/timeline#y2010s"),
    ("2020s", "/timeline#y2020s"),
    ("phrase", "/slang"),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
enum Filter {
    Beginner,
    Keywords { terms: Vec<String> },
}

/// `CollectionDef`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    slug: String,
    title: String,
    description: String,
    intro: String,
    filter: Filter,
    explore_query: String,
}

impl Collection {
    /// Whether the introduction is long enough for the list to stay.
    fn introduced(&self) -> bool {
        hubs::prose_chars(&self.intro) >= MIN_INTRO_CHARS
    }
}

#[derive(Deserialize)]
struct Catalog {
    collections: Vec<Collection>,
}

static CATALOG: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(COLLECTIONS_JSON).expect("i18n/collections.json parses"));

/// The slugs under `/collections/` the sitemap lists: the hubs there and
/// the lists that may stay.
pub(crate) fn slugs() -> impl Iterator<Item = &'static str> {
    let hubs = hubs::all()
        .iter()
        .filter_map(|hub| hub.path.strip_prefix("/collections/"));
    let lists = CATALOG
        .collections
        .iter()
        .filter(|collection| collection.introduced())
        .map(|collection| collection.slug.as_str());
    hubs.chain(lists)
}

fn find(slug: &str) -> Option<&'static Collection> {
    CATALOG
        .collections
        .iter()
        .find(|collection| collection.slug == slug)
}

/// The title of the collection or hub `slug`, for the meme page's context nav.
pub fn collection_title(slug: &str) -> Option<&'static str> {
    find(slug)
        .map(|collection| collection.title.as_str())
        .or_else(|| hubs::find(slug).map(|hub| hub.title.as_str()))
}

/// The lists and hubs by slug, cached.
pub type Lists = Keyed<&'static str, Arc<Vec<CardMeme>>>;

pub fn lists(freshness: &Freshness) -> Lists {
    Keyed::new(
        LIST_TTL,
        LIST_MAX_BYTES,
        |cards| {
            cards
                .iter()
                .map(|card| card.title.len() + card.summary.len() + 256)
                .sum()
        },
        freshness,
    )
}

pub async fn index(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let works = super::works::has_public_hub(&state).await;
    let head = Head {
        title: INDEX_TITLE.to_owned(),
        description: Some(INDEX_DESCRIPTION.to_owned()),
        canonical: Some("/collections".to_owned()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let lists: Vec<&Collection> = CATALOG
        .collections
        .iter()
        .filter(|collection| collection.introduced())
        .collect();
    let mut items: Vec<(String, String)> = hubs::all()
        .iter()
        .map(|hub| (hub.title.clone(), hub.path.clone()))
        .collect();
    items.push(("한국 밈 연표".to_owned(), "/timeline".to_owned()));
    if works {
        items.push((WORKS_TITLE.to_owned(), super::works::INDEX_PATH.to_owned()));
    }
    items.extend(lists.iter().map(|collection| {
        (
            collection.title.clone(),
            format!("/collections/{}", collection.slug),
        )
    }));
    let main = html! {
        main class="mx-auto max-w-3xl px-4 pb-16 pt-8" {
            (json_ld::collection_page(site, INDEX_TITLE, Some(INDEX_DESCRIPTION), "/collections", items.len(), 0, &items))
            nav aria-label="브레드크럼" class="text-sm text-muted" {
                a class="hover:text-foreground" href="/" { "홈" }
                " " span aria-hidden="true" { "›" } " 분류"
            }
            h1 class="page-title mt-3" { (kit::lead(Icon::Compass, "분류로 찾기")) }
            p class="page-lede" { "밈을 쓰임새에 따라 네 갈래로 나눴습니다. 연대별로 장면을 둘러보고 각 밈의 유래와 출처를 확인하세요." }
            ul class="mt-8 divide-y divide-border border-y border-border" {
                @for hub in hubs::all() {
                    li {
                        a href=(hub.path) class="group flex min-h-20 flex-col justify-center gap-1 py-4" {
                            span class="text-lg font-bold group-hover:text-accent-text" { (hub.title) }
                            span class="text-sm leading-6 text-muted" { (hub.description) }
                        }
                    }
                }
                li {
                    a href="/timeline" class="group flex min-h-20 flex-col justify-center gap-1 py-4" {
                        span class="text-lg font-bold group-hover:text-accent-text" { "한국 밈 연표" }
                        span class="text-sm leading-6 text-muted" { "1990년대 PC통신부터 2020년대 숏폼까지, 연대 소개와 해마다 공개한 밈을 한 줄씩 정리했습니다." }
                    }
                }
                @if works {
                    li {
                        a href=(super::works::INDEX_PATH) class="group flex min-h-20 flex-col justify-center gap-1 py-4" {
                            span class="text-lg font-bold group-hover:text-accent-text" { (WORKS_TITLE) }
                            span class="text-sm leading-6 text-muted" { "영화·드라마·예능마다 작품 정보와 거기서 나온 밈을 모았습니다." }
                        }
                    }
                }
                @for collection in &lists {
                    li {
                        a href=(format!("/collections/{}", collection.slug)) class="group flex min-h-20 flex-col justify-center gap-1 py-4" {
                            span class="text-lg font-bold group-hover:text-accent-text" { (collection.title) }
                            span class="text-sm leading-6 text-muted" { (collection.description) }
                        }
                    }
                }
            }
        }
    };
    let document = document::page(site, &head, path_and_query(&request), main);
    html_cached(StatusCode::OK, INDEX_CACHE, document)
}

/// The `where` and `order by` of `loadMemes` for a filter, and the values
/// it binds. Built from constants and the terms of the catalog only.
fn query(filter: &Filter) -> (String, &'static str, Vec<String>) {
    let mut binds = Vec::new();
    let condition = match filter {
        Filter::Beginner => "m.difficulty::text = 'beginner'".to_owned(),
        Filter::Keywords { terms } => {
            let mut any = Vec::new();
            for term in terms {
                binds.push(format!("%{term}%"));
                let n = binds.len();
                any.extend(
                    ["title", "summary", "origin"].map(|column| format!("m.{column} ilike ${n}")),
                );
            }
            format!("({})", any.join(" or "))
        }
    };
    (
        format!("m.moderation_status = 'approved' and {condition}"),
        "m.trend_score desc",
        binds,
    )
}

async fn read(db: &Db, filter: &'static Filter) -> Result<Arc<Vec<CardMeme>>, sqlx::Error> {
    let (condition, order, binds) = query(filter);
    let order = format!("{order}, m.id desc");
    let mut cards = meme_card::indexable(
        db,
        &condition,
        &order,
        meme_card::scan_limit(LIMIT),
        LIMIT,
        binds,
    )
    .await?;
    // `hasPublicListing`.
    if cards.len() < meme_card::MIN_LISTING {
        cards.clear();
    }
    Ok(Arc::new(cards))
}

pub async fn list(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    if let Some((_, location)) = MOVED.iter().find(|(moved, _)| *moved == slug) {
        return super::moved(location);
    }
    if let Some(hub) = hubs::find(&slug).filter(|hub| hub.path == format!("/collections/{slug}")) {
        return hubs::page(&state, hub, path_and_query(&request)).await;
    }
    let Some(collection) = find(&slug) else {
        return super::not_found::response(&state.pages.site, super::path_and_query(&request));
    };
    let loaded = state
        .pages
        .collections
        .get_or_load(collection.slug.as_str(), || {
            read(&state.db, &collection.filter)
        })
        .await;
    let cards = match loaded {
        Ok(cards) => cards,
        Err(error) => {
            tracing::warn!(%error, slug, "collection read failed");
            return super::error::response(&state.pages.site, super::path_and_query(&request));
        }
    };
    let site = &state.pages.site;
    let path = format!("/collections/{}", collection.slug);
    let stays = collection.introduced() && cards.len() >= MIN_MEMES;
    let head = Head {
        title: collection.title.clone(),
        description: Some(collection.description.clone()),
        canonical: Some(path.clone()),
        robots: (!stays).then_some("noindex, follow"),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let items: Vec<(String, String)> = cards
        .iter()
        .take(10)
        .map(|card| (card.title.clone(), card.path()))
        .collect();
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-14 pt-8" {
            @if stays {
                (json_ld::collection_page(site, &collection.title, Some(&collection.description), &path, cards.len(), 0, &items))
            }
            nav aria-label="브레드크럼" class="text-sm text-muted" {
                a class="hover:text-foreground" href="/" { "홈" }
                " " span aria-hidden="true" { "›" } " "
                a class="hover:text-foreground" href="/collections" { "분류" }
            }
            h1 class="mt-2 text-3xl font-extrabold tracking-tight" { (collection.title) }
            p class="mt-3 max-w-2xl text-base leading-relaxed text-muted" { (collection.description) }
            details class="mt-3 max-w-2xl" {
                summary class="inline-flex min-h-11 cursor-pointer items-center font-semibold text-accent-text" { "이 모음의 배경과 선정 기준" (kit::icon(Icon::ChevronRight, "size-4")) }
                p class="mt-2 leading-7" { (collection.intro) }
            }
            @if !cards.is_empty() {
                @if cards.len() > 1 { div class="mt-5" { (kit::deck_button("ko")) } }
                (meme_card::grid("mt-8 grid grid-cols-2 gap-4 lg:grid-cols-3 lg:gap-6", cards.iter().enumerate().map(|(index, card)| {
                    meme_card::card(card, Some(&context_href(collection, &cards, index)))
                })))
                div class="mt-8" {
                    (kit::chip_link(Icon::Compass, &explore_href(collection), "탐색에서 더 보기"))
                }
            }
            section aria-labelledby="other-hubs" class="mt-12" {
                h2 id="other-hubs" class="text-lg font-bold" { (kit::lead(Icon::Compass, "분류로 찾기")) }
                div class="mt-3" { (super::weekly::hub_links()) }
            }
        }
    };
    let document = document::page(site, &head, path_and_query(&request), main);
    html_cached(StatusCode::OK, LIST_CACHE, document)
}

fn explore_href(collection: &Collection) -> String {
    if collection.explore_query.is_empty() {
        "/explore".to_owned()
    } else {
        format!("/explore?{}", collection.explore_query)
    }
}

/// The card's link with the list as its context: `ctx`, `prev`, `next`, `i`
/// and `total`, serialized as `URLSearchParams` does.
fn context_href(collection: &Collection, cards: &[CardMeme], index: usize) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.append_pair("ctx", &collection.slug);
    if let Some(prev) = index.checked_sub(1).and_then(|prev| cards.get(prev)) {
        query.append_pair("prev", &prev.path());
    }
    if let Some(next) = cards.get(index + 1) {
        query.append_pair("next", &next.path());
    }
    query.append_pair("i", &(index + 1).to_string());
    query.append_pair("total", &cards.len().to_string());
    format!("{}?{}", cards[index].path(), query.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_lists_and_hubs_do_not_overlap_the_remaining_lists() {
        for (slug, _) in MOVED {
            assert!(find(slug).is_none(), "{slug}");
            assert!(hubs::find(slug).is_none_or(|hub| hub.path == "/slang"));
        }
        assert_eq!(
            slugs().collect::<Vec<_>>(),
            ["challenge", "song", "image"],
            "lists without a 400-character introduction are not in the sitemap"
        );
    }

    #[test]
    fn a_keyword_list_binds_each_term_once_for_three_columns() {
        let (condition, _, binds) = query(&find("game").unwrap().filter);
        assert_eq!(binds.len(), 8);
        assert!(condition.contains("m.title ilike $8 or m.summary ilike $8 or m.origin ilike $8"));
        assert!(condition.starts_with("m.moderation_status = 'approved' and "));
    }
}
