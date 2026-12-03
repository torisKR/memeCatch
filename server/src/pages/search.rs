//! `GET /search` (`app/(default)/search/page.tsx`): the keyword search
//! (`search_memes`, deduplicated), the semantic
//! reference search's button, the "not caught yet" panel, the themes, and
//! this year's trending memes as the fallback and the popular terms.
//!
//! What happens in the browser is `ui/search-page.js` (its own bundle): the
//! combobox with publication-eligible suggestions, recent
//! and popular terms, the address that follows the box after 300 ms with
//! the body below the box replaced in place (`/_axum/search/body`), the
//! reference search, and the outcome events.
//!
//! A failed search read is the error document, as for /memes.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use maud::{Markup, html};
use serde_json::json;

use super::document::{self, Head, ShareImage};
use super::explore::{self, Item};
use super::labels::category_tag;
use super::meme_card::{self, CARD_COLUMNS, MIN_LISTING};
use super::{DYNAMIC_PAGE_CACHE, html, path_and_query};
use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::content_depth::{DEPTH_COLUMNS, is_listing_alias, row_is_publishable};
use crate::routes::public::explore_previews;
use crate::routes::search;
use sqlx::Row;

const DESCRIPTION: &str = "밈 이름, 초성, 기억나는 대사로 밈의 뜻과 원본을 찾아보세요.";
/// `searchMemes(q)`: 20 results; `search_memes` returns at most 50 rows.
const LIMIT: usize = 20;
const ROWS: usize = 50;
/// `getTrendingMemes(8)`, of which six are the fallback grid.
const TRENDING: usize = 8;
const FALLBACK_CARDS: usize = 6;
pub(crate) const GRID: &str = "mt-3 grid grid-cols-1 gap-4 min-[375px]:grid-cols-2 lg:grid-cols-3 lg:gap-6 max-md:pb-[calc(4.5rem+4rem+1rem)]";
const CATEGORIES: [&str; 6] = ["phrase", "dance", "song", "image", "comment", "challenge"];

fn indexable(rows: &[sqlx::postgres::PgRow], take: usize) -> Result<Vec<Item>, sqlx::Error> {
    let mut items = Vec::new();
    for row in rows {
        if items.len() == take {
            break;
        }
        if !is_listing_alias(row.try_get("short_id")?) && row_is_publishable(row)? {
            items.push(explore::query::item(row)?);
        }
    }
    Ok(items)
}

/// `search_memes(q, 50)` as `INDEXABLE_LIST_SELECT` of the public memes,
/// the indexable ones, in the function's order.
async fn rows(db: &Db, query: &str) -> Result<Vec<Item>, sqlx::Error> {
    let sql = format!(
        "select {CARD_COLUMNS}, {DEPTH_COLUMNS} from public.search_memes(p_query => $1, p_limit => $2) m \
          where m.moderation_status::text = any($3::text[])"
    );
    let query = query.to_owned();
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .bind(query)
                    .bind(ROWS as i32)
                    .bind(vec!["approved".to_owned(), "limited".to_owned()])
                    .fetch_all(tx)
                    .await
            })
        })
        .await?;
    indexable(&rows, ROWS)
}

/// `searchMemes(q, 20)`: the eligible database rows, one per
/// presentation key, the prefix widened until twenty or the end.
pub(crate) async fn search_memes(db: &Db, query: &str) -> Result<Vec<Item>, sqlx::Error> {
    let candidates = rows(db, query).await?;
    let indexed: Vec<(usize, &Item)> = candidates.iter().enumerate().collect();
    let merge = |end: usize| {
        search::merge_presentation(&indexed[..end.min(indexed.len())], |(_, item)| {
            (item.meme.id.as_str(), item.meme.short_id.as_str())
        })
    };
    let mut end = LIMIT;
    let mut merged = merge(end);
    while merged.len() < LIMIT && end < candidates.len() {
        end += LIMIT - merged.len();
        merged = merge(end);
    }
    let merged: Vec<usize> = merged.into_iter().map(|(index, _)| index).collect();
    let mut pool: Vec<Option<Item>> = candidates.into_iter().map(Some).collect();
    Ok(merged
        .into_iter()
        .filter_map(|index| pool[index].take())
        .collect())
}

