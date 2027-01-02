//! `GET /{locale}/memes/{key}` for the four editions (en, ja, zh, zh-tw):
//! a meme's reviewed translation (`app/[locale]/memes/[key]/page.tsx`, and
//! the part of `proxy.ts` that runs before it).
//!
//! In this order:
//!
//! 1. no public row, or no current, complete, reviewed translation of an
//!    indexable Korean document in that language: 404; English uses an
//!    English not-found document, other editions retain their legacy copy;
//! 2. the key is not the canonical one (the translation's slug): 308;
//! 3. otherwise the document. It is indexed only when it passes the edition
//!    gate (02 §4.6: the Korean document is publishable, the translation has
//!    250 characters of prose), the Korean document is indexed and the
//!    discovery index lists the meme (or cannot be read); otherwise
//!    `noindex, follow`. It links Korean, the translations that pass the
//!    gate and `x-default` (Korean).
//!
//! Before all this, a merged loser (`merge.rs`) is sent with a 301 to its
//! winner: the winner's translation in this language when that passes the
//! gate, else the Korean winner for non-English editions; English shows an
//! explicit Korean-language choice without a redirect.
//!
//! A failed read of the row or its translations is the error document, as
//! on the Korean page. Only a reviewed, current translation is
//! ever served, so the page's notices for machine and stale translations
//! are never drawn.

use std::borrow::Cow;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use time::OffsetDateTime;

use super::translations::{self, Original, Stored, Version};
use super::{
    CANONICAL_ALIASES, MemeDocument, NOINDEX_FOLLOW, canonical_redirect_path, delivery_links,
    edition_view, embed, load, merge, moved_permanently_in, passport, permanent_redirect_in,
    related, resolve_delivery, share_version_of, short_id_from_param, site_host,
};
use crate::AppState;
use crate::pages::dates;
use crate::pages::document::{self, Head, ShareImage};
use crate::pages::home::copy as home_copy;
use crate::pages::home::edition::EDITIONS;
use crate::pages::i18n::{
    EN_TEXT_REVIEW, EN_TITLE_REVIEW, Locale, contains_non_english_script, edition_display_text,
    edition_display_title,
};
use crate::pages::json_ld::{self, MemeTerm, TermEdition};
use crate::pages::{DYNAMIC_PAGE_CACHE, explore, html_in, not_found, path_and_query};
use crate::routes::public::labels::meme_path;
use crate::routes::public::{explore_previews, js_date, localized};

pub fn paths() -> Vec<String> {
    EDITIONS
        .iter()
        .map(|code| format!("/{code}/memes/{{key}}"))
        .collect()
}

/// The edition and the key of `/{edition}/memes/{key}`.
fn split(path: &str) -> Option<(&'static str, &str)> {
    let rest = path.strip_prefix('/')?;
    let (code, key) = rest.split_once("/memes/")?;
    let code = EDITIONS.into_iter().find(|edition| *edition == code)?;
    (!key.contains('/')).then_some((code, key))
}

/// What the document shows, read and decided.
pub(super) struct EditionDocument<'a> {
    pub code: &'static str,
    pub meme: &'a MemeDocument,
    pub translation: &'a Stored,
    /// `localizedMemePath(locale, short_id, slug)`.
    pub canonical: String,
    /// The current translations, this one among them, as Postgres returns them.
    pub versions: Vec<Version>,
    pub source_links: Vec<crate::pages::content_depth::SourceRow>,
    /// The original scene, or the player a document that is not public had.
    pub scene: Markup,
    /// `dateModified` of the translation (02 §4.8): its `updated_at`, when
    /// that is not before the Korean first publication.
    pub modified: Option<&'a str>,
    pub passport: Markup,
    pub related: Markup,
    pub json_ld: Markup,
    /// Core English wording is awaiting review even though its stored row
    /// passed the existing publication gate.
    pub english_core_under_review: bool,
}

impl Stored {
    pub(super) fn title(&self) -> &str {
        &self.texts[0]
    }

    pub(super) fn summary(&self) -> &str {
        &self.texts[1]
    }

    pub(super) fn description(&self) -> &str {
        &self.texts[2]
    }

    pub(super) fn origin(&self) -> &str {
        &self.texts[3]
    }
}

