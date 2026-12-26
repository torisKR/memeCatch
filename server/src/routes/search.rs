//! `POST /api/memes/semantic-search`: `app/api/memes/semantic-search/route.ts`,
//! `searchMemeReferences` (lib/meme-reference-search.server.ts) and the
//! keyword search it falls back to, `searchMemes` (lib/queries.ts) with the
//! publication gate and the presentation merge. Route id `memes-semantic-search`.
//!
//! Every answer is the keyword search, with reason `disabled` (semantic
//! search off, as in production) or `model_unavailable`. The semantic path
//! (the embedding call and `search_meme_references`) is not ported, so a
//! usable `MEME_EMBEDDING_URL` changes nothing but a warning at startup.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, RETRY_AFTER};
use axum::response::Response;
use axum::routing::post;
use serde::{Deserialize, Serialize};
use url::Url;

use super::Routes;
use super::public::csp_report::now_ms;
use super::public::js;
use super::public::rate_limit::{self, RateLimit, RateLimiter};
use super::request::{self, Json, SiteOrigin};
use crate::AppState;

const MAX_BODY_BYTES: usize = 2048;
const LIMIT: usize = 20;
const WINDOW_MS: i64 = 60_000;
/// `MemeReference`: what each result carries.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Reference {
    pub(crate) id: String,
    short_id: String,
    slug: String,
    title: String,
    summary: String,
}

/// The `fallback(reason)` result, its keys in the TypeScript's order.
#[derive(Serialize)]
struct Keyword {
    mode: &'static str,
    reason: &'static str,
    items: Vec<Reference>,
}

/// `embeddingEndpoint(env) !== null`: whether the TypeScript would try the
/// semantic path.
pub fn embedding_endpoint_usable(enabled: bool, url: Option<&str>) -> bool {
    let Some(url) = url.filter(|_| enabled).and_then(|url| Url::parse(url).ok()) else {
        return false;
    };
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    let empty = |part: Option<&str>| part.is_none_or(str::is_empty);
    url.username().is_empty()
        && url.password().is_none()
        && empty(url.query())
        && empty(url.fragment())
        && url.path() == "/v1/embeddings"
        && (url.scheme() == "https" || (url.scheme() == "http" && loopback))
}

pub fn router(state: &AppState) -> Router<AppState> {
    let routes = Routes::new(state);
    let config = &state.config;
    let site = SiteOrigin::from_site_url(&config.site_url);
    let semantic = embedding_endpoint_usable(
        config.semantic_search_enabled,
        config.embedding_url.as_deref(),
    );
    let Some(site) = site else {
        tracing::warn!(
            "NEXT_PUBLIC_SITE_URL is not an absolute URL: semantic search is not served"
        );
        return routes.build();
    };
    if semantic {
        tracing::warn!(
            "MEME_EMBEDDING_URL is set, but the semantic path is not ported: \
             the keyword search answers with model_unavailable"
        );
    }
    let reason = if config.semantic_search_enabled {
        "model_unavailable"
    } else {
        "disabled"
    };
    let limiter = Arc::new(RateLimiter::new(now_ms()));
    routes
        .add(
            "memes-semantic-search",
            "/api/memes/semantic-search",
            post(move |state: State<AppState>, request: Request| {
                search(state, site.clone(), limiter.clone(), reason, request)
            }),
        )
        .build()
}

fn answer(status: StatusCode, body: String) -> Response {
    let mut response = request::json(status, body);
    response
        .headers_mut()
        .insert(CACHE_CONTROL, "no-store".parse().expect("a header value"));
    response
}