/// `getTrendingMemes(8)`: this year's memes by trend. A failure is none.
pub(crate) async fn trending(db: &Db) -> Vec<Item> {
    let sql = format!(
        "select {CARD_COLUMNS}, {DEPTH_COLUMNS} from public.memes m \
          where m.moderation_status in ('approved', 'limited') \
            and m.safety_level is distinct from 'red' \
            and (m.origin_year = 2026 or m.korea_viral_year = 2026) \
          order by m.trend_score desc, m.published_at desc, m.id asc limit {}",
        meme_card::scan_limit(TRENDING)
    );
    let read = async {
        let rows = db
            .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
                Box::pin(async move { sqlx::query(sqlx::AssertSqlSafe(sql)).fetch_all(tx).await })
            })
            .await?;
        indexable(&rows, TRENDING)
    };
    read.await
        .inspect_err(|error| tracing::warn!(%error, "search trending not read"))
        .unwrap_or_default()
}

/// `qualifySearchPreviews(cards)` and the cards: a curated card keeps its
/// own contents; a failed ledger read leaves every card without a preview.
async fn render_cards(db: &Db, items: &[Item]) -> Vec<Markup> {
    let checked = items
        .iter()
        .filter(|item| !item.curated)
        .map(|item| (item.meme.id.clone(), item.contents.clone()))
        .collect();
    let previews = explore_previews::ledger_previews(db, checked)
        .await
        .inspect_err(|error| tracing::warn!(%error, "search previews not read"))
        .ok();
    explore::cards(items, previews.as_deref())
}

/// `q` as `searchParams` gives it: a single value, trimmed.
pub(crate) fn query_of(query: Option<&str>) -> String {
    let mut values = url::form_urlencoded::parse(query.unwrap_or_default().as_bytes())
        .filter(|(key, _)| key == "q")
        .map(|(_, value)| value.into_owned());
    match (values.next(), values.next()) {
        (Some(value), None) => crate::routes::public::js::trim(&value).to_owned(),
        _ => String::new(),
    }
}

/// What the page shows of the data, or `None` when the search failed.
struct Body {
    results: usize,
    trending_titles: Vec<String>,
    markup: Markup,
}

async fn body(db: &Db, query: &str, ai_available: bool) -> Option<Body> {
    let results = if query.is_empty() {
        Vec::new()
    } else {
        match search_memes(db, query).await {
            Ok(results) => results,
            Err(error) => {
                tracing::warn!(%error, "search_memes failed");
                return None;
            }
        }
    };
    let needs_fallback = query.is_empty() || results.is_empty();
    let trending = trending(db).await;
    let shown: &[Item] = if needs_fallback {
        &trending[..trending.len().min(FALLBACK_CARDS)]
    } else {
        &results
    };
    let cards = render_cards(db, shown).await;
    let markup = html! {
        @if !query.is_empty() {
            @if ai_available { (ai_search(query)) }
            @else { (reference_search(query)) }
        }
        @if !query.is_empty() && !results.is_empty() {
            section aria-label="검색 결과" class="mt-8" {
                p class="text-base text-muted" { "‘" (query) "’ 검색 결과 " span class="stat-mono" { (results.len()) } "개예요." }
                // `TrackedBlock`: ui/page.js reports the card followed (`track` drops the query).
                div data-track="search_result_click" {
                    ul class=(GRID) {
                        @for card in &cards { li class="min-w-0" { (card) } }
                    }
                }
            }
        }
        @if !query.is_empty() && results.is_empty() { (not_caught(query)) }
        @if query.is_empty() {
            (search_examples(ai_available))
            section aria-labelledby="search-themes" class="mt-6" {
                h2 id="search-themes" class="text-lg font-bold" { "분류로 찾기" }
                div class="mt-3" { (super::weekly::hub_links()) }
            }
        }
        @if needs_fallback && trending.len() >= MIN_LISTING {
            section aria-labelledby="search-trending" class="mt-8" {
                h2 id="search-trending" class="text-xl font-bold" { "오늘의 급상승" }
                ul class=(GRID) {
                    @for card in &cards { li class="min-w-0" { (card) } }
                }
            }
        }
    };
    Some(Body {
        results: results.len(),
        trending_titles: trending
            .iter()
            .map(|card| card.meme.title.clone())
            .collect(),
        markup,
    })
}

