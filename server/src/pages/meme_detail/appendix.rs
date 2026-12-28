//! The signal of each usage context (02 §6.2 "상황별 신호"): drawn only when
//! the contexts do not all share one level, as a row of chips — the context
//! and its signal, no sentence. The same verdict for every context says
//! nothing the answer card's signal does not already say. A document judged
//! by usage records also shows the contexts it found none for, on hold.

use maud::{Markup, html};
use serde_json::Value;

use super::MemeDocument;
use crate::pages::kit::{self, Icon};
use crate::pages::labels::SafetyLevel;
use crate::pages::meme_card::safety_badge;

/// `USAGE_CONTEXTS`, in its key order, with the chip's name.
const CONTEXTS: [(&str, &str); 4] = [
    ("work", "직장"),
    ("friends", "친구"),
    ("family", "가족"),
    ("sns", "공개 SNS"),
];

/// The contexts in `CONTEXTS` order: key, Korean name, level. Empty unless at
/// least two of them differ. A context without a known level is left out, or
/// kept as `None` when the document is judged by usage records (`recorded`).
pub fn signals(
    context: &Value,
    recorded: bool,
) -> Vec<(&'static str, &'static str, Option<SafetyLevel>)> {
    let Some(object) = context.as_object() else {
        return Vec::new();
    };
    let rows: Vec<(&str, &str, Option<SafetyLevel>)> = CONTEXTS
        .iter()
        .map(|(key, label)| {
            let level = object
                .get(*key)
                .and_then(Value::as_str)
                .and_then(SafetyLevel::parse_known);
            (*key, *label, level)
        })
        .filter(|(_, _, level)| recorded || level.is_some())
        .collect();
    let varied = rows.iter().any(|(_, _, level)| *level != rows[0].2);
    if varied { rows } else { Vec::new() }
}

pub fn context_signals(meme: &MemeDocument, recorded: bool) -> Markup {
    chips(&signals(&meme.usage_context, recorded))
}

/// One chip per judged context; the contexts on hold share a single chip.
fn chips(rows: &[(&str, &str, Option<SafetyLevel>)]) -> Markup {
    if rows.is_empty() {
        return html! {};
    }
    let held: Vec<&str> = rows
        .iter()
        .filter(|(_, _, level)| level.is_none())
        .map(|(_, label, _)| *label)
        .collect();
    html! {
        section aria-labelledby="meme-contexts" data-detail-order="contexts" {
            h2 id="meme-contexts" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::Users, "상황별 신호")) }
            ul class="mt-2 grid grid-cols-2 gap-2 sm:grid-cols-4" {
                @for (key, label, level) in rows {
                    @if let Some(level) = level {
                        li class="flex min-h-11 flex-col items-start gap-1.5 rounded-xl bg-surface-2 px-3 py-2.5" data-context-signal=(key) {
                            span class="text-sm font-semibold" { (label) }
                            (safety_badge(*level))
                        }
                    }
                }
                @if !held.is_empty() {
                    li class="flex min-h-11 flex-col items-start gap-1.5 rounded-xl bg-surface-2 px-3 py-2.5" data-context-signal="held" {
                        span class="text-sm font-semibold" { (held.join("·")) }
                        span class="inline-flex items-center gap-1 rounded-full border border-dashed border-border px-2.5 py-1 text-sm font-semibold text-muted" {
                            (kit::icon(Icon::Clock, "size-4"))
                            "판정 보류"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn chips_only_when_the_contexts_differ() {
        let same = json!({"work": "green", "friends": "green", "family": "green", "sns": "green"});
        assert!(signals(&same, false).is_empty());
        assert!(signals(&same, true).is_empty());
        assert!(signals(&json!({"work": "yellow"}), false).is_empty());
        assert!(signals(&json!([]), true).is_empty());
        let rows = signals(
            &json!({"sns": "red", "work": "yellow", "friends": "green", "family": "green", "x": "blue"}),
            false,
        );
        assert_eq!(
            rows.iter().map(|(key, _, _)| *key).collect::<Vec<_>>(),
            ["work", "friends", "family", "sns"]
        );
        // An unknown level is left out, and what remains must still differ.
        assert!(signals(&json!({"work": "green", "sns": "blue"}), false).is_empty());
    }

    #[test]
    fn a_context_without_a_record_is_on_hold() {
        // Judged by records: the contexts nobody was seen using it in stay open.
        let rows = signals(&json!({"sns": "green"}), true);
        let held = rows.iter().filter(|(_, _, level)| level.is_none()).count();
        assert_eq!((rows.len(), held), (4, 3));
        assert!(signals(&json!({}), true).is_empty());
        // The three held contexts share one chip beside the judged one.
        let html = chips(&rows).into_string();
        assert_eq!(html.matches("data-context-signal=").count(), 2);
        assert!(html.contains(r#"data-context-signal="sns""#));
        assert!(html.contains("직장·친구·가족</span>"));
        assert_eq!(html.matches("판정 보류").count(), 1);
    }
}
