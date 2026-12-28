//! 밈 상품: the memes of `data/goods/memes.json`, the Coupang products kept
//! for each in `public.meme_goods`, and the refresh the scheduler runs
//! (`/api/cron/goods-refresh`). Pages read the rows; only the refresh calls
//! Coupang, so a page view never spends the API's call limit.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use serde::Deserialize;
use sqlx::Row;

use crate::AppState;
use crate::coupang::{self, Product};
use crate::db::{Db, DbIdentity, IdentityOptions};

mod thumb;

/// Products a meme keeps, cheapest first.
pub const KEPT: usize = 4;
/// Between two Coupang calls: well under its per-minute limit.
const PAUSE: Duration = Duration::from_millis(3500);

/// A curated meme: its search keyword, and the words one of which a
/// product's name must hold to count as this meme's product.
#[derive(Deserialize)]
pub struct Entry {
    pub meme: String,
    pub keyword: String,
    pub must: Vec<String>,
}

/// In the order the page lists them: the most recent 대란 first.
pub static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/goods/memes.json"))
        .expect("data/goods/memes.json is a list of {meme, keyword, must}")
});

/// A meme's kept products as the pages show them.
pub struct Group {
    pub short_id: String,
    pub title: String,
    pub path: String,
    pub landing: Option<String>,
    pub products: Vec<Product>,
    /// `MM.DD HH:MI`, Seoul time.
    pub fetched: String,
}

pub type Catalog = Arc<Vec<Group>>;

fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The products of `found` and of today's `deals` whose name holds one of
/// `must`, each once (a deal keeps its mark), cheapest first, at most `KEPT`.
pub fn pick(found: Vec<Product>, deals: &[Product], must: &[String]) -> Vec<Product> {
    let must: Vec<String> = must.iter().map(|word| compact(word)).collect();
    let deal_ids: HashSet<i64> = deals.iter().map(|deal| deal.id).collect();
    let mut seen = HashSet::new();
    let mut picked: Vec<Product> = deals
        .iter()
        .cloned()
        .map(|deal| Product { deal: true, ..deal })
        .chain(found.into_iter().map(|product| Product {
            deal: deal_ids.contains(&product.id),
            ..product
        }))
        .filter(|product| {
            let name = compact(&product.name);
            must.iter().any(|word| name.contains(word.as_str()))
        })
        .filter(|product| seen.insert(product.id))
        .collect();
    picked.sort_by_key(|product| product.price);
    picked.truncate(KEPT);
    picked
}

pub struct Report {
    pub updated: usize,
    /// Coupang refused for its call limit; the rest waits for the next run.
    pub limited: bool,
}

/// Searches each curated meme once and replaces its row. A failed search
/// keeps the row it had; `None` when the Coupang keys are not configured.
pub async fn refresh(state: &AppState) -> Option<Report> {
    let keys = state.config.coupang.as_ref()?;
    let deals = match coupang::goldbox(&state.outbound, keys).await {
        Ok(deals) => deals,
        Err(coupang::Error::Limited) => {
            return Some(Report {
                updated: 0,
                limited: true,
            });
        }
        Err(coupang::Error::Failed) => Vec::new(),
    };
    let mut pictures = kept_pictures(&state.db).await.unwrap_or_else(|error| {
        tracing::warn!(%error, "meme_goods pictures unread");
        HashMap::new()
    });
    let mut updated = 0;
    for entry in ENTRIES.iter() {
        tokio::time::sleep(PAUSE).await;
        match coupang::search(&state.outbound, keys, &entry.keyword).await {
            Ok((found, landing)) => {
                let products = pick(found, &deals, &entry.must);
                let products = with_pictures(state, products, &mut pictures).await;
                match save(&state.db, entry, landing, &products).await {
                    Ok(()) => updated += 1,
                    Err(error) => {
                        tracing::warn!(%error, meme = %entry.meme, "meme_goods save failed")
                    }
                }
            }
            Err(coupang::Error::Limited) => {
                return Some(Report {
                    updated,
                    limited: true,
                });
            }
            Err(coupang::Error::Failed) => {
                tracing::warn!(meme = %entry.meme, "coupang search failed");
            }
        }
    }
    let curated: Vec<String> = ENTRIES.iter().map(|entry| entry.meme.clone()).collect();
    if let Err(error) = prune(&state.db, curated).await {
        tracing::warn!(%error, "meme_goods prune failed");
    }
    Some(Report {
        updated,
        limited: false,
    })
}

const SAVE: &str = "insert into public.meme_goods \
    (meme_short_id, keyword, landing_url, products, fetched_at) \
    values ($1, $2, $3, ($4::text)::jsonb, now()) \
    on conflict (meme_short_id) do update set keyword = excluded.keyword, \
    landing_url = excluded.landing_url, products = excluded.products, \
    fetched_at = excluded.fetched_at";

async fn save(
    db: &Db,
    entry: &Entry,
    landing: Option<String>,
    products: &[Product],
) -> Result<(), sqlx::Error> {
    let meme = entry.meme.clone();
    let keyword = entry.keyword.clone();
    let products = serde_json::to_string(products).unwrap_or_else(|_| "[]".to_owned());
    db.with_identity(
        &DbIdentity::service_role(),
        IdentityOptions::default(),
        |tx| {
            Box::pin(async move {
                sqlx::query(SAVE)
                    .bind(meme)
                    .bind(keyword)
                    .bind(landing)
                    .bind(products)
                    .execute(tx)
                    .await
                    .map(|_| ())
            })
        },
    )
    .await
}