fn search_examples(ai_available: bool) -> Markup {
    let examples = [
        "중꺾마",
        "ㅇㅍㅌ",
        if ai_available {
            "당황했을 때 쓰는 짤"
        } else {
            "폼 미쳤다"
        },
    ];
    html! {
        section aria-labelledby="search-examples" class="mt-5" {
            h2 id="search-examples" class="text-sm font-semibold text-muted" { "이렇게 찾아보세요" }
            ul class="mt-2 flex flex-wrap gap-2" {
                @for term in examples {
                    li {
                        a href=(format!("/search?q={}", crate::routes::public::js::encode_uri_component(term)))
                            data-search-example=(term)
                            class="inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-3.5 text-sm font-semibold hover:border-accent hover:text-accent-text focus-visible:outline-2 focus-visible:outline-accent" { (term) }
                    }
                }
            }
        }
    }
}

fn ai_search(query: &str) -> Markup {
    let valid = (2..=120).contains(&query.encode_utf16().count());
    html! {
        section aria-labelledby="meme-ai-search-title" class="mt-4 rounded-2xl border border-border bg-surface-2 p-4" data-search-ai {
            div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-3" {
                div class="min-w-0" {
                    h2 id="meme-ai-search-title" class="font-bold" { "대사·장면·상황으로 찾기" }
                    p id="meme-ai-search-description" class="mt-0.5 text-sm text-muted" {
                        @if valid { "AI 검색을 실행하면 이 검색어를 OpenAI에 보내요." }
                        @else { "AI 검색은 검색어를 2~120자로 입력해 주세요." }
                    }
                }
                button type="button" disabled[!valid] aria-describedby="meme-ai-search-description"
                    class="inline-flex min-h-11 shrink-0 items-center justify-center rounded-xl bg-accent-strong px-4 text-sm font-bold text-white hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-50"
                    data-search-ai-button { "AI로 더 찾기" }
            }
            p role="status" aria-atomic="true" class="text-sm text-muted" data-search-ai-status {}
            div data-search-ai-results {}
        }
    }
}

/// `MemeReferenceSearch` before it is used: its button (for 2 to 120
/// UTF-16 units) and the rights note.
fn reference_search(query: &str) -> Markup {
    let units = query.encode_utf16().count();
    html! {
        section aria-label="상황에 맞는 밈" class="mt-4 rounded-2xl border border-border bg-surface p-4" data-search-reference {
            button type="button" disabled[!(2..=120).contains(&units)] class="inline-flex min-h-11 items-center justify-center rounded-full border border-border px-4 text-sm font-semibold transition-colors hover:border-accent hover:text-accent disabled:cursor-not-allowed disabled:opacity-50" { "상황·의미로 찾기" }
            p class="mt-2 text-xs text-muted" { "참고 자료이며 재사용 권한은 별도로 확인해 주세요." }
            div role="status" aria-live="polite" class="mt-3 text-sm text-muted" {}
        }
    }
}

/// `StatusPanel`'s signal: the lit dot and its colour. A missing result is
/// a still signal; waiting blinks.
#[derive(Clone, Copy)]
pub(crate) enum Tone {
    Waiting,
    Missing,
}

/// `StatusPanel` (components/status-panel.tsx) with `role="status"` and
/// `className="mt-6"`: the tone's illustration when `art`, the signal and
/// its label, the title, the description and the actions.
pub(crate) fn status_panel(
    tone: Tone,
    art: bool,
    label: &str,
    title: &str,
    description: &str,
    actions: Markup,
) -> Markup {
    let (lit, color, image) = match tone {
        Tone::Waiting => (1, "var(--safety-yellow)", "/brand/state-waiting.webp"),
        Tone::Missing => (0, "var(--accent)", "/brand/state-empty-search.webp"),
    };
    let live = matches!(tone, Tone::Waiting);
    let dot = |index: usize| {
        let on = index == lit;
        let class = if on && live {
            "h-2 w-2 rounded-full signal-live"
        } else {
            "h-2 w-2 rounded-full "
        };
        html! { span class=(class) style=(if on { format!("background-color:{color}") } else { "background-color:rgb(255 255 255 / 0.22)".to_owned() }) {} }
    };
    html! {
        div role="status" class="glass-panel relative overflow-hidden rounded-3xl px-6 py-7 text-center sm:px-8 sm:py-8 mt-6" {
            div aria-hidden="true" class="instrument-grid pointer-events-none absolute inset-0" {}
            div class="relative mx-auto max-w-md" {
                @if art {
                    img src=(image) alt="" aria-hidden="true" width="1024" height="768" loading="lazy" decoding="async" class="mx-auto mb-3 w-44 mix-blend-screen [mask-image:radial-gradient(closest-side,#000_55%,transparent_98%)] sm:w-48";
                }
                div class="inline-flex min-h-8 items-center gap-2 rounded-full bg-ink px-3 text-xs font-semibold text-white" {
                    span aria-hidden="true" class="flex items-center gap-1" { (dot(0)) (dot(1)) (dot(2)) }
                    (label)
                }
                p class="mt-4 text-xl font-extrabold tracking-tight" { (title) }
                p class="mt-1.5 text-base text-muted" { (description) }
                div class="mt-5 flex flex-wrap items-center justify-center gap-2.5" { (actions) }
            }
        }
    }
}

