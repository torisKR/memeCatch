//! The blocks after the usage sections (02 §6.2: market passport, sources,
//! editorial block, related memes) and the reads behind them, run together.
//! No sign-in invite and no comments: the same block on every document is a
//! template, not content. A document with no related meme links the nearest
//! of its category instead (`related::neighbours`), so none is a dead end.

use maud::Markup;
use time::OffsetDateTime;

use super::MemeDocument;
use super::related::{self, Current};
use super::{passport, sources};
use crate::AppState;
use crate::pages::content_depth::SourceRow;
use crate::pages::{directory, essays, works};

pub struct Blocks {
    pub essay: Option<&'static essays::Essay>,
    /// "이 밈이 나온 작품" and the answer card's work chip: the work
    /// `works.json` links this meme to, with its hub when the hub is public.
    pub work: Option<(&'static works::Work, Option<String>)>,
    pub passport: Markup,
    pub sources: Markup,
    pub editorial: Markup,
    pub related: Markup,
    pub next_example: Markup,
    /// The Coupang products of a meme `/goods` lists (`pages/goods.rs`).
    pub goods: Markup,
}

/// `public_sources` is `delivery.publicSources`; `reviewed` the content
/// review date the document shows (02 §4.8).
pub async fn blocks(
    state: &AppState,
    meme: &MemeDocument,
    public_sources: &[SourceRow],
    reviewed: Option<&str>,
) -> Blocks {
    let essay = essays::for_document(meme, public_sources);
    let tag_ids: Vec<String> = meme.tags.iter().map(|tag| tag.tag_id.clone()).collect();
    let current = Current {
        id: &meme.id,
        short_id: &meme.short_id,
        tag_ids: &tag_ids,
    };
    let (related, directory, contributors, passport, goods) = tokio::join!(
        async {
            if essay.is_some() {
                Vec::new()
            } else {
                related::related_memes(&state.db, state.config.semantic_search_enabled, &current)
                    .await
            }
        },
        directory::load(&state.pages, &state.db),
        sources::contributors(&state.db, &meme.id),
        passport::load(&state.db, &meme.id),
        crate::pages::goods::block(state, &meme.short_id),
    );
    // Only memes the directory lists are linked; without it, none.
    let listed = related::listed(
        &related,
        directory.as_ref().map(|catalog| &catalog.indexable_ids),
    );
    // No related meme: the nearest documents of the category instead.
    let related = if let Some(feature) = essay {
        directory
            .as_deref()
            .map(|items| essays::next(items, feature))
            .unwrap_or_default()
    } else if listed.len() >= related::MIN_SHOWN {
        related::section(&listed)
    } else {
        related::neighbours_section(&directory.as_deref().map_or_else(Vec::new, |catalog| {
            related::neighbours(catalog, &meme.id, &meme.category, meme.origin_year)
        }))
    };
    // The hub is linked only when the route would serve it.
    let work = works::work_for(&meme.short_id).map(|work| {
        let hub = directory.as_deref().filter(|catalog| {
            works::is_public_hub(&work.slug, |id| {
                catalog.iter().any(|item| item.short_id == id)
            })
        });
        (work, hub.map(|_| format!("/works/{}", work.slug)))
    });
    let next_example = directory
        .as_deref()
        .filter(|_| meme.safety_level != "red" && meme.doc_class != "event")
        .map(|catalog| {
            crate::pages::records::next_example(
                catalog,
                &meme.short_id,
                &meme.category,
                meme.origin_year,
            )
        })
        .unwrap_or_default();
    Blocks {
        essay,
        work,
        next_example,
        passport: passport::section(passport.as_ref(), "ko"),
        sources: sources::list(meme, public_sources, OffsetDateTime::now_utc()),
        editorial: sources::editorial(&sources::Editorial {
            meme,
            reviewed: essay.map(|e| e.reviewed.as_str()).or(reviewed),
            contributors: &contributors,
            submissions_open: state.config.submissions_open,
        }),
        related,
        goods,
    }
}
