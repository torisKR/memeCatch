//! "관련 밈" (02 §6.2): memes with a real relation to this one — at least
//! two shared tags, the same work (`works.json`), or a semantic neighbour —
//! never a popular meme put in to fill the row. Fewer than two and there is no section; at most six.
//!
//! Read for each document (`PLAN.md` B3).

use std::collections::{HashMap, HashSet};

use maud::{Markup, html};
use sqlx::{AssertSqlSafe, Row};

use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::pages::directory::Item;
use crate::pages::kit::{self, Icon};
use crate::pages::meme_card::{self, CardMeme, TitleSize};
use crate::pages::works;
use crate::routes::public::labels::meme_path;
use crate::routes::public::localized::LocalizedMeme;

use super::edition_copy;

/// How many related memes are read: more than are shown, as some are not listed.
pub const LIMIT: usize = 12;
/// Shown at most.
const SHOWN: usize = 6;
/// Fewer than this and the section is not drawn.
pub const MIN_SHOWN: usize = 2;
/// Tags another meme must share with this one to be related by tags.
const MIN_SHARED_TAGS: i64 = 2;
const PUBLIC: &str =
    "m.moderation_status in ('approved', 'limited') and m.safety_level is distinct from 'red'";
const TAGGED_IDS: usize = 30;
/// `getSemanticRelatedMemeIds` asks for at most this many.
const SEMANTIC_MAX: usize = 40;

/// The meme whose page this is.
pub struct Current<'a> {
    pub id: &'a str,
    pub short_id: &'a str,
    pub tag_ids: &'a [String],
}

/// Ids as one text value for `string_to_array($n, ',')::uuid[]`: they are
/// UUIDs read from the database, so they hold no comma.
fn id_list<'a>(ids: impl IntoIterator<Item = &'a String>) -> String {
    ids.into_iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(",")
}

/// The memes that share at least two tags with this one, most shared first.
async fn tagged_ids(db: &Db, current: &Current<'_>) -> Result<Vec<String>, sqlx::Error> {
    if current.tag_ids.len() < 2 {
        return Ok(Vec::new());
    }
    let tags = id_list(current.tag_ids);
    let id = current.id.to_owned();
    let sql = format!(
        "select t.meme_id::text as meme_id from public.meme_tags_map t \
           join public.memes m on m.id = t.meme_id \
          where {PUBLIC} and t.tag_id = any(string_to_array($1, ',')::uuid[]) and t.meme_id <> $2::uuid \
          group by t.meme_id having count(distinct t.tag_id) >= {MIN_SHARED_TAGS} \
          order by count(distinct t.tag_id) desc, t.meme_id \
          limit {TAGGED_IDS}"
    );
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query(AssertSqlSafe(sql))
                    .bind(tags)
                    .bind(id)
                    .fetch_all(tx)
                    .await
            })
        })
        .await?;
    rows.iter()
        .map(|row| row.try_get::<String, _>("meme_id"))
        .collect()
}

/// The other memes `works.json` links to this meme's work.
async fn same_work_ids(db: &Db, current: &Current<'_>) -> Result<Vec<String>, sqlx::Error> {
    let Some(work) = works::work_for(current.short_id) else {
        return Ok(Vec::new());
    };
    let siblings: Vec<String> = works::short_ids_of(&work.slug)
        .filter(|short_id| *short_id != current.short_id)
        .map(str::to_owned)
        .collect();
    if siblings.is_empty() {
        return Ok(Vec::new());
    }
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query(
                    "select m.id::text as meme_id from public.memes m \
                      where m.short_id = any(string_to_array($1, ',')) order by m.id",
                )
                .bind(siblings.join(","))
                .fetch_all(tx)
                .await
            })
        })
        .await?;
    rows.iter().map(|row| row.try_get("meme_id")).collect()
}

/// The listed rows of `ids` (Postgres refuses a constant `order by`).
async fn rows_of(db: &Db, ids: &[String]) -> Result<Vec<CardMeme>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    meme_card::indexable(
        db,
        &format!("m.id = any(string_to_array($1, ',')::uuid[]) and {PUBLIC}"),
        "m.trend_score desc, m.id",
        ids.len(),
        ids.len(),
        vec![id_list(ids)],
    )
    .await
}

