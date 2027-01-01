//! `GET /` defaults to English. Each edition mirrors `/ko` in
//! the edition's language (02-plan §6.1), with the newest reviewed
//! translations (`getLocalizedFeaturedMemes`) in place of the Korean-only
//! weekly issue and category hubs. It links only those translations: a
//! Korean meme has no page under an edition's path.

use std::cmp::Ordering;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, PreEscaped, html};
use serde_json::json;

use super::{CACHE, HOME_TTL, MAIN, copy, front, head, localized};
use crate::AppState;
use crate::pages::cache::Freshness;
use crate::pages::cache::Keyed;
use crate::pages::document::{self, Site};
use crate::pages::i18n::Locale;
use crate::pages::labels::SafetyLevel;
use crate::pages::{html_in, meme_card, path_and_query};
use crate::routes::public::js_date;
use crate::routes::public::labels::meme_path;
use crate::routes::public::localized::{LocalizedMeme, featured};

/// `SEO_CONTENT_LOCALES`, and the path of each edition's home.
pub const EDITIONS: [&str; 4] = ["en", "ja", "zh", "zh-tw"];
pub const PATHS: [&str; 4] = ["/", "/ja", "/zh", "/zh-tw"];
/// `getLocalizedFeaturedMemes(locale, 24)`, of which the newest six.
const AVAILABLE: usize = 24;
const SHOWN: usize = 6;
/// About the size of one edition's 24 rows with their contents.
const ROW_BYTES: usize = 8 * 1024;
const CACHE_MAX_BYTES: usize = 4 * AVAILABLE * ROW_BYTES;

pub type Featured = Arc<Vec<LocalizedMeme>>;

pub fn cache(freshness: &Freshness) -> Keyed<&'static str, Featured> {
    Keyed::new(
        HOME_TTL,
        CACHE_MAX_BYTES,
        |rows| rows.len() * ROW_BYTES,
        freshness,
    )
}

/// `SEO_LOCALE_CONFIG[locale].bcp47`.
fn bcp47(code: &str) -> &'static str {
    match code {
        "en" => "en-US",
        "ja" => "ja-JP",
        "zh" => "zh-CN",
        _ => "zh-TW",
    }
}

/// The entries whose translation changed last, newest first (a stable sort, as
/// `Array.prototype.sort`; an unreadable date compares equal, as `NaN`).
fn newest(available: &[LocalizedMeme]) -> Vec<&LocalizedMeme> {
    let mut sorted: Vec<&LocalizedMeme> = available.iter().collect();
    sorted.sort_by(|left, right| {
        match (
            js_date::parse_ms(&left.translation_updated_at),
            js_date::parse_ms(&right.translation_updated_at),
        ) {
            (Some(left), Some(right)) => right.cmp(&left),
            _ => Ordering::Equal,
        }
    });
    sorted
}

/// The cards of the newest translations, linked to their edition pages,
/// without a phrase card for a picture.
fn deck(code: &'static str, available: &[LocalizedMeme]) -> Vec<Markup> {
    newest(available)
        .into_iter()
        .enumerate()
        .map(|(index, meme)| {
            let href = localized(code, &meme_path(&meme.short_id, &meme.slug));
            meme_card::card_priority(&meme.card, Some(&href), index < 2, code)
        })
        .filter(|card| !front::is_phrase_card(card))
        .take(SHOWN)
        .collect()
}

/// Retire the example with its reviewed entry. The link follows the
/// translated slug, including a future correction to it.
fn practice(code: &'static str, available: &[LocalizedMeme]) -> Markup {
    let lesson = copy::copy(code).saved.as_ref();
    let entry = available.iter().find(|m| {
        m.short_id == "t4n9can6"
            && m.original_title == "내 마음속에 저장"
            && m.card.safety_level == Some(SafetyLevel::Green)
    });
    match (lesson, entry) {
        (Some(lesson), Some(entry)) => saved_exercise(
            code,
            lesson,
            &localized(code, &meme_path(&entry.short_id, &entry.slug)),
            &format!("/memes/{}", entry.short_id),
        ),
        _ => html! {},
    }
}