/// The submit link of the "not caught yet" panel.
pub(crate) fn submit_link(query: &str, text: &str) -> Markup {
    let submit = format!(
        "/submit?name={}",
        crate::routes::public::js::encode_uri_component(query)
    );
    html! {
        a rel="nofollow" class="inline-flex min-h-12 items-center justify-center rounded-full bg-accent-strong px-6 text-base font-bold text-white transition-transform active:scale-[0.97]" href=(submit) { (text) }
    }
}

fn not_caught(query: &str) -> Markup {
    html! {
        section aria-labelledby="search-empty" class="mt-5 rounded-2xl border border-border bg-surface p-5 sm:p-6" {
            h2 id="search-empty" class="break-words text-lg font-bold" { "‘" (query) "’ 검색 결과가 없어요" }
            p class="mt-1 text-sm text-muted" { "기억나는 대사 일부나 다른 이름으로 다시 검색해 보세요." }
            div class="mt-4 flex flex-wrap gap-2" {
                a href="/explore" class="inline-flex min-h-11 items-center rounded-xl bg-accent-strong px-4 text-sm font-bold text-white hover:opacity-90 focus-visible:outline-2 focus-visible:outline-accent" { "밈 목록에서 찾기" }
                a rel="nofollow" href=(format!("/submit?name={}", crate::routes::public::js::encode_uri_component(query)))
                    class="inline-flex min-h-11 items-center rounded-xl border border-border px-4 text-sm font-semibold hover:border-accent hover:text-accent-text focus-visible:outline-2 focus-visible:outline-accent" { "이 밈 제보하기" }
            }
        }
    }
}

