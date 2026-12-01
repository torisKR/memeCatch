//! A verbatim dictionary quotation for the Korean detail page.
//! The cache is read only here, outside the document's content-depth inputs.

use maud::{Markup, html};
use sqlx::Row;

use crate::AppState;
use crate::db::{DbIdentity, IdentityOptions};
use crate::pages::kit::{self, Icon};

const LICENSE_URL: &str = "https://creativecommons.org/licenses/by-sa/2.0/kr/";

struct Citation {
    headword: String,
    definition: String,
    part_of_speech: Option<String>,
    dictionary_url: String,
}

pub(super) async fn section(state: &AppState, meme_id: &str) -> Markup {
    if !state.config.opendict_citations_enabled {
        return html! {};
    }

    let meme_id = meme_id.to_owned();
    let result: Result<Option<Citation>, sqlx::Error> = state
        .db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                let row = sqlx::query(
                    "select headword, definition, part_of_speech, dictionary_url
                       from public.meme_opendict_citations where meme_id = $1::text::uuid",
                )
                .bind(meme_id)
                .fetch_optional(tx)
                .await?;
                row.map(|row| {
                    Ok(Citation {
                        headword: row.try_get("headword")?,
                        definition: row.try_get("definition")?,
                        part_of_speech: row.try_get("part_of_speech")?,
                        dictionary_url: row.try_get("dictionary_url")?,
                    })
                })
                .transpose()
            })
        })
        .await;
    match result {
        Ok(Some(citation)) => render(&citation),
        Ok(None) => html! {},
        Err(error) => {
            tracing::warn!(%error, "dictionary citation read failed");
            html! {}
        }
    }
}

fn render(citation: &Citation) -> Markup {
    html! {
        section aria-labelledby="meme-opendict-title" class="space-y-3 rounded-2xl border border-border bg-surface-2 p-4" {
            h2 id="meme-opendict-title" class="text-lg font-bold" {
                (kit::lead(Icon::BookCheck, "사전에서 확인한 뜻"))
            }
            figure class="space-y-2" {
                p class="flex flex-wrap items-baseline gap-2" {
                    strong { (citation.headword) }
                    @if let Some(pos) = &citation.part_of_speech {
                        span class="text-sm text-muted" { (pos) }
                    }
                }
                blockquote cite=(citation.dictionary_url) class="whitespace-pre-wrap break-words text-base leading-relaxed [word-break:keep-all]" {
                    (citation.definition)
                }
                figcaption class="flex flex-wrap items-center gap-x-3 text-sm text-muted" {
                    span {
                        "출처: 국립국어원 우리말샘 · "
                        a rel="license" href=(LICENSE_URL) class="inline-flex min-h-11 items-center underline" { "CC BY-SA 2.0 KR" }
                    }
                    (kit::chip_link(Icon::Link, &citation.dictionary_url, "사전 원문"))
                }
            }
        }
    }
}
