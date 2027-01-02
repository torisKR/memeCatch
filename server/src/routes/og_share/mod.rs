//! The per-meme share cards (`lib/legacy-korean-meme-opengraph.tsx` and
//! `lib/legacy-locale-meme-opengraph.tsx`, both through
//! `respondWithShareCard` of `lib/meme-share-card.tsx`):
//!
//! | id | route |
//! | --- | --- |
//! | `og-meme` | `GET /memes/{key}/opengraph-image-k2cx9c` |
//! | `og-meme-locale` | `GET /{en,ja,zh,zh-tw}/memes/{key}/opengraph-image` |
//! | `meme-export` | `GET /memes/{key}/export` (`export.rs`) |
//!
//! No card (a missing meme, an untranslated one, a blank title) is the
//! locale's default card with `public, max-age=0, must-revalidate`. Verified
//! public, sufficiently complete documents get an original branded text card
//! with `no-store`. No source photograph is composited: the existing ledger
//! records embedding rights, not an affirmative OG image reuse grant. Curated,
//! unreadable and mixed-language fallbacks stay generic; a render failure uses
//! the default with `no-store`.
//! `HEAD` gets the same headers.
//!
//! A key that does not decode (a `%` that is not an escape) is a 404; text
//! a bundled font lacks gets the default card. Other methods get
//! 405. The document locale is in `Content-Language`.

mod content;
mod export;
// Retain the legacy photo-reference regression tests, without mounting any
// photo selection or fetching path in the public OG runtime.
#[cfg(test)]
mod photo_ref;

use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_LANGUAGE, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use unicode_normalization::UnicodeNormalization;

use self::content::ShareContent;
use super::Routes;
use super::og::Prerendered;
use crate::AppState;
use crate::og::share_card::Locale;
use crate::og::{Renderer, ShareImage};
use crate::pages::i18n::contains_non_english_script;
use crate::routes::request::decode_uri_component;

const KOREAN_SUFFIX: &str = "/opengraph-image-k2cx9c";
const LOCALE_SUFFIX: &str = "/opengraph-image";
const SEO_LOCALES: [Locale; 4] = [Locale::En, Locale::Ja, Locale::Zh, Locale::ZhTw];
/// `ogImageCacheControl()` in production.
const STANDARD: &str = "public, max-age=0, must-revalidate";
/// `SHARE_CARD_FALLBACK_CACHE_CONTROL`.
const SHORT: &str = "no-store";

struct Share {
    renderer: Renderer,
    defaults: Arc<Prerendered>,
}

pub fn router(
    state: &AppState,
    renderer: Renderer,
    defaults: Arc<Prerendered>,
) -> Router<AppState> {
    let share = Arc::new(Share { renderer, defaults });
    let korean = share.clone();
    let exporter = share.renderer.clone();
    let paths: Vec<String> = SEO_LOCALES
        .iter()
        .map(|l| format!("/{}/memes/{{key}}{LOCALE_SUFFIX}", l.code()))
        .collect();
    Routes::new(state)
        .add(
            "og-meme",
            &format!("/memes/{{key}}{KOREAN_SUFFIX}"),
            get(move |state: State<AppState>, request: Request| {
                korean_route(state, korean.clone(), request)
            }),
        )
        .add(
            "meme-export",
            "/memes/{key}/export",
            get(move |state: State<AppState>, request: Request| {
                export::export(state, exporter.clone(), request)
            }),
        )
        .add_all(
            "og-meme-locale",
            &paths,
            get(move |state: State<AppState>, request: Request| {
                locale_route(state, share.clone(), request)
            }),
        )
        .build()
}

/// `getDocumentLanguage`.
fn language(locale: Locale) -> &'static str {
    match locale {
        Locale::Zh => "zh-Hans",
        Locale::ZhTw => "zh-Hant",
        other => other.code(),
    }
}

/// The `[key]` segment, percent-decoded; `None` for one that does not decode.
fn key_param(path: &str, prefix: &str, suffix: &str) -> Option<String> {
    let raw = path.strip_prefix(prefix)?.strip_suffix(suffix)?;
    if raw.contains('%') {
        decode_uri_component(raw)
    } else {
        Some(raw.to_owned())
    }
}

fn image(body: Bytes, content_type: &'static str, cache: &'static str, locale: Locale) -> Response {
    let mut response =
        ([(CONTENT_TYPE, content_type), (CACHE_CONTROL, cache)], body).into_response();
    response
        .headers_mut()
        .insert(CONTENT_LANGUAGE, HeaderValue::from_static(language(locale)));
    response
}