/// `getSemanticRelatedMemeIds`, or nothing: a failure here only leaves the
/// semantic neighbours out.
async fn semantic_ids(db: &Db, current: &Current<'_>) -> Vec<String> {
    let id = current.id.to_owned();
    let limit = i32::try_from(LIMIT.clamp(1, SEMANTIC_MAX)).unwrap_or(1);
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query("select meme_id::text as meme_id from public.related_meme_embeddings($1::uuid, $2)")
                    .bind(id)
                    .bind(limit)
                    .fetch_all(tx)
                    .await
            })
        })
        .await;
    rows.and_then(|rows| {
        rows.iter()
            .map(|row| row.try_get::<String, _>("meme_id"))
            .collect::<Result<Vec<_>, _>>()
    })
    .unwrap_or_default()
}

/// The related memes: those that share two tags or the work (×3 each) or
/// are semantic neighbours (×2), then by trend among equals. Nothing else is
/// added: a meme with no relation has no related memes. Any failure of the
/// tag or work read is an empty list.
pub async fn related_memes(db: &Db, semantic: bool, current: &Current<'_>) -> Vec<CardMeme> {
    let semantic_ids = async {
        if semantic {
            semantic_ids(db, current).await
        } else {
            Vec::new()
        }
    };
    let (tagged, same_work, semantic_ids) = tokio::join!(
        tagged_ids(db, current),
        same_work_ids(db, current),
        semantic_ids
    );
    let (Ok(tagged), Ok(same_work)) = (tagged, same_work) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = tagged.clone();
    for id in same_work.iter().chain(&semantic_ids) {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    ids.retain(|id| id != current.id);
    let Ok(rows) = rows_of(db, &ids).await else {
        return Vec::new();
    };
    let tagged: HashSet<&str> = tagged.iter().map(String::as_str).collect();
    let same_work: HashSet<&str> = same_work.iter().map(String::as_str).collect();
    let semantic: HashSet<&str> = semantic_ids.iter().map(String::as_str).collect();
    let score = |row: &CardMeme| {
        u8::from(tagged.contains(row.id.as_str())) * 3
            + u8::from(same_work.contains(row.id.as_str())) * 3
            + u8::from(semantic.contains(row.id.as_str())) * 2
    };
    let mut rows = rows;
    // Stable, so rows of equal score and trend keep the order they came in.
    rows.sort_by(|a, b| {
        score(b).cmp(&score(a)).then_with(|| {
            let (a, b) = (a.trend_score.unwrap_or(0.0), b.trend_score.unwrap_or(0.0));
            b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    rows.truncate(LIMIT);
    rows
}

/// The related memes the discovery index lists (`indexable`; none when it
/// cannot be read), at most six.
pub fn listed(related: &[CardMeme], indexable: Option<&HashSet<String>>) -> Vec<CardMeme> {
    let Some(indexable) = indexable else {
        return Vec::new();
    };
    related
        .iter()
        .filter(|meme| indexable.contains(&meme.id))
        .take(SHOWN)
        .cloned()
        .collect()
}

/// "관련 밈" of the Korean document: nothing below two.
pub fn section(cards: &[CardMeme]) -> Markup {
    if cards.len() < MIN_SHOWN {
        return html! {};
    }
    html! {
        section aria-labelledby="related-memes" data-detail-order="related" {
            div class="archive-head" {
                h2 id="related-memes" class="text-xl font-bold" { (kit::lead(Icon::Layers, &edition_copy::related("ko").title)) }
                (kit::deck_button("ko"))
            }
            (meme_card::grid(
                "meme-rail mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                cards.iter().map(|meme| meme_card::card_sized(meme, None, TitleSize::Detail)),
            ))
        }
    }
}

/// "같은 분류의 밈": for a document with no related meme, the listed
/// documents of its category nearest to it in time, so that it is not a dead
/// end. Chosen by year, never by popularity; a red meme is not recommended.
/// None below two, at most six.
pub fn neighbours<'a>(
    catalog: &'a [Item],
    id: &str,
    category: &str,
    year: Option<i32>,
) -> Vec<&'a Item> {
    let known = |year: Option<i32>| year.filter(|year| *year != 0);
    let distance = |item: &Item| match (known(year), known(item.origin_year)) {
        (Some(a), Some(b)) => a.abs_diff(b),
        _ => u32::MAX,
    };
    let mut near: Vec<&Item> = catalog
        .iter()
        .filter(|item| item.id != id && item.category == category && !item.red)
        .collect();
    // Stable: documents equally far keep the directory's order.
    near.sort_by_key(|item| distance(item));
    near.truncate(SHOWN);
    if near.len() < MIN_SHOWN {
        near.clear();
    }
    near
}

pub fn neighbours_section(near: &[&Item]) -> Markup {
    if near.is_empty() {
        return html! {};
    }
    html! {
        section aria-labelledby="category-memes" data-detail-order="category" {
            h2 id="category-memes" class="text-xl font-bold" { (kit::lead(Icon::Layers, "같은 분류의 밈")) }
            ul class="mt-4 divide-y divide-border border-y border-border" {
                @for item in near {
                    li class="py-3" {
                        a class="text-base font-bold underline decoration-transparent decoration-2 underline-offset-4 hover:decoration-accent [word-break:keep-all]" href=(meme_path(&item.short_id, &item.slug)) { (item.title) }
                        @if let Some(year) = item.origin_year.filter(|year| *year != 0) {
                            span class="ml-2 text-xs text-muted" { (year) "년" }
                        }
                    }
                }
            }
        }
    }
}

/// `selectLocalizedRelatedCards` and `RelatedMemes` in an edition: the
/// related memes that have a reviewed translation (`translated`, by short
/// id), as that translation's card, up to six; none below two.
pub fn similar_in(
    code: &str,
    related: &[CardMeme],
    translated: &HashMap<String, LocalizedMeme>,
) -> Markup {
    let cards: Vec<(CardMeme, String)> = related
        .iter()
        .filter_map(|meme| {
            let translation = translated.get(&meme.short_id)?;
            let card = CardMeme {
                title: crate::pages::i18n::edition_display_title(
                    code,
                    &translation.title,
                    &translation.original_title,
                )
                .to_owned(),
                summary: crate::pages::i18n::edition_display_text(code, &translation.summary)
                    .to_owned(),
                slug: translation.slug.clone(),
                ..meme.clone()
            };
            let href = format!(
                "/{code}{}",
                meme_path(&translation.short_id, &translation.slug)
            );
            Some((card, href))
        })
        .take(SHOWN)
        .collect();
    if cards.len() < MIN_SHOWN {
        return html! {};
    }
    let copy = edition_copy::related(code);
    html! {
        section aria-labelledby="related-memes" data-detail-order="related" class="mt-2" {
            div class="archive-head" {
                h2 id="related-memes" class="text-xl font-bold" { (kit::lead(Icon::Layers, &copy.title)) }
                (kit::deck_button(code))
            }
            (meme_card::grid(
                "meme-rail mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                cards.iter().map(|(meme, href)| meme_card::card_in(meme, href, TitleSize::Detail, code)),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_the_nearest_of_the_category_and_never_red() {
        let item = |id: &str, category: &str, year: Option<i32>, red: bool| Item {
            id: id.to_owned(),
            short_id: id.to_owned(),
            slug: id.to_owned(),
            title: id.to_owned(),
            summary: String::new(),
            category: category.to_owned(),
            origin_year: year,
            red,
            essay: None,
            recorded: None,
        };
        let catalog = [
            item("self", "phrase", Some(2020), false),
            item("far", "phrase", Some(1999), false),
            item("red", "phrase", Some(2020), true),
            item("other", "song", Some(2020), false),
            item("near", "phrase", Some(2021), false),
            item("undated", "phrase", None, false),
        ];
        let ids = |near: Vec<&Item>| near.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
        assert_eq!(
            ids(neighbours(&catalog, "self", "phrase", Some(2020))),
            ["near", "far", "undated"]
        );
        // One neighbour is no section; nor is a category of its own.
        assert!(neighbours(&catalog[..2], "self", "phrase", Some(2020)).is_empty());
        assert!(neighbours(&catalog, "other", "song", Some(2020)).is_empty());
        assert!(neighbours_section(&[]).into_string().is_empty());
    }
}