fn saved_exercise(
    code: &str,
    lesson: &copy::SavedExercise,
    href: &str,
    korean_href: &str,
) -> Markup {
    let replies = ["내 마음속에 저장!", "사진 저장했어."];
    html! {
        section class="home-block work-comparison" aria-labelledby="home-practice" {
            h2 id="home-practice" { (lesson.heading) }
            p class="mt-3 max-w-3xl leading-relaxed" { (lesson.scene) }
            div class="context-practice" data-edition-practice {
                @for (reply, choice) in replies.iter().zip(&lesson.choices) {
                    details {
                        summary {
                            @if code != "en" {
                                span lang="ko" { (reply) }
                                " · "
                            }
                            (choice.gloss)
                        }
                        p class="context-reply leading-relaxed" { (choice.reason) }
                    }
                }
            }
            div class="context-links" {
                a href=(href) { (lesson.link) " →" }
                @if code == "en" {
                    a href=(korean_href) hreflang="ko" { "Read the Korean-language entry →" }
                }
            }
        }
    }
}

/// The page's `@graph`: the edition's `WebSite` and its glossary.
fn json_ld(site: &Site, code: &str) -> Markup {
    let seo = &copy::copy(code).seo;
    let home = site.absolute(&localized(code, "/"));
    let data = json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "@id": format!("{home}#website"),
                "name": seo.site_name,
                "url": home,
                "description": seo.description,
                "inLanguage": bcp47(code),
                "publisher": { "@id": format!("{}#org", site.url) },
            },
            {
                "@type": "DefinedTermSet",
                "@id": format!("{home}#glossary"),
                "name": seo.glossary_name,
                "description": seo.glossary_description,
                "url": home,
                "inLanguage": bcp47(code),
            },
        ],
    });
    let text = data.to_string().replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(text)) } }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let path = request.uri().path();
    let edition = if path == "/" {
        "en"
    } else {
        path.trim_start_matches('/')
    };
    let Some(code) = EDITIONS.into_iter().find(|code| *code == edition) else {
        return crate::pages::not_found::locale_response(
            &state.pages.site,
            crate::pages::path_and_query(&request),
        );
    };
    // A failed read is the empty list; it is not kept.
    let available = state
        .pages
        .home_editions
        .get_or_load(code, || async {
            featured(&state.db, code, AVAILABLE, true)
                .await
                .map(Arc::new)
        })
        .await
        .inspect_err(|error| tracing::warn!(%error, code, "edition featured memes not read"))
        .unwrap_or_default();
    let site = &state.pages.site;
    let locale = Locale::get(code).expect("an edition is a locale");
    let language = locale.info().lang.as_str();
    let main = html! {
        main lang=(language) dir="ltr" class=(MAIN) {
            (json_ld(site, code))
            (front::view(code, copy::copy(code), None, &deck(code, &available), html! {}, practice(code, &available), None))
        }
    };
    html_in(
        StatusCode::OK,
        // The root also honors the saved language before routing.
        if path == "/" {
            "private, no-store"
        } else {
            CACHE
        },
        language,
        document::page_in(
            site,
            &head(site, code),
            path_and_query(&request),
            main,
            locale,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edition_links_only_its_reviewed_translations() {
        // The curated Korean memes have no page under an edition's path.
        for code in EDITIONS {
            assert!(deck(code, &[]).is_empty());
            assert!(practice(code, &[]).0.is_empty());
        }
    }

    #[test]
    fn editions_explain_the_tone_of_both_replies_in_their_own_language() {
        assert!(copy::copy("ko").saved.is_none());
        let mut headings = std::collections::HashSet::new();
        for code in EDITIONS {
            let saved = copy::copy(code).saved.as_ref().unwrap();
            assert!(headings.insert(&saved.heading));
            let href = format!("/{code}/memes/t4n9can6-local");
            let body = saved_exercise(code, saved, &href, "/memes/t4n9can6").into_string();
            assert!(body.contains(&format!("href=\"{href}\"")));
            assert_eq!(body.matches("<details>").count(), 2);
            if code == "en" {
                assert!(!body.contains("내 마음속에 저장!"));
                assert!(!body.contains("사진 저장했어."));
                assert!(!body.contains(r#"<span lang="ko">"#));
                assert!(body.contains(r#"href="/memes/t4n9can6" hreflang="ko""#));
                assert!(body.contains("Read the Korean-language entry"));
            } else {
                assert_eq!(body.matches(r#"<span lang="ko">"#).count(), 2);
                assert!(body.contains("내 마음속에 저장!"));
                assert!(body.contains("사진 저장했어."));
                assert!(!body.contains("Read the Korean-language entry"));
            }
            assert_ne!(saved.choices[0].reason, saved.choices[1].reason);
            for choice in &saved.choices {
                assert!(choice.reason.chars().count() >= 30);
                assert!(body.contains(&choice.gloss));
                assert!(body.contains(&choice.reason));
            }
        }
    }
}
