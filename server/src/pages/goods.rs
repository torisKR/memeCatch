//! `/goods`, 밈 상품: the Coupang products of the memes in
//! `data/goods/memes.json`, cheapest first (`crate::goods`), and the small
//! block a listed meme's page shows. The page is not indexed and has no ads:
//! a shopping aid beside the dictionary, not one of its documents.

use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};

use super::document::{self, Head, ShareImage};
use super::kit::{self, Icon};
use super::{html_cached, path_and_query};
use crate::AppState;
use crate::coupang::Product;
use crate::goods::{Catalog, Group};

pub const PATH: &str = "/goods";
pub const GOODS_TTL: Duration = Duration::from_secs(300);
const CACHE: &str = "public, max-age=0, must-revalidate, s-maxage=300";
const TITLE: &str = "밈 상품 — 대란 났던 그 상품, 쿠팡 낮은 가격순";
const DESCRIPTION: &str =
    "두쫀쿠, 버터떡, 라부부처럼 밈으로 대란 난 상품을 쿠팡에서 낮은 가격순으로 모았어요.";
/// Coupang Partners asks for this notice beside its links.
pub const DISCLOSURE: &str =
    "쿠팡 파트너스 활동의 일환으로, 이에 따른 일정액의 수수료를 제공받습니다.";
/// Products a meme page shows.
const ON_MEME_PAGE: usize = 3;
const SPONSORED: &str = "sponsored nofollow noopener";

pub async fn catalog(state: &AppState) -> Catalog {
    state
        .pages
        .goods
        .get_or_load(|| crate::goods::load(&state.db))
        .await
        .inspect_err(|error| tracing::warn!(%error, "meme goods failed"))
        .unwrap_or_default()
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let catalog = catalog(&state).await;
    let site = &state.pages.site;
    let head = Head {
        title: TITLE.to_owned(),
        description: Some(DESCRIPTION.to_owned()),
        robots: Some("noindex, follow"),
        canonical: Some(PATH.to_owned()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-16" {
            h1 class="page-title" { (kit::lead(Icon::ShoppingBag, "밈 상품")) }
            p class="mt-2 text-sm text-muted" {
                "쿠팡 검색 상위 상품을 낮은 가격순으로"
                @if let Some(group) = catalog.first() { " · " (group.fetched) " 기준" }
            }
            p class="mt-1 text-xs text-muted" { (DISCLOSURE) }
            @if catalog.is_empty() {
                p class="mt-10 text-muted" { "아직 상품이 없어요." }
            }
            @for (index, group) in catalog.iter().enumerate() {
                (section(group, index == 0))
            }
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head, path_and_query(&request), main),
    )
}

/// `first`: the group above the fold, whose pictures load at once.
fn section(group: &Group, first: bool) -> Markup {
    let heading = format!("goods-{}", group.short_id);
    html! {
        section id=(group.short_id) aria-labelledby=(heading) class="mt-10 scroll-mt-20" {
            div class="flex items-center justify-between gap-3" {
                h2 id=(heading) class="text-lg font-bold [word-break:keep-all]" {
                    a class="hover:underline" href=(group.path) { (group.title) }
                }
                @if let Some(landing) = &group.landing {
                    a class="shrink-0 text-sm text-muted hover:text-foreground" href=(landing) target="_blank" rel=(SPONSORED) {
                        "쿠팡에서 더 보기"
                    }
                }
            }
            (grid(&group.products, "grid-cols-2 sm:grid-cols-4", first))
        }
    }
}

