//! Batch B1: the static documents (`docs/axum-migration/UI-PLAN.md`). They
//! carry `Cache-Control: s-maxage=31536000`. Route ids `page-contact`,
//! `page-editorial`, `page-guides`, `page-guide`, `page-privacy`, `page-terms`,
//! `page-offline`, `page-missing-meme` and (B2) `page-originals`.

pub mod contact;
pub mod editorial;
pub mod en_guides;
pub mod en_trust;
pub mod guides;
pub mod originals;
pub mod privacy;
pub mod terms;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};

use super::dates;
use super::document::{self, Head, ShareImage, Site};
use super::{html_cached, not_found, path_and_query};
use crate::AppState;

/// The date displayed on a document, reused as its sitemap lastmod.
pub fn revised_on(path: &str) -> Option<&'static str> {
    match path {
        "/about" => Some(super::about::REVISED_ON),
        "/contact" => Some(contact::REVISED_ON),
        "/editorial" => Some(editorial::REVISED_ON),
        "/privacy" => Some(privacy::REVISED_ON),
        "/terms" => Some(terms::REVISED_ON),
        "/guides" => Some(guides::LIST_REVISED_ON),
        en_guides::INDEX_PATH => Some(en_guides::LIST_REVISED_ON),
        "/en/about" | "/en/editorial" | "/en/contact" | "/en/privacy" | "/en/terms" => {
            Some(en_trust::REVISED_ON)
        }
        _ if path.starts_with("/en/guides/") => {
            en_guides::revised_on(path.strip_prefix("/en/guides/")?)
        }
        _ => guides::revised_on(path.strip_prefix("/guides/")?),
    }
}

fn document_date(date: &str) -> Markup {
    let readable = dates::korean_date(dates::parse(date).expect("valid document date"));
    html! { time datetime=(date) { (readable) } }
}

pub(super) fn revision_date(date: &str) -> Markup {
    html! { "개정일 " (document_date(date)) }
}

/// `Cache-Control` of a static document.
pub const PRERENDERED_PAGE_CACHE: &str = "s-maxage=31536000";

/// The head of a page that sets `koreanPageShare`: its canonical, its share
/// card with the site image, and the four alternate locales when asked.
fn korean_share(
    site: &Site,
    title: &str,
    description: &str,
    path: &str,
    alternate_locales: bool,
) -> Head {
    Head {
        title: title.to_owned(),
        description: Some(description.to_owned()),
        canonical: Some(path.to_owned()),
        image: Some(ShareImage::site_default(site)),
        alternate_locales,
        ..Head::default()
    }
}

/// A prerendered Korean page with the frame around it.
fn respond(state: &AppState, request: &Request, head: Head, main: Markup) -> Response {
    let document = document::page(&state.pages.site, &head, path_and_query(request), main);
    html_cached(StatusCode::OK, PRERENDERED_PAGE_CACHE, document)
}

/// `GET /offline` (`app/(default)/offline/page.tsx`): the page the service
/// worker shows when a navigation fails. No share tags of its own, so the
/// layout's card.
pub async fn offline(State(state): State<AppState>, request: Request) -> Response {
    let head = Head {
        title: "오프라인".to_owned(),
        description: Some("네트워크 연결이 끊겨 있어요. 연결 후 다시 시도해 주세요.".to_owned()),
        robots: Some("noindex, nofollow"),
        site_card: true,
        ..Head::default()
    };
    respond(&state, &request, head, offline_main())
}

/// `GET /missing-public-meme`: the rewrite target `proxy.ts` uses for a
/// missing meme, asked for directly: the 404 document of a missing meme
/// (`not_found.rs`).
pub async fn missing_public_meme(State(state): State<AppState>, request: Request) -> Response {
    not_found::response(&state.pages.site, path_and_query(&request))
}

fn offline_main() -> Markup {
    html! {
        main class="mx-auto flex min-h-[60dvh] max-w-site flex-col items-center justify-center px-4 py-16 text-center" {
            div class="w-full max-w-md rounded-2xl border border-border bg-surface px-6 py-10 shadow-sm" {
                span class="mx-auto flex h-14 w-14 items-center justify-center rounded-full bg-accent-soft text-accent" {
                    svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                        line x1="2" y1="2" x2="22" y2="22" {}
                        path d="M8.5 16.5a5 5 0 0 1 7 0" {}
                        path d="M2 8.82a15 15 0 0 1 4.17-2.65" {}
                        path d="M10.66 5c4.01-.36 8.14.9 11.34 3.76" {}
                        path d="M16.85 11.25a10 10 0 0 1 2.22 1.68" {}
                        path d="M5 13a10 10 0 0 1 5.24-2.76" {}
                        line x1="12" y1="20" x2="12.01" y2="20" {}
                    }
                }
                h1 class="mt-5 text-2xl font-extrabold tracking-tight" { "지금은 오프라인이에요" }
                p class="mt-3 text-base leading-relaxed text-muted" { "네트워크 연결이 끊겨 페이지를 불러오지 못했어요. 연결 상태를 확인한 뒤 다시 시도해 주세요." }
                a href="/" class="mt-6 inline-flex items-center justify-center rounded-full bg-accent-soft px-5 py-2.5 text-sm font-semibold text-accent" { "다시 시도하기" }
            }
        }
    }
}
