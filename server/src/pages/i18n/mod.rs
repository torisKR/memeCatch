//! The interface strings of the native pages, in the 19 languages of
//! `lib/i18n.ts`. Not translated here: `scripts/build-i18n.mjs` exports the
//! TypeScript dictionaries to `i18n/*.json`, which is embedded at build time,
//! and CI fails when the TypeScript changes without a rerun.
//!
//! A few labels live inside components as small inline tables (the bottom
//! navigation's "home", the header's "latest"); those are in `chrome` next to
//! the markup that uses them, with the component named.

pub mod routing;

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

const FRAME_JSON: &str = include_str!("../../../i18n/frame.json");
pub const DEFAULT_LOCALE: &str = "ko";
/// `CHAT_LOCALES` in components/meme-chatbot.tsx: the chat panel speaks
/// these, and English elsewhere.
const CHAT_LOCALES: [&str; 5] = ["ko", "en", "ja", "zh", "zh-tw"];
const CHAT_FALLBACK: &str = "en";

#[derive(Deserialize)]
struct FrameJson {
    locales: Vec<LocaleInfo>,
    messages: HashMap<String, Messages>,
    #[serde(rename = "memeCardsNav")]
    meme_cards_nav: HashMap<String, String>,
    chat: HashMap<String, ChatCopy>,
    save: HashMap<String, SaveCopy>,
    export: HashMap<String, serde_json::Value>,
}

/// `SUPPORTED_LOCALES` with `LANGUAGE_NAMES`, `LANGUAGE_FLAGS`,
/// `LANGUAGE_SHORT_NAMES`, `getDocumentLanguage` and `getDocumentDirection`.
#[derive(Deserialize)]
pub struct LocaleInfo {
    pub code: String,
    pub name: String,
    pub flag: String,
    pub short: String,
    /// `<html lang>`.
    pub lang: String,
    /// `<html dir>`: `ltr` or `rtl`.
    pub dir: String,
}

/// `getMessages(locale)` of lib/i18n.ts, fallbacks applied.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Messages {
    pub brand: String,
    pub home: String,
    pub search: String,
    pub search_placeholder: String,
    pub explore: String,
    pub timeline: String,
    pub community: String,
    pub submit: String,
    pub my: String,
    pub login: String,
    pub saved_memes: String,
    pub logout: String,
    pub greeting: String,
    pub account_menu: String,
    pub random: String,
    pub language: String,
    pub language_menu: String,
    pub footer_nav: String,
    pub about: String,
    pub editorial: String,
    pub guides: String,
    pub privacy: String,
    pub terms: String,
    pub rankings: String,
    pub news: String,
    pub legal_summary: String,
    pub support: String,
    pub legal2: String,
    pub main_nav: String,
    pub discovery_nav: String,
    pub menu: String,
}

/// `MEME_CHAT_COPY[locale]` of lib/meme-chat-copy.ts.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatCopy {
    pub starter_one: String,
    pub starter_two: String,
    pub starter_three: String,
    pub input_hint: String,
    pub launcher_hint: String,
    pub reading: String,
    pub searching: String,
    pub found: String,
    pub no_references: String,
    pub answering: String,
    pub title: String,
    pub open: String,
    pub close: String,
    pub clear: String,
    pub welcome: String,
    pub privacy: String,
    pub disclosure: String,
    pub timeout: String,
    pub question: String,
    pub placeholder: String,
    pub send: String,
    pub pending: String,
    pub generated: String,
    pub retrieved: String,
    pub empty: String,
    pub references: String,
    pub sources: String,
    pub invalid: String,
    pub limited: String,
    pub unavailable: String,
}

/// `SAVE_COPY[locale]` of components/save-button.tsx.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveCopy {
    pub login_gate: String,
    pub saved_button: String,
    pub save_button: String,
    pub saved: String,
    pub removed: String,
    pub retry: String,
}

struct Entry {
    info: LocaleInfo,
    messages: Messages,
    meme_cards_nav: String,
    chat_code: &'static str,
    save: SaveCopy,
    /// `COPY[locale]` of components/export-button.tsx, as `ui/export.js` reads it.
    export: serde_json::Value,
}

struct Frame {
    entries: Vec<Entry>,
    chat: HashMap<String, ChatCopy>,
}

static FRAME: LazyLock<Frame> = LazyLock::new(|| load(FRAME_JSON));

fn load(json: &str) -> Frame {
    let mut data: FrameJson = serde_json::from_str(json).expect("i18n/frame.json parses");
    let entries = data
        .locales
        .into_iter()
        .map(|info| {
            let code = info.code.as_str();
            let chat_code = CHAT_LOCALES
                .iter()
                .copied()
                .find(|chat| *chat == code)
                .unwrap_or(CHAT_FALLBACK);
            Entry {
                messages: data
                    .messages
                    .remove(code)
                    .expect("messages for every locale"),
                meme_cards_nav: data
                    .meme_cards_nav
                    .remove(code)
                    .expect("memeCardsNav for every locale"),
                save: data.save.remove(code).expect("save copy for every locale"),
                export: data
                    .export
                    .remove(code)
                    .expect("export copy for every locale"),
                chat_code,
                info,
            }
        })
        .collect();
    Frame {
        entries,
        chat: data.chat,
    }
}