/// Product cards; the first, the cheapest, is marked so. Pictures are this
/// site's copies when there are (`goods/thumb.rs`).
fn grid(products: &[Product], columns: &str, eager: bool) -> Markup {
    html! {
        ul class=(format!("mt-3 grid gap-3 {columns}")) {
            @for (index, product) in products.iter().enumerate() {
                li {
                    a class="block h-full rounded-xl border border-border bg-surface p-2 hover:border-accent" href=(product.url) target="_blank" rel=(SPONSORED) {
                        img class="aspect-square w-full rounded-lg bg-white object-contain" src=(product.thumb.as_deref().unwrap_or(&product.image)) alt="" width="400" height="400" loading=(if eager { "eager" } else { "lazy" }) fetchpriority=[eager.then_some("high")] decoding="async" referrerpolicy="no-referrer";
                        p class="mt-2 line-clamp-2 text-sm [word-break:keep-all]" { (product.name) }
                        p class="mt-1 font-bold" { (won(product.price)) }
                        div class="mt-1 flex flex-wrap gap-1 text-xs" {
                            @if index == 0 { span class="rounded-full bg-accent-soft px-2 py-0.5 font-semibold text-accent-text" { "최저가" } }
                            @if product.deal { span class="inline-flex items-center gap-1 rounded-full bg-surface-2 px-2 py-0.5" { (kit::icon(Icon::Tag, "size-3")) "오늘 특가" } }
                            @if product.rocket { span class="rounded-full bg-surface-2 px-2 py-0.5" { "로켓배송" } }
                        }
                    }
                }
            }
        }
    }
}

fn won(price: i64) -> String {
    let digits = price.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{grouped}원")
}

/// The block of a listed meme's page: its cheapest products, or nothing.
pub async fn block(state: &AppState, short_id: &str) -> Markup {
    let catalog = catalog(state).await;
    let Some(group) = catalog.iter().find(|group| group.short_id == short_id) else {
        return html! {};
    };
    let shown = &group.products[..group.products.len().min(ON_MEME_PAGE)];
    html! {
        section aria-labelledby="meme-goods" data-detail-order="goods" {
            h2 id="meme-goods" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::ShoppingBag, "이 밈 상품")) }
            (grid(shown, "grid-cols-3", false))
            p class="mt-2 text-xs text-muted" {
                (DISCLOSURE) " "
                a class="underline underline-offset-2 hover:text-foreground" href=(format!("{PATH}#{short_id}")) { "밈 상품 더 보기" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(id: i64, price: i64, rocket: bool, deal: bool) -> Product {
        Product {
            id,
            name: format!("버터떡 {id}"),
            price,
            image: "https://ads-partners.coupang.com/i.jpg".to_owned(),
            url: format!("https://link.coupang.com/re/{id}"),
            rocket,
            thumb: None,
            deal,
        }
    }

    #[test]
    fn prices_are_grouped_by_thousands() {
        assert_eq!(won(900), "900원");
        assert_eq!(won(9_430), "9,430원");
        assert_eq!(won(1_234_567), "1,234,567원");
    }

    #[test]
    fn a_section_links_the_meme_and_marks_its_products_as_sponsored() {
        let group = Group {
            short_id: "jyz7pmvf".to_owned(),
            title: "버터떡".to_owned(),
            path: "/memes/jyz7pmvf-butter".to_owned(),
            landing: Some("https://link.coupang.com/re/search".to_owned()),
            products: vec![
                Product {
                    thumb: Some("/api/media/meme-thumbs/goods/1.jpg".to_owned()),
                    ..product(1, 9_430, true, false)
                },
                product(2, 12_000, false, true),
            ],
            fetched: "12.28 15:00".to_owned(),
        };
        let html = section(&group, true).into_string();
        assert!(html.contains(r#"href="/memes/jyz7pmvf-butter""#));
        assert_eq!(
            html.matches(r#"rel="sponsored nofollow noopener""#).count(),
            3
        );
        assert_eq!(html.matches("최저가").count(), 1);
        assert!(html.contains("오늘 특가") && html.contains("로켓배송"));
        assert!(html.find("9,430원") < html.find("12,000원"));
        // This site's copy when there is one, Coupang's link otherwise.
        assert!(html.contains(r#"src="/api/media/meme-thumbs/goods/1.jpg""#));
        assert!(html.contains(r#"src="https://ads-partners.coupang.com/i.jpg""#));
        assert_eq!(html.matches(r#"loading="eager""#).count(), 2);
        let later = section(&group, false).into_string();
        assert!(!later.contains("eager") && !later.contains("fetchpriority"));
    }
}