/// `defaultCard(locale, kind)`.
async fn default_card(share: &Share, locale: Locale, cache: &'static str) -> Response {
    match share.defaults.png(locale.code()).await {
        Ok(body) => image(body, "image/png", cache, locale),
        Err(error) => {
            tracing::error!(%error, "default card render failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [
                    (CONTENT_TYPE, "text/plain; charset=utf-8"),
                    (CACHE_CONTROL, "no-store"),
                ],
                "Internal Server Error",
            )
                .into_response()
        }
    }
}

/// Conservative display check for English previews. This does not translate
/// or decide whether prose is genuinely English; a mixed-script value uses
/// the English site default instead of painting original-language text.
fn english_preview_text(text: &str) -> bool {
    !contains_non_english_script(text)
        && text.nfkd().any(|ch| ch.is_ascii_alphabetic())
        && text.nfkd().all(|ch| {
            (!ch.is_alphabetic() || ch.is_ascii_alphabetic())
                && !matches!(
                    ch,
                    '\u{1100}'..='\u{11ff}'
                        | '\u{2e80}'..='\u{2fdf}'
                        | '\u{302e}'..='\u{302f}'
                        | '\u{3040}'..='\u{30ff}'
                        | '\u{3130}'..='\u{318f}'
                        | '\u{31c0}'..='\u{31ff}'
                        | '\u{a960}'..='\u{a97f}'
                        | '\u{ac00}'..='\u{d7ff}'
                        | '\u{ffa0}'..='\u{ffdc}'
                )
        })
}

/// `respondWithShareCard(locale, card)`.
async fn respond(
    share: &Share,
    request: Request,
    locale: Locale,
    content: Option<ShareContent>,
) -> Response {
    let Some(ShareContent { card, personalized }) = content else {
        return default_card(share, locale, STANDARD).await;
    };
    if !personalized
        || (locale == Locale::En
            && (!english_preview_text(&card.title)
                || card
                    .summary
                    .as_deref()
                    .is_some_and(|text| !english_preview_text(text))))
    {
        return default_card(share, locale, SHORT).await;
    }
    // The media loading path is deliberately not reachable from public OG cards.
    // A permission to embed the source is not permission to redistribute its still.
    match share.renderer.share(card, None).await {
        ShareImage::Image {
            body, content_type, ..
        } => image(Bytes::from(body), content_type, SHORT, locale),
        ShareImage::Unsupported(reason) => {
            tracing::info!(
                reason,
                path = request.uri().path(),
                "share card not laid out: the default card"
            );
            default_card(share, locale, SHORT).await
        }
        ShareImage::Failed => default_card(share, locale, SHORT).await,
    }
}

async fn korean_route(state: State<AppState>, share: Arc<Share>, request: Request) -> Response {
    let Some(key) = key_param(request.uri().path(), "/memes/", KOREAN_SUFFIX) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let content = content::korean(&state.db, &key).await;
    respond(&share, request, Locale::Ko, content).await
}

async fn locale_route(state: State<AppState>, share: Arc<Share>, request: Request) -> Response {
    let path = request.uri().path().to_owned();
    let Some((locale, key)) = SEO_LOCALES.iter().find_map(|locale| {
        let prefix = format!("/{}/memes/", locale.code());
        key_param(&path, &prefix, LOCALE_SUFFIX).map(|key| (*locale, key))
    }) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match content::translated(&state.db, &key, locale).await {
        Ok(content) => respond(&share, request, locale, content).await,
        Err(error) => {
            tracing::warn!(%error, "translated share card read failed");
            default_card(&share, locale, SHORT).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::english_preview_text;

    #[test]
    fn english_previews_accept_latin_and_refuse_mixed_original_text() {
        assert!(english_preview_text("A simple café joke!"));
        assert!(!english_preview_text("English title (원문)"));
        assert!(!english_preview_text("English title ᄀ"));
        assert!(!english_preview_text("English title ㄱ"));
        assert!(!english_preview_text("English title\u{302e}"));
        assert!(!english_preview_text("English title\u{302f}"));
        assert!(!english_preview_text("English title\u{0658}"));
        assert!(!english_preview_text("English title\u{093c}"));
        assert!(!english_preview_text("English title 草"));
        assert!(!english_preview_text("English title テスト"));
        assert!(!english_preview_text("42"));
    }
}