/// A reviewed English rendering already contains this literal English song
/// title. The exact Korean parenthetical on this document is duplicate
/// provenance. Do not generalize to arbitrary parentheticals or mutate data.
pub(super) fn presentation_prose<'a>(code: &str, short_id: &str, value: &'a str) -> Cow<'a, str> {
    const REVIEWED_PAIR: &str = "'Speed Up Losers' (말달리자)";
    if code == "en" && short_id == "2hcxp8gw" && value.contains(REVIEWED_PAIR) {
        let english = value.replace(REVIEWED_PAIR, "'Speed Up Losers'");
        if !contains_non_english_script(&english) {
            return Cow::Owned(english);
        }
    }
    Cow::Borrowed(edition_display_text(code, value))
}

/// English aliases are presentation labels, not a separate bilingual
/// glossary. Keep English/romanized aliases and retain the original rows.
pub(super) fn presentation_aliases<'a>(code: &str, aliases: &'a [String]) -> Cow<'a, [String]> {
    if code == "en"
        && aliases
            .iter()
            .any(|alias| contains_non_english_script(alias))
    {
        Cow::Owned(
            aliases
                .iter()
                .filter(|alias| !contains_non_english_script(alias))
                .cloned()
                .collect(),
        )
    } else {
        Cow::Borrowed(aliases)
    }
}

/// The existing raw publication gates remain unchanged. If the actual
/// presentation must substitute a review message for core English wording,
/// this rendered page must not advertise a reviewed translation or a
/// meaningful indexed term/description.
fn english_core_under_review(
    code: &str,
    short_id: &str,
    title: &str,
    original: &str,
    prose: &[&str],
) -> bool {
    code == "en"
        && (edition_display_title(code, title, original) == EN_TITLE_REVIEW
            || prose
                .iter()
                .any(|value| presentation_prose(code, short_id, value) == EN_TEXT_REVIEW))
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    page_with(state, request, merge::merges()).await
}

enum MergeTarget {
    Edition(String),
    KoreanOnly(String),
}

/// Distinguish a missing/nonpublic winner, a missing reviewed edition,
/// and a transient read failure. The latter is not an English 404.
async fn merged_target(
    state: &AppState,
    code: &str,
    winner: &str,
) -> Result<Option<MergeTarget>, sqlx::Error> {
    let Some(winner) = load(&state.db, winner.to_owned()).await? else {
        return Ok(None);
    };
    if !winner.publishable() {
        return Ok(None);
    }
    let rows = translations::reviewed(&state.db, &winner.id).await?;
    let original = Original {
        id: &winner.id,
        short_id: &winner.short_id,
        slug: &winner.slug,
        updated_at: winner.updated_at.as_deref(),
        indexable: winner.depth().is_indexable(),
        publishable: true,
        indexed: winner.indexed(),
    };
    Ok(Some(
        rows.iter()
            .filter(|row| row.locale == code)
            .filter_map(|row| translations::version(&original, row))
            .find(|version| version.linked)
            .map_or_else(
                || MergeTarget::KoreanOnly(winner.path()),
                |version| MergeTarget::Edition(version.path),
            ),
    ))
}

