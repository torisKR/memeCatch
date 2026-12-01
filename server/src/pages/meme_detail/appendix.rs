//! The signal of each usage context (02 §6.2 "상황별 신호"): drawn only when
//! the contexts do not all share one level, as a row of chips — the context
//! and its signal, no sentence. The same verdict for every context says
//! nothing the answer card's signal does not already say.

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

/// The contexts that hold a known level, in `CONTEXTS` order: key, Korean
/// name, level. Empty unless at least two of them differ.
pub fn signals(context: &Value) -> Vec<(&'static str, &'static str, SafetyLevel)> {
    let Some(object) = context.as_object() else {
        return Vec::new();
    };
    let rows: Vec<(&str, &str, SafetyLevel)> = CONTEXTS
        .iter()
        .filter_map(|(key, label)| {
            let level = SafetyLevel::parse_known(object.get(*key)?.as_str()?)?;
            Some((*key, *label, level))
        })
        .collect();
    let varied = rows.iter().any(|(_, _, level)| *level != rows[0].2);
    if varied { rows } else { Vec::new() }
}

pub fn context_signals(meme: &MemeDocument) -> Markup {
    let rows = signals(&meme.usage_context);
    if rows.is_empty() {
        return html! {};
    }
    html! {
        section aria-labelledby="meme-contexts" data-detail-order="contexts" {
            h2 id="meme-contexts" class="text-lg font-bold [word-break:keep-all]" { (kit::lead(Icon::Users, "상황별 신호")) }
            ul class="mt-2 grid grid-cols-2 gap-2 sm:grid-cols-4" {
                @for (key, label, level) in &rows {
                    li class="flex min-h-11 flex-col items-start gap-1.5 rounded-xl bg-surface-2 px-3 py-2.5" data-context-signal=(key) {
                        span class="text-sm font-semibold" { (label) }
                        (safety_badge(*level))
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
        assert!(
            signals(
                &json!({"work": "green", "friends": "green", "family": "green", "sns": "green"})
            )
            .is_empty()
        );
        assert!(signals(&json!({"work": "yellow"})).is_empty());
        assert!(signals(&json!([])).is_empty());
        let rows = signals(
            &json!({"sns": "red", "work": "yellow", "friends": "green", "family": "green", "x": "blue"}),
        );
        assert_eq!(
            rows.iter().map(|(key, _, _)| *key).collect::<Vec<_>>(),
            ["work", "friends", "family", "sns"]
        );
        // An unknown level is left out, and what remains must still differ.
        assert!(signals(&json!({"work": "green", "sns": "blue"})).is_empty());
    }
}
