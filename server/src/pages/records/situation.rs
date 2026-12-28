//! Search the wording of editorial examples when the dictionary name lookup
//! has no match. Text is static. Publication and safety always come from the
//! current public directory and are checked after matching, before ranking.
use std::sync::LazyLock;

use maud::{Markup, html};
use unicode_normalization::UnicodeNormalization;

use super::{CONVERSATIONS, Conversation, NOTES, article_conversation};
use crate::pages::directory::Item;
use crate::pages::kit::{self, Icon};
use crate::routes::public::labels::meme_path;

struct Words {
    situation: String,
    phrasing: String,
}

fn normalize(value: &str) -> String {
    // Common Korean forms before 때. Keep the displayed words intact.
    let compact: String = value
        .nfkc()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect();
    compact
        .replace("었을", "을")
        .replace("았을", "을")
        .replace("했을", "할")
}

static WORDS: LazyLock<std::collections::HashMap<&'static str, Words>> = LazyLock::new(|| {
    CONVERSATIONS
        .iter()
        .chain(NOTES.iter().map(|(id, note)| (id, &note.example)))
        .map(|(id, c)| {
            let situation = normalize(&c.situation);
            let phrasing = [&c.reply, &c.plain]
                .into_iter()
                .map(|s| normalize(s))
                .chain(c.scene.as_deref().map(normalize))
                .collect::<Vec<_>>()
                .join(" ");
            (
                id.as_str(),
                Words {
                    situation,
                    phrasing,
                },
            )
        })
        .collect()
});

/// Prefer the exact situation, then all words in the same scene. Do not
/// split individual letters in a single unrelated word into fuzzy matches.
fn rank(text: &Words, joined: &str, terms: &[String]) -> Option<u8> {
    if text.situation.contains(joined) {
        Some(0)
    } else if terms.iter().all(|t| text.situation.contains(t)) {
        Some(1)
    } else if text.phrasing.contains(joined) {
        Some(2)
    } else if terms
        .iter()
        .all(|t| text.situation.contains(t) || text.phrasing.contains(t))
    {
        Some(3)
    } else {
        None
    }
}

pub(crate) type Match<'a> = (&'a Item, &'static Conversation);

pub(crate) fn find<'a>(catalog: &'a [Item], query: &str, limit: usize) -> Vec<Match<'a>> {
    if !(2..=120).contains(&query.encode_utf16().count()) || limit == 0 {
        return Vec::new();
    }
    let terms: Vec<_> = query
        .split_whitespace()
        .map(normalize)
        .filter(|w| !w.is_empty())
        .collect();
    let joined = terms.concat();
    if joined.chars().count() < 2 || terms.len() > 12 {
        return Vec::new();
    }
    let mut hits: Vec<_> = catalog
        .iter()
        .filter_map(|item| {
            let text = WORDS.get(item.short_id.as_str())?;
            let example = article_conversation(
                &item.short_id,
                &item.title,
                item.red,
                item.recorded.is_some(),
            )?;
            Some((rank(text, &joined, &terms)?, item, example))
        })
        .collect();
    hits.sort_by_key(|&(position, item, _)| (position, item.recorded.is_none(), &item.short_id));
    hits.into_iter()
        .take(limit)
        .map(|(_, item, c)| (item, c))
        .collect()
}

pub(crate) fn results(hits: &[Match<'_>]) -> Markup {
    html! {
        section aria-labelledby="situation-heading" class="mt-7" data-situation-results {
            div class="flex flex-wrap items-baseline gap-x-2" {
                h2 class="text-lg font-bold" id="situation-heading" { (kit::lead(Icon::MessagesSquare, "이럴 때 쓸 수 있는 답장")) }
                span class="text-sm text-muted" { "밈캐치 예문" }
            }
            ul class="mt-4 space-y-3" {
                @for (item,c) in hits {
                    li {
                        a href=(format!("{}#meme-usage",meme_path(&item.short_id,&item.slug)))
                            class="block rounded-2xl border border-border bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                            p class="text-sm text-muted" { (c.situation) }
                            p class="mt-2 text-lg font-semibold" { (c.reply) }
                            span class="mt-2 flex items-center gap-1 font-bold text-accent-text" { (item.title) (kit::icon(Icon::ChevronRight, "size-4")) }
                        }
                    }
                }
            }
            div class="context-links" { a href="/records#usage-library" { "상황별 예문 전체 보기" (kit::icon(Icon::ChevronRight, "size-4")) } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::records::Recorded;

    #[test]
    fn situation_search_matches_displayable_words_and_respects_publication_changes() {
        let item = Item {
            id: "doc".into(),
            short_id: "rqjcm7af".into(),
            slug: "곶감".into(),
            title: "곶감".into(),
            summary: "도착할 때".into(),
            category: "phrase".into(),
            origin_year: None,
            red: false,
            essay: None,
            recorded: Some(Recorded {
                count: 3,
                cases: 3,
                from: "2020-01-01".into(),
                to: "2024-05-01".into(),
                reading: "실제 사용".into(),
                featured_index: 0,
                headlines_only: false,
            }),
        };
        let mut items = [item];
        for q in [
            "약속 늦을 때",
            "약속에 늦었을 때",
            "약속 늦었을 때",
            "약속에늦었을때",
            "십분 뒤",
            "10분",
            "약속·초대",
            "도착할게",
        ] {
            let hits = find(&items, q, 3);
            assert_eq!(hits.len(), 1, "{q}");
            let html = results(&hits).into_string();
            assert!(html.contains("#meme-usage") && html.contains("곶감"));
        }
        for q in [
            "",
            "!!",
            "때",
            "약속 지구정복",
            "<script>",
            &"가".repeat(121),
        ] {
            assert!(find(&items, q, 3).is_empty(), "{q}");
        }
        items[0].red = true;
        assert!(find(&items, "약속", 3).is_empty());
        items[0].red = false;
        items[0].recorded = None;
        assert!(find(&items, "약속", 3).is_empty());
        let id = "wc8266rp";
        let note = &NOTES[id];
        items[0].short_id = id.to_owned();
        items[0].title = note.title.clone();
        assert_eq!(find(&items, &normalize(&note.example.plain), 1).len(), 1);
        items[0].title.push('2');
        assert!(find(&items, &normalize(&note.example.plain), 1).is_empty());
    }
}
