//! A verbatim dictionary quotation for the Korean detail page.
//! Editorial data is built into the server, outside the content-depth inputs.

use std::sync::LazyLock;

use maud::{Markup, html};
use serde::Deserialize;

use crate::pages::kit::{self, Icon};

const CITATIONS_JSON: &str = include_str!("../../../../data/external/urimalsaem.json");
const LICENSE_URL: &str = "https://creativecommons.org/licenses/by-sa/2.0/kr/";
static CITATIONS: LazyLock<Vec<Citation>> =
    LazyLock::new(|| serde_json::from_str(CITATIONS_JSON).expect("urimalsaem.json parses"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Citation {
    short_id: String,
    #[serde(rename = "search_term")]
    _search_term: String,
    headword: String,
    definition: String,
    part_of_speech: Option<String>,
    dictionary_url: String,
    #[serde(rename = "retrieved_at")]
    _retrieved_at: String,
    license: String,
}

pub(super) fn section(short_id: &str) -> Markup {
    match CITATIONS
        .iter()
        .find(|citation| citation.short_id == short_id)
    {
        Some(citation) => render(citation),
        None => html! {},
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
                        "출처: 국립국어원 우리말샘, "
                        a rel="license" href=(LICENSE_URL) class="inline-flex min-h-11 items-center underline" { (citation.license) }
                    }
                    (kit::chip_link(Icon::Link, &citation.dictionary_url, "사전 원문"))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use time::{OffsetDateTime, format_description::well_known::Rfc3339};

    use super::*;

    #[test]
    fn the_pilot_has_at_most_thirty_unique_attributed_quotes() {
        assert!((1..=30).contains(&CITATIONS.len()));
        let mut short_ids = HashSet::new();
        for citation in CITATIONS.iter() {
            assert!(short_ids.insert(&citation.short_id));
            assert_eq!(citation.short_id.len(), 8);
            assert!(
                citation
                    .short_id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            );
            assert!(!citation._search_term.trim().is_empty());
            assert!(!citation.headword.trim().is_empty());
            assert!(!citation.definition.trim().is_empty());
            assert_eq!(citation.license, "CC BY-SA 2.0 KR");
            assert!(OffsetDateTime::parse(&citation._retrieved_at, &Rfc3339).is_ok());
            let sense = citation
                .dictionary_url
                .strip_prefix("https://opendict.korean.go.kr/dictionary/view?sense_no=")
                .expect("our source is an individual 우리말샘 entry");
            assert!(sense.parse::<u32>().is_ok_and(|code| code > 0));
        }
        assert!(section("missing").into_string().is_empty());
    }
}