/// Rows of memes taken out of the list go.
/// The pictures the kept rows already have, by product id.
async fn kept_pictures(db: &Db) -> Result<HashMap<i64, String>, sqlx::Error> {
    let rows = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query("select products::text as products from public.meme_goods")
                        .fetch_all(tx)
                        .await
                })
            },
        )
        .await?;
    Ok(rows
        .iter()
        .filter_map(|row| serde_json::from_str::<Vec<Product>>(row.get("products")).ok())
        .flatten()
        .filter_map(|product| product.thumb.map(|thumb| (product.id, thumb)))
        .collect())
}

/// `products`, each with this site's picture: one it has, or one made now
/// (`thumb.rs`). A product whose picture fails keeps Coupang's link only.
async fn with_pictures(
    state: &AppState,
    products: Vec<Product>,
    pictures: &mut HashMap<i64, String>,
) -> Vec<Product> {
    let mut pictured = Vec::with_capacity(products.len());
    for product in products {
        let thumb = match pictures.get(&product.id) {
            Some(path) => Some(path.clone()),
            None => thumb::store(state, &product)
                .await
                .then(|| thumb::path(product.id)),
        };
        if let Some(path) = &thumb {
            pictures.insert(product.id, path.clone());
        }
        pictured.push(Product { thumb, ..product });
    }
    pictured
}

async fn prune(db: &Db, curated: Vec<String>) -> Result<(), sqlx::Error> {
    db.with_identity(
        &DbIdentity::service_role(),
        IdentityOptions::default(),
        |tx| {
            Box::pin(async move {
                sqlx::query("delete from public.meme_goods where meme_short_id <> all($1::text[])")
                    .bind(curated)
                    .execute(tx)
                    .await
                    .map(|_| ())
            })
        },
    )
    .await
}

const LOAD: &str = "select g.meme_short_id, m.slug, m.title, g.landing_url, \
    g.products::text as products, \
    to_char(g.fetched_at at time zone 'Asia/Seoul', 'MM.DD HH24:MI') as fetched \
    from public.meme_goods g join public.memes m on m.short_id = g.meme_short_id \
    where m.moderation_status = 'approved' and jsonb_array_length(g.products) > 0 \
    order by array_position($1::text[], g.meme_short_id)";

/// The groups of public memes that have products, in the list's order.
pub async fn load(db: &Db) -> Result<Catalog, sqlx::Error> {
    let order: Vec<String> = ENTRIES.iter().map(|entry| entry.meme.clone()).collect();
    let rows = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| Box::pin(async move { sqlx::query(LOAD).bind(order).fetch_all(tx).await }),
        )
        .await?;
    let mut groups = Vec::new();
    for row in rows {
        let short_id: String = row.try_get("meme_short_id")?;
        let slug: String = row
            .try_get::<Option<String>, _>("slug")?
            .unwrap_or_default();
        let products: String = row.try_get("products")?;
        let Ok(products) = serde_json::from_str::<Vec<Product>>(&products) else {
            continue;
        };
        groups.push(Group {
            path: crate::pages::community::meme_path(&short_id, &slug),
            short_id,
            title: row.try_get("title")?,
            landing: row.try_get("landing_url")?,
            products,
            fetched: row.try_get("fetched")?,
        });
    }
    Ok(Arc::new(groups))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product(id: i64, name: &str, price: i64) -> Product {
        Product {
            id,
            name: name.to_owned(),
            price,
            image: "https://ads-partners.coupang.com/i.jpg".to_owned(),
            url: format!("https://link.coupang.com/re/{id}"),
            rocket: false,
            thumb: None,
            deal: false,
        }
    }

    #[test]
    fn every_curated_meme_is_listed_once_with_a_keyword_and_words() {
        let mut seen = HashSet::new();
        for entry in ENTRIES.iter() {
            assert!(seen.insert(entry.meme.as_str()), "{} twice", entry.meme);
            assert_eq!(entry.meme.len(), 8, "{} is a short id", entry.meme);
            assert!(!entry.keyword.trim().is_empty());
            assert!(entry.must.iter().all(|word| !word.trim().is_empty()));
            assert!(!entry.must.is_empty());
        }
        assert!(ENTRIES.len() >= 10);
    }

    #[test]
    fn only_named_products_count_cheapest_first_and_deals_keep_their_mark() {
        let found = vec![
            product(1, "요거트 젤라또", 11_900),
            product(2, "요아정 벌집꿀 허니콤", 19_500),
            product(3, "요아정 드링킹요거프", 17_700),
            product(4, "요아정 슬라임", 13_500),
        ];
        let deals = vec![
            product(3, "요아정 드링킹요거프", 17_700),
            product(9, "화장지", 900),
        ];
        let picked = pick(found, &deals, &["요아정".to_owned()]);
        let ids: Vec<i64> = picked.iter().map(|p| p.id).collect();
        assert_eq!(ids, [4, 3, 2]);
        assert!(picked[1].deal && !picked[0].deal);
    }

    #[test]
    fn spaces_and_case_do_not_hide_a_match_and_at_most_four_are_kept() {
        let found: Vec<Product> = (1..=6)
            .map(|n| product(n, &format!("두바이 쫀득 쿠키 {n}개"), 1_000 * (7 - n)))
            .collect();
        let picked = pick(found, &[], &["두바이쫀득".to_owned()]);
        assert_eq!(picked.len(), KEPT);
        assert_eq!(picked[0].price, 1_000);
        assert_eq!(
            pick(
                vec![product(1, "LABUBU 키링", 9_000)],
                &[],
                &["labubu".to_owned()]
            )
            .len(),
            1
        );
    }
}