/// One interface language. Cheap to copy.
#[derive(Clone, Copy)]
pub struct Locale(&'static Entry);

impl Locale {
    /// `isLocale`: one of the 19 codes, exactly.
    pub fn get(code: &str) -> Option<Self> {
        FRAME
            .entries
            .iter()
            .find(|entry| entry.info.code == code)
            .map(Self)
    }

    pub fn korean() -> Self {
        Self::get(DEFAULT_LOCALE).expect("Korean is a locale")
    }

    /// Every locale, in the order of `SUPPORTED_LOCALES`.
    pub fn all() -> impl Iterator<Item = Self> {
        FRAME.entries.iter().map(Self)
    }

    pub fn code(self) -> &'static str {
        &self.0.info.code
    }

    pub fn info(self) -> &'static LocaleInfo {
        &self.0.info
    }

    pub fn messages(self) -> &'static Messages {
        &self.0.messages
    }

    /// `MEME_CARDS_COPY[locale].nav` of lib/i18n-meme-cards.ts.
    pub fn meme_cards_nav(self) -> &'static str {
        &self.0.meme_cards_nav
    }

    pub fn save(self) -> &'static SaveCopy {
        &self.0.save
    }

    pub fn export_copy(self) -> &'static serde_json::Value {
        &self.0.export
    }

    /// The language the chat panel answers in, and its copy.
    pub fn chat(self) -> (&'static str, &'static ChatCopy) {
        let code = self.0.chat_code;
        (code, &FRAME.chat[code])
    }

    pub fn is_korean(self) -> bool {
        self.code() == DEFAULT_LOCALE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_has_every_string_and_the_right_direction() {
        let codes: Vec<&str> = Locale::all().map(Locale::code).collect();
        assert_eq!(
            codes,
            [
                "ko", "en", "ja", "zh", "zh-tw", "th", "vi", "mn", "id", "ar", "ru", "es", "de",
                "fr", "it", "pt", "tr", "ms", "hi"
            ]
        );
        for locale in Locale::all() {
            let expected = if locale.code() == "ar" { "rtl" } else { "ltr" };
            assert_eq!(locale.info().dir, expected, "{}", locale.code());
            assert!(!locale.messages().login.is_empty());
        }
        let korean = Locale::korean();
        assert_eq!(korean.messages().login, "로그인");
        assert_eq!(korean.info().lang, "ko");
        assert_eq!(
            Locale::get("zh").map(|l| l.info().lang.as_str()),
            Some("zh-Hans")
        );
        assert!(Locale::get("xx").is_none());
        assert!(Locale::get("KO").is_none());
    }

    #[test]
    fn the_chat_falls_back_to_english_and_saving_to_its_fallbacks() {
        let arabic = Locale::get("ar").expect("ar");
        assert_eq!(arabic.chat().0, "en");
        assert_eq!(arabic.chat().1.open, FRAME.chat["en"].open);
        assert_eq!(Locale::get("zh-tw").map(|l| l.chat().0), Some("zh-tw"));
        assert_eq!(arabic.save().save_button, "Save this meme");
        assert_eq!(
            Locale::get("zh-tw").map(|l| l.save().saved_button.as_str()),
            Some("已收藏")
        );
        assert_eq!(Locale::korean().save().save_button, "이 밈 저장하기");
        assert_eq!(arabic.export_copy()["open"], "Export card");
        assert_eq!(Locale::korean().export_copy()["download"], "다운로드");
    }
}

/// Detect Korean script in a reviewed field; never use this to remove arbitrary
/// characters from the stored translation or the original Korean document.
pub(crate) fn contains_hangul(value: &str) -> bool {
    value.chars().any(|c| {
        matches!(
            c as u32,
            0x1100..=0x11ff | 0x302e..=0x302f | 0x3130..=0x318f
                | 0x3200..=0x321e | 0x3260..=0x327e
                | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xffa0..=0xffdc
        )
    })
}

/// Conservative script gate for ordinary English presentation. Keep Latin
/// letters (including diacritics and romanized names), general combining
/// diacritics, ordinary punctuation, digits and emoji. Other strong letters
/// and script-specific marks need reviewed English wording. This is not a
/// language classifier: it neither detects Latin-script foreign languages nor
/// proves that the wording is correct. Source rows are never changed.
fn non_english_lexical_char(c: char, combining_mark: bool) -> bool {
    if !c.is_alphabetic() && !combining_mark {
        return false;
    }
    // Retain the same two Latin-name modifier letters accepted by the
    // English intake validator: Hawaiian ʻokina and modifier apostrophe.
    !matches!(
        c as u32,
        0x0041..=0x005a | 0x0061..=0x007a
            | 0x00c0..=0x02af | 0x02bb..=0x02bc | 0x0300..=0x036f
            | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff
            | 0x1e00..=0x1eff | 0x20d0..=0x20ff
            | 0x212a..=0x212b | 0x24b6..=0x24e9
            | 0x2c60..=0x2c7f | 0xa720..=0xa7ff | 0xab30..=0xab6f
            | 0xfb00..=0xfb06 | 0xfe00..=0xfe0f | 0xfe20..=0xfe2f
            | 0xff21..=0xff3a | 0xff41..=0xff5a
            | 0x10780..=0x107bf | 0x1df00..=0x1dfff | 0xe0100..=0xe01ef
    )
}