/// `SearchInput` as the server renders it (closed), with what the script
/// needs: the popular terms and the category tags of suggestions. `copy` is
/// the edition's `SearchInputCopy` (`None`: the Korean one), the label and
/// placeholder written here and the rest given to the script.
pub(crate) fn input(query: &str, popular: &[String], copy: Option<&serde_json::Value>) -> Markup {
    let config = match copy {
        Some(copy) => json!({ "popular": popular, "query": query, "copy": copy }),
        None => json!({ "popular": popular, "query": query }),
    };
    let text = |key: &str, korean: &'static str| {
        copy.and_then(|copy| copy[key].as_str())
            .unwrap_or(korean)
            .to_owned()
    };
    html! {
        div class="relative mt-5" {
            div class="relative" data-search-box=(config) {
                form role="search" {
                    label for="search-q" class="sr-only" { (text("label", "밈 검색")) }
                    @if copy.is_none() {
                        div class="flex min-h-14 items-center gap-1 rounded-2xl border border-border bg-surface p-1.5 shadow-sm focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/25 sm:gap-2" {
                            svg viewBox="0 0 24 24" aria-hidden="true" class="ml-2.5 size-5 shrink-0 text-muted" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" {
                                circle cx="11" cy="11" r="7" {}
                                path d="m20 20-3.5-3.5" {}
                            }
                            input id="search-q" name="q" type="search" value=(query) placeholder="밈 이름, 초성, 기억나는 대사" autocomplete="off" enterkeyhint="search" role="combobox" aria-expanded="false" aria-controls="search-suggest-listbox" aria-haspopup="listbox" aria-autocomplete="list" class="min-h-11 min-w-0 flex-1 bg-transparent px-1.5 text-base outline-none [&::-webkit-search-cancel-button]:appearance-none";
                            a href="/search" aria-label="검색어 지우기" hidden[query.is_empty()] class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg text-muted hover:bg-surface-2 hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent" data-search-clear {
                                svg viewBox="0 0 24 24" aria-hidden="true" class="size-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" { path d="m6 6 12 12M18 6 6 18" {} }
                            }
                            button type="submit" class="min-h-11 shrink-0 rounded-xl bg-accent-strong px-3.5 text-sm font-bold text-white hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent sm:px-5" { "검색" }
                        }
                    } @else {
                        div class="relative" {
                            svg viewBox="0 0 24 24" aria-hidden="true" class="pointer-events-none absolute left-4 top-1/2 h-5 w-5 -translate-y-1/2 text-muted" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" {
                                circle cx="11" cy="11" r="7" {}
                                path d="m20 20-3.5-3.5" {}
                            }
                            input id="search-q" name="q" type="search" value=(query) placeholder=(text("placeholder", "무슨 밈인지 검색해보세요")) autocomplete="off" enterkeyhint="search" autofocus[query.is_empty()] role="combobox" aria-expanded="false" aria-controls="search-suggest-listbox" aria-haspopup="listbox" aria-autocomplete="list" class="h-14 w-full rounded-2xl border border-border bg-surface pl-12 pr-4 text-base shadow-sm outline-none transition-[border-color,box-shadow] duration-200 focus:border-accent focus:ring-4 focus:ring-accent/20";
                        }
                    }
                }
                template data-search-tags {
                    @for category in CATEGORIES {
                        @if let Some(tag) = category_tag(category, "shrink-0") { span data-category=(category) { (tag) } }
                    }
                }
            }
        }
    }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let query = query_of(request.uri().query());
    let Some(body) = body(&state.db, &query, search::ai_search_available(&state)).await else {
        return super::error::response(&state.pages.site, super::path_and_query(&request));
    };
    let site = &state.pages.site;
    let head = Head {
        title: "검색".to_owned(),
        description: Some(DESCRIPTION.to_owned()),
        canonical: Some("/search".to_owned()),
        robots: Some("noindex, follow"),
        image: Some(ShareImage::site_default(site)),
        script: Some("search-page"),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-14 pt-6" data-search-page=(json!({ "query": query, "results": body.results })) {
            h1 class="page-title" { "밈 검색" }
            p class="page-lede" { "기억나는 말 한마디로 밈의 뜻과 원본을 찾아보세요." }
            (input(&query, &body.trending_titles, None))
            p class="sr-only" role="status" aria-atomic="true" data-search-progress {}
            div data-search-content { (body.markup) }
        }
    };
    html(
        StatusCode::OK,
        document::page(site, &head, path_and_query(&request), main),
    )
}

/// `GET /_axum/search/body?q=`: what follows the box for that query, and
/// the result count the outcome events report.
pub async fn body_fragment(State(state): State<AppState>, request: Request) -> Response {
    let query = query_of(request.uri().query());
    match body(&state.db, &query, search::ai_search_available(&state)).await {
        Some(body) => fragment(body.results, body.markup),
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// The same eligible results, capped for the search combobox.
pub async fn suggestions(State(state): State<AppState>, request: Request) -> Response {
    let query = query_of(request.uri().query());
    let items = if query.is_empty() || query.encode_utf16().count() > 64 {
        Vec::new()
    } else {
        match search_memes(&state.db, &query).await {
            Ok(items) => items,
            Err(error) => {
                tracing::warn!(%error, "search suggestions failed");
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
        }
    };
    axum::Json(
        items
            .into_iter()
            .take(6)
            .map(|item| {
                let meme = item.meme;
                json!({ "short_id": meme.short_id, "title": meme.title, "summary": meme.summary,
            "category": meme.category, "href": meme.path() })
            })
            .collect::<Vec<_>>(),
    )
    .into_response()
}

/// The in-place body as `ui/search-page.js` reads it.
pub(crate) fn fragment(results: usize, markup: Markup) -> Response {
    let payload = json!({ "results": results, "html": markup.into_string() });
    (
        [
            (CONTENT_TYPE, "application/json"),
            (CACHE_CONTROL, DYNAMIC_PAGE_CACHE),
        ],
        payload.to_string(),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_query_is_one_trimmed_value() {
        assert_eq!(query_of(Some("q=%20%EB%B0%88%20")), "밈");
        assert_eq!(query_of(Some("q=a&q=b")), "");
        assert_eq!(query_of(None), "");
        assert_eq!(query_of(Some("q=+")), "");
    }
}