fn error(status: StatusCode, code: &str) -> Response {
    answer(status, format!(r#"{{"error":"{code}"}}"#))
}

/// `schema.safeParse(...)`: the trimmed query and the limit (default 12).
fn parsed(payload: Option<&Json>) -> Option<(String, usize)> {
    let entries = payload?.as_object()?;
    let query = js::trim(request::property(entries, "query").and_then(Json::as_str)?);
    let limit = match request::property(entries, "limit") {
        None => 12,
        Some(Json::Number(n)) if n.fract() == 0.0 && (1.0..=20.0).contains(n) => *n as usize,
        Some(_) => return None,
    };
    (2..=120)
        .contains(&js::utf16_len(query))
        .then(|| (query.to_owned(), limit))
}

/// The in-memory limit: `None` when the request may go on.
fn limited(limiter: &RateLimiter, parts: &axum::http::request::Parts) -> Option<Response> {
    let peer = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip());
    let client = rate_limit::client_ip(&parts.headers, peer);
    let key = [b"meme-reference:", client.as_slice()].concat();
    let RateLimit::Limited { retry_after_sec } = limiter.check(key, LIMIT, WINDOW_MS, now_ms())
    else {
        return None;
    };
    let mut response = error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    response
        .headers_mut()
        .insert(RETRY_AFTER, retry_after_sec.into());
    Some(response)
}

async fn search(
    State(state): State<AppState>,
    site: SiteOrigin,
    limiter: Arc<RateLimiter>,
    reason: &'static str,
    request: Request,
) -> Response {
    let trusted = request::trusted_origin(request.headers(), &site);
    if !trusted {
        return error(StatusCode::FORBIDDEN, "invalid_origin");
    }
    let (parts, body) = request.into_parts();
    if let Some(response) = limited(&limiter, &parts) {
        return response;
    }
    let text = request::read_bounded_text(&parts.headers, body, MAX_BODY_BYTES).await;
    let payload = text.ok().and_then(|text| Json::parse(&text));
    let Some((query, limit)) = parsed(payload.as_ref()) else {
        return error(StatusCode::BAD_REQUEST, "invalid_query");
    };
    match keyword_search(&state, &query, limit).await {
        Ok(items) => {
            let body = Keyword {
                mode: "keyword",
                reason,
                items,
            };
            answer(
                StatusCode::OK,
                serde_json::to_string(&body).expect("strings serialize"),
            )
        }
        Err(failure) => {
            tracing::error!(%failure, "search_memes failed");
            error(StatusCode::SERVICE_UNAVAILABLE, "search_unavailable")
        }
    }
}

/// The same publication-eligible cards the search page offers.
pub(crate) async fn keyword_search(
    state: &AppState,
    query: &str,
    limit: usize,
) -> Result<Vec<Reference>, sqlx::Error> {
    let query = js::trim(query);
    let matches = crate::pages::search::search_memes(&state.db, query).await?;
    if matches.is_empty()
        && let Some(catalog) = crate::pages::directory::load(&state.pages, &state.db).await
    {
        // Match the same possible situations as the HTML search. Return the
        // real dictionary summary, never the imagined dialogue as evidence.
        return Ok(
            crate::pages::records::situation::find(&catalog, query, limit)
                .into_iter()
                .map(|(item, _)| Reference {
                    id: item.id.clone(),
                    short_id: item.short_id.clone(),
                    slug: item.slug.clone(),
                    title: item.title.clone(),
                    summary: item.summary.clone(),
                })
                .collect(),
        );
    }
    Ok(matches
        .into_iter()
        .take(limit)
        .map(|item| {
            let card = item.meme;
            Reference {
                id: card.id,
                short_id: card.short_id,
                slug: card.slug,
                title: card.title,
                summary: card.summary,
            }
        })
        .collect())
}

/// `CURATED_CATALOG_EQUIVALENTS` of lib/search-presentation.ts.
const EQUIVALENTS: [(&str, &str); 1] = [("oyj2021k", "6hgbgvxs")];

fn is_catalog_equivalent(short_id: &str) -> bool {
    EQUIVALENTS.iter().any(|(_, catalog)| *catalog == short_id)
}

/// `searchPresentationKey`.
pub(crate) fn presentation_key(short_id: &str) -> String {
    let mapped = EQUIVALENTS
        .iter()
        .find(|(curated, _)| *curated == short_id)
        .map(|(_, catalog)| *catalog);
    match mapped.or_else(|| is_catalog_equivalent(short_id).then_some(short_id)) {
        Some(catalog) => format!("catalog:{catalog}"),
        None => format!("short:{short_id}"),
    }
}

/// `preference`: the catalog equivalent, then a catalog row, then curated.
pub(crate) fn preference(id: &str, short_id: &str) -> u8 {
    if is_catalog_equivalent(short_id) {
        2
    } else if id.starts_with("curated-") {
        0
    } else {
        1
    }
}

/// `mergeSearchPresentationItems`: one item per key, the first of the most
/// preferred, at its own place. `ident` gives an item's id and short id.
pub(crate) fn merge_presentation<T: Clone>(
    items: &[T],
    ident: impl Fn(&T) -> (&str, &str),
) -> Vec<T> {
    let keys: Vec<String> = items
        .iter()
        .map(|item| presentation_key(ident(item).1))
        .collect();
    let rank = |item: &T| {
        let (id, short_id) = ident(item);
        preference(id, short_id)
    };
    let winner = |key: &str| {
        let mut best: Option<usize> = None;
        for (index, item) in items.iter().enumerate() {
            let better = best.is_none_or(|best| rank(item) > rank(&items[best]));
            if keys[index] == key && better {
                best = Some(index);
            }
        }
        best
    };
    let mut emitted = HashSet::new();
    items
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            winner(&keys[*index]) == Some(*index) && emitted.insert(keys[*index].clone())
        })
        .map(|(_, item)| item.clone())
        .collect()
}

#[cfg(test)]
fn merge(items: &[Reference]) -> Vec<Reference> {
    merge_presentation(items, |item| (item.id.as_str(), item.short_id.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, short_id: &str) -> Reference {
        Reference {
            id: id.to_owned(),
            short_id: short_id.to_owned(),
            slug: String::new(),
            title: String::new(),
            summary: String::new(),
        }
    }

    // Each verdict is what embeddingEndpoint of lib/meme-vector-lookup.server.ts gives.
    #[test]
    fn only_an_https_or_loopback_embeddings_url_is_usable() {
        let usable = |url| embedding_endpoint_usable(true, Some(url));
        assert!(usable("https://embed.example/v1/embeddings"));
        assert!(usable("http://127.0.0.1:3000/v1/embeddings"));
        assert!(usable("http://localhost/v1/embeddings?"));
        for refused in [
            "http://embed.example/v1/embeddings",
            "https://embed.example/v1/embeddings/",
            "https://u:p@embed.example/v1/embeddings",
            "https://embed.example/v1/embeddings?x=1",
            "https://embed.example/v1/embeddings#x",
            "not a url",
        ] {
            assert!(!usable(refused), "{refused}");
        }
        assert!(!embedding_endpoint_usable(
            false,
            Some("https://e.example/v1/embeddings")
        ));
        assert!(!embedding_endpoint_usable(true, None));
    }

    #[test]
    fn the_merge_keeps_one_item_per_key_preferring_the_catalog_equivalent() {
        let merged = merge(&[
            item("curated-a", "oyj2021k"),
            item("row-1", "abc"),
            item("row-2", "6hgbgvxs"),
            item("row-3", "abc"),
        ]);
        let ids: Vec<&str> = merged.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["row-1", "row-2"]);
    }
}