pub(crate) fn contains_non_english_script(value: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;

    // Classify the original and the compatibility-normalized view. Enclosed
    // CJK words/kana can be symbols in the original, but strong non-Latin
    // letters after NFKC. The caller still displays the unmodified original.
    let foreign =
        |c| non_english_lexical_char(c, unicode_normalization::char::is_combining_mark(c));
    contains_hangul(value) || value.chars().any(foreign) || value.nfkc().any(foreign)
}

pub(crate) const EN_TITLE_REVIEW: &str = "English title under review";
pub(crate) const EN_TEXT_REVIEW: &str =
    "English wording is under review. See the Korean-language entry.";

/// A reviewed English title can carry a duplicate Korean title as a terminal
/// provenance suffix. The original remains on its own Korean document.
/// Only an exact match is removable; unresolved mixed titles are not guessed.
pub(crate) fn edition_display_title<'a>(code: &str, title: &'a str, original: &str) -> &'a str {
    if code != "en" {
        return title;
    }
    let english = if contains_hangul(original) {
        title
            .strip_suffix(')')
            .and_then(|prefix| prefix.strip_suffix(original))
            .and_then(|prefix| prefix.strip_suffix(" ("))
            .filter(|prefix| !prefix.trim().is_empty())
            .unwrap_or(title)
    } else {
        title
    };
    if contains_non_english_script(english) {
        EN_TITLE_REVIEW
    } else {
        english
    }
}

/// Ordinary English presentation uses a reviewed-script boundary.
/// Use a clear review fallback rather than pretending to translate a field.
pub(crate) fn edition_display_text<'a>(code: &str, value: &'a str) -> &'a str {
    if code == "en" && contains_non_english_script(value) {
        EN_TEXT_REVIEW
    } else {
        value
    }
}

#[cfg(test)]
mod display_language_tests {
    use super::*;

    #[test]
    fn exact_original_suffix_is_separated_without_changing_other_editions() {
        let original = "무대를 뒤집어 놓으셨다";
        let title = "'Totally Turned the Stage Upside Down' (무대를 뒤집어 놓으셨다)";
        assert_eq!(
            edition_display_title("en", title, original),
            "'Totally Turned the Stage Upside Down'"
        );
        for code in ["ko", "ja", "zh", "zh-tw"] {
            assert_eq!(edition_display_title(code, title, original), title);
        }
        assert_eq!(
            edition_display_title("en", "English (context)", original),
            "English (context)"
        );
        assert_eq!(
            edition_display_title("en", "Unknown (다른 말)", original),
            "English title under review"
        );
        assert_eq!(
            edition_display_title("en", " (무대를 뒤집어 놓으셨다)", original),
            "English title under review"
        );
    }

    #[test]
    fn english_text_uses_an_explicit_fallback_instead_of_character_stripping() {
        assert_eq!(
            edition_display_text("en", "MBC's I Am a Singer 2"),
            "MBC's I Am a Singer 2"
        );
        assert_eq!(
            edition_display_text("en", "Unreviewed 뜻"),
            "English wording is under review. See the Korean-language entry."
        );
        assert_eq!(edition_display_text("ko", "뜻"), "뜻");
        assert!(contains_hangul("한글"));
    }

    #[test]
    fn enclosed_hangul_and_other_strong_scripts_need_english_review() {
        for value in ["㉠", "㈀", "㉮", "㉾"] {
            assert!(contains_hangul(value));
            assert_eq!(edition_display_text("en", value), EN_TEXT_REVIEW);
        }
        for value in [
            "English 日本語",
            "English العربية",
            "English Русский",
            "English हिन्दी",
            "English ไทย",
            "English \u{0652}",
            "English ㍿",
            "English ㈱",
            "English ㊙",
            "English ㋐",
        ] {
            assert!(contains_non_english_script(value), "{value}");
            assert_eq!(edition_display_title("en", value, "원문"), EN_TITLE_REVIEW);
            assert_eq!(edition_display_text("en", value), EN_TEXT_REVIEW);
            assert_eq!(edition_display_text("ja", value), value);
        }
        for value in [
            "Beyoncé!",
            "Beyonce\u{0301}",
            "MBC — K-pop, 2027",
            "🏳️‍🌈 1️⃣ ★",
            "ⓐ",
            "Hangeul",
            "Hawaiʻi",
            "OʼConnor",
        ] {
            assert!(!contains_non_english_script(value), "{value}");
            assert_eq!(edition_display_text("en", value), value);
        }
    }
}
