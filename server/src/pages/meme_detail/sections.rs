//! The blocks after the usage sections (02 §6.2: market passport, sources,
//! editorial block, related memes) and the reads behind them, run together.
//! No sign-in invite, no comments and no "이어서 읽을 밈" links: the same
//! block on every document is a template, not content.

use maud::Markup;
use time::OffsetDateTime;

use super::MemeDocument;
use super::related::{self, Current};
use super::{passport, sources};
use crate::AppState;
use crate::pages::content_depth::SourceRow;
use crate::pages::directory;

pub struct Blocks {
    pub passport: Markup,
    pub sources: Markup,
    pub editorial: Markup,
    pub related: Markup,
}

/// `public_sources` is `delivery.publicSources`; `reviewed` the content
/// review date the document shows (02 §4.8).
pub async fn blocks(
    state: &AppState,
    meme: &MemeDocument,
    public_sources: &[SourceRow],
    reviewed: Option<&str>,
) -> Blocks {
    let tag_ids: Vec<String> = meme.tags.iter().map(|tag| tag.tag_id.clone()).collect();
    let current = Current {
        id: &meme.id,
        tag_ids: &tag_ids,
    };
    let (related, directory, contributors, passport) = tokio::join!(
        related::related_memes(&state.db, state.config.semantic_search_enabled, &current),
        directory::load(&state.pages, &state.db),
        sources::contributors(&state.db, &meme.id),
        passport::load(&state.db, &meme.id),
    );
    // Only memes the directory lists are linked; without it, none.
    let listed = related::listed(
        &related,
        directory.as_ref().map(|catalog| &catalog.indexable_ids),
    );
    Blocks {
        passport: passport::section(passport.as_ref(), "ko"),
        sources: sources::list(meme, public_sources, OffsetDateTime::now_utc()),
        editorial: sources::editorial(&sources::Editorial {
            meme,
            reviewed,
            contributors: &contributors,
            submissions_open: state.config.submissions_open,
        }),
        related: related::section(&listed),
    }
}