/// The translated document, with `merges` as the merge list (the
/// repository's, or a test's fixture).
pub async fn page_with(state: AppState, request: Request, merges: &merge::Merges) -> Response {
    let request_path = request.uri().path().to_owned();
    let query = request.uri().query().map(str::to_owned);
    let target = path_and_query(&request).to_owned();
    let Some((code, key)) = split(&request_path) else {
        if request_path.starts_with("/en/") {
            return crate::pages::error::english_response(
                &state.pages.site,
                &target,
                crate::pages::error::EnglishState::NotFound,
            );
        }
        return crate::pages::not_found::locale_response(&state.pages.site, &target);
    };
    let locale = Locale::get(code).expect("an edition is a locale");
    let language = locale.info().lang.as_str();
    // English keeps the requested edition even when a translation is missing.
    // Other editions retain their established not-found response.
    let missing = || {
        if code == "en" {
            crate::pages::error::english_response(
                &state.pages.site,
                &target,
                crate::pages::error::EnglishState::NotFound,
            )
        } else {
            not_found::response(&state.pages.site, &target)
        }
    };
    let failed = || {
        if code == "en" {
            crate::pages::error::english_response(
                &state.pages.site,
                &target,
                crate::pages::error::EnglishState::DetailUnavailable,
            )
        } else {
            crate::pages::error::response(&state.pages.site, &target)
        }
    };

    let requested_short_id = short_id_from_param(key);
    if let Some(winner) = merges.winner(&requested_short_id) {
        return match merged_target(&state, code, winner).await {
            Ok(Some(MergeTarget::Edition(path))) => {
                moved_permanently_in(&path, query.as_deref(), language)
            }
            Ok(Some(MergeTarget::KoreanOnly(path))) if code == "en" => {
                crate::pages::error::english_response(
                    &state.pages.site,
                    &target,
                    crate::pages::error::EnglishState::KoreanEdition(&path),
                )
            }
            Ok(Some(MergeTarget::KoreanOnly(path))) => {
                moved_permanently_in(&path, query.as_deref(), language)
            }
            Ok(None) => missing(),
            Err(error) if code == "en" => {
                tracing::warn!(%error, "translated merged winner read failed");
                failed()
            }
            Err(_) => missing(),
        };
    }
    let target_short_id = CANONICAL_ALIASES
        .iter()
        .find(|(alias, _)| *alias == requested_short_id)
        .map_or(requested_short_id.as_str(), |(_, target)| target);
    let meme = match load(&state.db, target_short_id.to_owned()).await {
        Ok(Some(meme)) => meme,
        // `proxy.ts`: in an edition even an editorial meme's key is missing.
        Ok(None) => return missing(),
        Err(error) => {
            tracing::warn!(%error, "translated meme read failed");
            return failed();
        }
    };
    let rows = match translations::reviewed(&state.db, &meme.id).await {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(%error, "translations read failed");
            return failed();
        }
    };
    let original = Original {
        id: &meme.id,
        short_id: &meme.short_id,
        slug: &meme.slug,
        updated_at: meme.updated_at.as_deref(),
        indexable: meme.depth().is_indexable(),
        publishable: meme.publishable(),
        indexed: meme.indexed(),
    };
    // `localizedDocumentSlug` (proxy.ts) and `getLocalizedMemeByShortId`.
    let Some(translation) = rows
        .iter()
        .find(|row| row.locale == code)
        .filter(|row| translations::version(&original, row).is_some())
    else {
        if code == "en" && meme.publishable() {
            return crate::pages::error::english_response(
                &state.pages.site,
                &target,
                crate::pages::error::EnglishState::KoreanEdition(&meme.path()),
            );
        }
        return missing();
    };
    let slug = translation.slug(&meme.slug);
    if let Some(path) = canonical_redirect_path(key, &meme.short_id, slug) {
        return permanent_redirect_in(&format!("/{code}{path}"), query.as_deref(), language);
    }
    let versions: Vec<Version> = rows
        .iter()
        .filter_map(|row| translations::version(&original, row))
        .collect();
    render(&state, code, &meme, translation, slug, versions, &target).await
}

