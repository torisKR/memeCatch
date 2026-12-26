//! What the home page says, per language (`server/i18n/home.json`), and the
//! site-wide copy other pages read from it: the safety signal labels and the
//! SEO names.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

/// The home page's own words (02-plan §6.1).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Front {
    pub title: String,
    pub lede: String,
    pub search_label: String,
    pub search_placeholder: String,
    pub search_button: String,
    pub recent: String,
    pub recent_all: String,
    pub entry: String,
    /// The edition's way into its translated memes.
    pub browse: String,
    pub how: String,
    pub steps_label: String,
    pub steps: [String; 4],
    pub editorial: String,
    pub editor: String,
}

#[derive(Deserialize)]
pub struct Signal {
    pub label: String,
}

/// `getSafetySignalCopy(locale)`: the label of each safety level.
#[derive(Deserialize)]
pub struct SignalsCopy {
    pub levels: HashMap<String, Signal>,
}

/// `getSeoCopy(locale)` of lib/i18n-routing.ts.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeoCopy {
    pub site_name: String,
    pub default_title: String,
    pub description: String,
    pub glossary_name: String,
    pub glossary_description: String,
    pub categories: HashMap<String, String>,
}

#[derive(Deserialize)]
pub struct Reply {
    pub gloss: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct SavedExercise {
    pub heading: String,
    pub scene: String,
    pub hint: String,
    pub choices: [Reply; 2],
    pub link: String,
}

/// Everything the home page says in one language.
#[derive(Deserialize)]
pub struct Copy {
    pub front: Front,
    pub saved: Option<SavedExercise>,
    pub signals: SignalsCopy,
    pub seo: SeoCopy,
}

#[derive(Deserialize)]
struct Home {
    locales: HashMap<String, Copy>,
}

static HOME: LazyLock<Home> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../i18n/home.json")).expect("home.json")
});

/// The copy of a home locale (`ko`, `en`, `ja`, `zh`, `zh-tw`).
pub fn copy(code: &str) -> &'static Copy {
    HOME.locales
        .get(code)
        .unwrap_or_else(|| panic!("home.json has no {code}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_home_locale_has_its_copy() {
        for code in ["ko", "en", "ja", "zh", "zh-tw"] {
            let copy = copy(code);
            assert!(!copy.front.title.is_empty(), "{code}");
            for level in ["green", "yellow", "gray", "red"] {
                assert!(copy.signals.levels.contains_key(level), "{code} {level}");
            }
        }
    }
}