async fn render(
    state: &AppState,
    code: &'static str,
    meme: &MemeDocument,
    translation: &Stored,
    slug: &str,
    versions: Vec<Version>,
    target: &str,
) -> Response {
    let site = &state.pages.site;
    let canonical = format!("/{code}{}", meme_path(&meme.short_id, slug));
    let ledger = explore_previews::reviewed_media_sources(&state.db, &meme.id).await;
    let delivery = resolve_delivery(meme, ledger.as_deref());
    let (_, source_links) = delivery_links(meme, &delivery, ledger.is_some());
    let embeddable: Vec<&embed::MediaContent> = delivery
        .embeddable
        .iter()
        .map(|index| &meme.media[*index])
        .collect();
    let representative = delivery.representative.map(|index| &meme.media[index]);
    let publishable = meme.publishable();
    // A public document opens with its verified video, as in Korean; the
    // translation of one that is not public keeps the player it had.
    let scene_video = if publishable {
        embed::scene_video(&embeddable, representative).cloned()
    } else {
        embed::main_video(&embeddable)
    };
    let photo = embed::share_photo(
        scene_video.as_ref().or(representative),
        delivery.embedding_allowed,
        ledger.is_some(),
        &site_host(&site.url),
    );
    let edition = versions
        .iter()
        .find(|version| version.code == code)
        .expect("the served translation is current");

    let discovery = explore::discovery(state).await;
    // The edition gate (02 §4.6), and `detailIndexableFromDiscovery`:
    // listed, or the index was not read.
    let english_core_under_review = english_core_under_review(
        code,
        &meme.short_id,
        translation.title(),
        &meme.title,
        &[
            translation.summary(),
            translation.description(),
            translation.origin(),
        ],
    );
    let indexable = edition.indexed
        && !english_core_under_review
        && discovery
            .as_deref()
            .is_none_or(|ids| ids.contains(&meme.id));
    let (passport, related) = tokio::join!(
        passport::load_in(
            &state.db,
            &meme.id,
            Some(passport::Edition {
                code,
                discovery: discovery.as_deref().map(Vec::as_slice),
            }),
        ),
        related_cards(state, code, meme, discovery.as_deref().map(Vec::as_slice)),
    );

    let seo = &home_copy::copy(code).seo;
    let copy = super::edition_copy::detail(code);
    let modified = modified_at(meme, translation);
    let display_title = edition_display_title(code, translation.title(), &meme.title);
    let display_summary = presentation_prose(code, &meme.short_id, translation.summary());
    let display_description = presentation_prose(code, &meme.short_id, translation.description());
    let display_aliases = presentation_aliases(code, &translation.aliases);
    let term = MemeTerm {
        name: display_title,
        aliases: &display_aliases,
        summary: &display_summary,
        description: &display_description,
        path: &canonical,
        category: &meme.category,
        published_at: meme.published_at.as_deref(),
        updated_at: modified,
        sources: &source_links,
        edition: Some(TermEdition {
            code,
            in_language: edition.hreflang,
            site_name: &seo.site_name,
            glossary_name: &seo.glossary_name,
            home_name: &copy.home,
        }),
    };
    let json_ld = html! {
        @if indexable {
            (json_ld::meme_web_page(site, &term, OffsetDateTime::now_utc()))
            (json_ld::meme_defined_term(site, &term))
        }
        (json_ld::meme_breadcrumb(site, &term))
    };
    let head = head(
        state,
        code,
        meme,
        translation,
        &canonical,
        &versions,
        indexable,
        photo.as_ref(),
    );
    let scene = match &scene_video {
        Some(video) if publishable => embed::scene(&embed::Scene {
            content: video,
            title: display_title,
            short_id: &meme.short_id,
            channel: embed::channel(video, &source_links)
                .filter(|name| code != "en" || !contains_non_english_script(name)),
            locale: code,
        }),
        Some(video) => embed::embed(&embed::Embed {
            content: Some(video),
            fallback_source_url: None,
            fallback_reason: None,
            embedding_allowed: true,
            title: display_title,
            representative: video.is_representative == Some(true),
            category: None,
            origin_year: None,
            locale: code,
            short_id: Some(&meme.short_id),
        }),
        None => Markup::default(),
    };
    // The language links name the translations that pass the gate, and this one.
    let versions: Vec<Version> = versions
        .into_iter()
        .filter(|version| version.linked || version.code == code)
        .collect();
    let document = EditionDocument {
        code,
        meme,
        translation,
        canonical: canonical.clone(),
        versions,
        source_links,
        scene,
        modified,
        passport: passport::section(passport.as_ref(), code),
        related,
        json_ld,
        english_core_under_review,
    };
    let locale = Locale::get(code).expect("an edition is a locale");
    html_in(
        StatusCode::OK,
        DYNAMIC_PAGE_CACHE,
        locale.info().lang.as_str(),
        document::page_in(
            site,
            &head,
            target,
            maud::html! { main { (edition_view::article(&document)) } },
            locale,
        ),
    )
}

/// `getRelatedMemes` with the translations of the related memes
/// (`includeEmptySummary`), as `RelatedMemes` in the edition.
async fn related_cards(
    state: &AppState,
    code: &'static str,
    meme: &MemeDocument,
    discovery: Option<&[String]>,
) -> Markup {
    let tag_ids: Vec<String> = meme.tags.iter().map(|tag| tag.tag_id.clone()).collect();
    let current = related::Current {
        id: &meme.id,
        short_id: &meme.short_id,
        tag_ids: &tag_ids,
    };
    let related =
        related::related_memes(&state.db, state.config.semantic_search_enabled, &current).await;
    let ids: Vec<&str> = related.iter().map(|card| card.short_id.as_str()).collect();
    let translated = match (ids.is_empty(), discovery) {
        (true, _) => Default::default(),
        (false, Some(discovery)) => localized::search(&state.db, code, &ids, discovery, true)
            .await
            .unwrap_or_default(),
        (false, None) => Default::default(),
    };
    related::similar_in(code, &related, &translated)
}

/// `dateModified` of a translation (02 §4.8): its `updated_at`, unless that
/// does not parse or is before the Korean first publication.
fn modified_at<'a>(meme: &MemeDocument, translation: &'a Stored) -> Option<&'a str> {
    let updated = translation.updated_at.as_deref()?;
    let time = dates::parse(updated)?;
    let published = meme.published_at.as_deref().and_then(dates::parse);
    published
        .is_none_or(|first| time >= first)
        .then_some(updated)
}

/// The metadata of `generateMetadata`: the edition's title and description,
/// `noindex, follow` when the translation is not indexed, Korean and the
/// translations that pass the edition gate with `x-default` (Korean), and the
/// translation's share card.
#[allow(clippy::too_many_arguments)]
fn head(
    state: &AppState,
    code: &'static str,
    meme: &MemeDocument,
    translation: &Stored,
    canonical: &str,
    versions: &[Version],
    indexable: bool,
    photo: Option<&(String, Option<String>)>,
) -> Head {
    let site = &state.pages.site;
    let korean = meme.path();
    let paired: Vec<&Version> = versions.iter().filter(|version| version.indexed).collect();
    let languages = std::iter::once(("ko".to_owned(), korean.clone()))
        .chain(
            paired
                .iter()
                .map(|version| (version.hreflang.to_owned(), version.path.clone())),
        )
        .chain([("x-default".to_owned(), korean.clone())])
        .collect();
    let ms = |value: Option<&str>| value.and_then(js_date::parse_ms);
    let version = share_version_of(
        &[
            ms(meme.published_at.as_deref()),
            ms(modified_at(meme, translation)),
        ],
        photo,
    );
    let caution = translation
        .caution
        .as_deref()
        .is_some_and(|caution| !crate::routes::public::js::trim(caution).is_empty());
    let display_title = edition_display_title(code, translation.title(), &meme.title);
    let summary = presentation_prose(code, &meme.short_id, translation.summary());
    let meaning = presentation_prose(code, &meme.short_id, translation.description());
    Head {
        title: super::seo::edition_title(code, display_title),
        description: Some(super::seo::edition_description(
            code,
            &super::seo::EditionDescription {
                title: display_title,
                summary: &summary,
                meaning: &meaning,
                origin_year: super::sources::definite_year(meme.origin_year, &meme.year_precision),
                safety_level: &meme.safety_level,
                usage_example_count: translation.usage_examples.as_array().map_or(0, Vec::len),
                has_caution: caution,
            },
        )),
        robots: (!indexable).then_some(NOINDEX_FOLLOW),
        canonical: Some(canonical.to_owned()),
        languages,
        entry_languages: if code == "en" {
            vec![("ko".to_owned(), korean)]
        } else {
            Vec::new()
        },
        og_alternates: paired
            .iter()
            .filter(|version| version.code != code)
            .map(|version| version.open_graph)
            .collect(),
        image: Some(ShareImage {
            url: site.absolute(&format!("{canonical}/opengraph-image?v={version}")),
            mime: None,
            alt: display_title.to_owned(),
        }),
        edition: Some(code),
        ..Head::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_english_meme_keeps_reviewed_meaning_without_duplicate_provenance() {
        let value = "After the performance of 'Speed Up Losers' (말달리자).";
        assert_eq!(
            presentation_prose("en", "2hcxp8gw", value),
            "After the performance of 'Speed Up Losers'."
        );
        assert_eq!(presentation_prose("ko", "2hcxp8gw", value), value);
        assert_eq!(
            presentation_prose("en", "another-id", value),
            "English wording is under review. See the Korean-language entry."
        );
        assert_eq!(
            presentation_prose("en", "2hcxp8gw", "Arbitrary (한국어)"),
            "English wording is under review. See the Korean-language entry."
        );
        let aliases = [
            "Mudae reaction".to_owned(),
            "무대를 뒤집어 놓으셨다".to_owned(),
        ];
        assert_eq!(presentation_aliases("en", &aliases).as_ref(), &aliases[..1]);
        assert_eq!(presentation_aliases("ko", &aliases).as_ref(), &aliases);
    }

    #[test]
    fn core_review_state_respects_audited_english_and_preserves_other_editions() {
        assert!(!english_core_under_review(
            "en",
            "2hcxp8gw",
            "'Totally Turned the Stage Upside Down' (무대를 뒤집어 놓으셨다)",
            "무대를 뒤집어 놓으셨다",
            &["A reaction meme.", "After 'Speed Up Losers' (말달리자)."],
        ));
        assert!(english_core_under_review(
            "en",
            "other",
            "English",
            "원문",
            &["한국어"]
        ));
        assert!(english_core_under_review(
            "en",
            "other",
            "English 日本語",
            "원문",
            &["English meaning"]
        ));
        assert!(!english_core_under_review(
            "ja",
            "other",
            "日本語",
            "원문",
            &["한국어"]
        ));
    }

    #[test]
    fn the_path_names_an_edition_and_one_key() {
        assert_eq!(split("/en/memes/abc-x"), Some(("en", "abc-x")));
        assert_eq!(split("/zh-tw/memes/abc"), Some(("zh-tw", "abc")));
        assert_eq!(split("/ar/memes/abc"), None);
        assert_eq!(split("/en/memes/abc/opengraph-image"), None);
        assert_eq!(split("/memes/abc"), None);
    }
}
