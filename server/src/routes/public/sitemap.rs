//! Public sitemap, kept for an hour or until a catalogue edit.
//! Lists publishable canonical memes and their current, complete translations.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use sqlx::{AssertSqlSafe, Row};

use super::csp_report::now_ms;
use super::js_date;
use super::labels::meme_path;
use super::localized::{TRANSLATION_COLUMNS, Translation, explore_is_indexable};
use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::next_rules;
use crate::pages::cache::Freshness;
use crate::pages::cache::Timed;
use crate::pages::content_depth::{
    DEPTH_COLUMNS, RowDepthInput, is_indexed, is_listing_alias, is_publishable,
};
use crate::pages::essays::{self, COLUMNS as ESSAY_COLUMNS};
use crate::pages::{collections, directory, documents, home, records, weekly, works};
use crate::routes::ops::radar_text::iso_string;

const CACHE_TTL: Duration = Duration::from_secs(60 * 60);
const MAX_SITEMAP_URLS: usize = 50_000;
const PAGE: i64 = 1_000;
const PAGE_LIMIT: i64 = 49_000;
const SEO_CONTENT_LOCALES: [&str; 4] = ["en", "ja", "zh", "zh-tw"];
const STATIC_PAGES: [&str; 10] = [
    "/timeline",
    "/slang",
    "/weekly",
    "/memes",
    "/about",
    "/editorial",
    "/privacy",
    "/terms",
    "/contact",
    "/originals",
];

pub struct SitemapCache {
    snapshot: Timed<Arc<Snapshot>>,
}

impl SitemapCache {
    pub fn new(freshness: &Freshness) -> Self {
        Self {
            snapshot: Timed::new(CACHE_TTL, freshness),
        }
    }
}

struct Snapshot {
    body: String,
    explore_languages: Vec<(String, String)>,
}

async fn snapshot(state: &AppState) -> Arc<Snapshot> {
    state
        .pages
        .sitemap
        .snapshot
        .get_or_load(|| async {
            let (snapshot, available) = build(state).await;
            // An outage is not kept: the next request reads again.
            if available {
                Ok(snapshot)
            } else {
                Err(snapshot)
            }
        })
        .await
        .unwrap_or_else(|unavailable| unavailable)
}

pub(crate) async fn explore_languages(state: &AppState) -> Vec<(String, String)> {
    let site = super::labels::site_url(&state.config.site_url);
    snapshot(state)
        .await
        .explore_languages
        .iter()
        .filter_map(|(lang, url)| Some((lang.clone(), url.strip_prefix(site)?.to_owned())))
        .collect()
}

pub async fn sitemap(axum::extract::State(state): axum::extract::State<AppState>) -> Response {
    let snapshot = snapshot(&state).await;
    let cache_control = next_rules::config_cache_control("/sitemap.xml").unwrap_or_default();
    (
        [
            (CONTENT_TYPE, "application/xml"),
            (CACHE_CONTROL, cache_control),
        ],
        snapshot.body.clone(),
    )
        .into_response()
}

/// `toHrefLang`.
fn href_lang(locale: &str) -> &str {
    match locale {
        "zh" => "zh-Hans",
        "zh-tw" => "zh-Hant",
        other => other,
    }
}

struct Entry {
    url: String,
    languages: Vec<(String, String)>,
    last_modified: Option<i64>,
    change_frequency: &'static str,
    priority: &'static str,
}

impl Entry {
    fn new(url: String, change_frequency: &'static str, priority: &'static str) -> Self {
        Self {
            url,
            languages: Vec::new(),
            last_modified: None,
            change_frequency,
            priority,
        }
    }
}

struct Site<'a>(&'a str);

impl Site<'_> {
    fn absolute(&self, path: &str) -> String {
        format!("{}{path}", self.0)
    }

    fn home_languages(&self) -> Vec<(String, String)> {
        home::LANGUAGE_PATHS
            .iter()
            .map(|(language, path)| (language.to_string(), self.absolute(path)))
            .collect()
    }

    // The document helper returns paths for the HTML head renderer. XML
    // hreflang entries, like every other sitemap URL, must be absolute.
    fn pair_languages(&self, ko_path: &str, en_path: &str) -> Vec<(String, String)> {
        documents::en_trust::pair_languages(ko_path, en_path)
            .into_iter()
            .map(|(language, path)| (language, self.absolute(&path)))
            .collect()
    }
}

/// `validDate` for the text of a JSON timestamp.
fn valid_text_date(text: &str, now: i64) -> Option<i64> {
    js_date::evidence_ms(text.trim(), now)
}

/// `validDate` for a `Date` node-pg made: its `toISOString()` must pass too.
fn valid_ms(ms: Option<i64>, now: i64) -> Option<i64> {
    let text = iso_string(ms? as f64)?;
    js_date::evidence_ms(&text, now)
}

/// The entries before the memes; the index of `/explore` among them.
fn static_entries(site: &Site<'_>, now: i64) -> (Vec<Entry>, usize) {
    let mut entries = vec![Entry {
        languages: site.home_languages(),
        ..Entry::new(site.absolute("/ko"), "hourly", "0.8")
    }];
    for locale in SEO_CONTENT_LOCALES {
        entries.push(Entry {
            languages: site.home_languages(),
            ..Entry::new(
                site.absolute(&home::localized(locale, "/")),
                "daily",
                if locale == "en" { "1" } else { "0.8" },
            )
        });
    }
    entries.push(Entry::new(site.absolute("/collections"), "daily", "0.75"));
    for slug in collections::slugs().filter(|slug| matches!(*slug, "challenge" | "song" | "image"))
    {
        entries.push(Entry::new(
            site.absolute(&format!("/collections/{slug}")),
            "daily",
            "0.7",
        ));
    }
    let explore = entries.len();
    entries.push(Entry::new(site.absolute("/explore"), "daily", "0.6"));
    for path in STATIC_PAGES {
        let languages = documents::en_trust::TRUST_PAIRS
            .iter()
            .find(|(ko, _)| *ko == path)
            .map(|(ko, en)| site.pair_languages(ko, en))
            .unwrap_or_default();
        entries.push(Entry {
            last_modified: static_document_lastmod(path, now),
            languages,
            ..Entry::new(site.absolute(path), "daily", "0.6")
        });
    }
    for (ko, en) in documents::en_trust::TRUST_PAIRS {
        entries.push(Entry {
            last_modified: static_document_lastmod(en, now),
            languages: site.pair_languages(ko, en),
            ..Entry::new(site.absolute(en), "monthly", "0.5")
        });
    }
    for issue in weekly::issues() {
        entries.push(Entry {
            last_modified: valid_text_date(
                &issue.modified.unwrap_or(issue.published).to_string(),
                now,
            ),
            ..Entry::new(site.absolute(&issue.path()), "weekly", "0.6")
        });
    }
    entries.push(Entry {
        last_modified: static_document_lastmod("/guides", now),
        languages: site.pair_languages("/guides", documents::en_guides::INDEX_PATH),
        ..Entry::new(site.absolute("/guides"), "monthly", "0.6")
    });
    entries.push(Entry {
        last_modified: static_document_lastmod(documents::en_guides::INDEX_PATH, now),
        languages: site.pair_languages("/guides", documents::en_guides::INDEX_PATH),
        ..Entry::new(
            site.absolute(documents::en_guides::INDEX_PATH),
            "weekly",
            "0.7",
        )
    });
    for slug in documents::en_guides::slugs() {
        let path = format!("/en/guides/{slug}");
        entries.push(Entry {
            last_modified: static_document_lastmod(&path, now),
            ..Entry::new(site.absolute(&path), "monthly", "0.7")
        });
    }
    for slug in documents::guides::slugs() {
        let path = format!("/guides/{slug}");
        entries.push(Entry {
            last_modified: static_document_lastmod(&path, now),
            ..Entry::new(site.absolute(&path), "monthly", "0.6")
        });
    }
    (entries, explore)
}

/// The revision date a document displays (`documents::revised_on`).
fn static_document_lastmod(path: &str, now: i64) -> Option<i64> {
    documents::revised_on(path).and_then(|date| valid_text_date(date, now))
}

/// Dates and eligible translation counts for localized landing pages.
#[derive(Default)]
struct Localized {
    explore_counts: HashMap<&'static str, usize>,
    modified: HashMap<&'static str, i64>,
    /// Listed memes mapped to a work in `works.json`, for the work hubs.
    work_memes: HashSet<String>,
}

async fn build(state: &AppState) -> (Arc<Snapshot>, bool) {
    let site = Site(super::labels::site_url(&state.config.site_url));
    let now = now_ms();
    let (mut entries, explore_index) = static_entries(&site, now);
    let static_count = entries.len();
    let mut localized = Localized::default();
    let available = Memes { site: &site, now }
        .add_all(&state.db, &mut entries, &mut localized)
        .await
        .is_ok();
    if available {
        for (index, locale) in SEO_CONTENT_LOCALES.iter().enumerate() {
            entries[1 + index].last_modified = localized.modified.get(locale).copied();
        }
        let catalog = directory::load(&state.pages, &state.db).await;
        add_work_hubs(
            &site,
            &mut entries,
            &localized.work_memes,
            catalog.as_deref(),
            now,
        );
        if let Some(catalog) = catalog {
            let recorded = records::recorded(&catalog);
            if !recorded.is_empty() {
                let last_modified = recorded
                    .iter()
                    .filter_map(|(item, _)| {
                        let example = records::article_conversation(
                            &item.short_id,
                            &item.title,
                            item.red,
                            true,
                        )?;
                        valid_text_date(example.revised.as_deref()?, now)
                    })
                    .max();
                entries.push(Entry {
                    last_modified,
                    ..Entry::new(site.absolute(records::PATH), "weekly", "0.7")
                });
            }
        }
        add_localized_explore(&site, &mut entries, explore_index, &localized);
    } else {
        entries.truncate(static_count);
    }
    entries.truncate(MAX_SITEMAP_URLS);
    (
        Arc::new(Snapshot {
            body: serialize(&entries),
            explore_languages: entries[explore_index].languages.clone(),
        }),
        available,
    )
}

/// The work hubs the route serves: `works::is_public_hub` over the memes this
/// sitemap lists.
fn add_work_hubs(
    site: &Site<'_>,
    entries: &mut Vec<Entry>,
    listed: &HashSet<String>,
    catalog: Option<&directory::Catalog>,
    now: i64,
) {
    let hubs: Vec<&str> = works::hub_slugs()
        .filter(|slug| works::is_public_hub(slug, |id| listed.contains(id)))
        .collect();
    if !hubs.is_empty() {
        entries.push(Entry::new(
            site.absolute(works::INDEX_PATH),
            "weekly",
            "0.6",
        ));
    }
    for slug in hubs {
        let last_modified = catalog
            .and_then(|items| works::comparison_date(items, slug))
            .and_then(|date| valid_text_date(date, now));
        entries.push(Entry {
            last_modified,
            ..Entry::new(site.absolute(&format!("/works/{slug}")), "weekly", "0.6")
        });
    }
}

/// The localized explore pages that list enough memes, and their languages
/// on the Korean one.
fn add_localized_explore(
    site: &Site<'_>,
    entries: &mut Vec<Entry>,
    explore_index: usize,
    localized: &Localized,
) {
    let active: Vec<&str> = SEO_CONTENT_LOCALES
        .iter()
        .copied()
        .filter(|locale| {
            explore_is_indexable(localized.explore_counts.get(locale).copied().unwrap_or(0))
        })
        .collect();
    if active.is_empty() {
        return;
    }
    let mut languages = vec![("ko".to_owned(), site.absolute("/explore"))];
    for locale in &active {
        let url = site.absolute(&home::localized(locale, "/explore"));
        languages.push((href_lang(locale).to_owned(), url));
    }
    let default = languages
        .iter()
        .find(|(lang, _)| lang == "en")
        .map_or_else(|| languages[0].1.clone(), |(_, url)| url.clone());
    languages.push(("x-default".to_owned(), default));
    entries[explore_index].languages = languages.clone();
    for locale in active {
        entries.push(Entry {
            last_modified: localized.modified.get(locale).copied(),
            languages: languages.clone(),
            ..Entry::new(
                site.absolute(&home::localized(locale, "/explore")),
                "daily",
                "0.65",
            )
        });
    }
}

// `DEPTH_SELECT` with the translations, a thousand rows at a time, newest
// published first and then by id (the tie-breaker of the TypeScript).
fn page_sql() -> String {
    format!(
        "select m.short_id, m.slug, m.title, m.safety_level::text = 'red' as red,
                floor(extract(epoch from m.updated_at) * 1000)::bigint as updated_ms,
                floor(extract(epoch from m.published_at) * 1000)::bigint as published_ms,
                floor(extract(epoch from m.content_reviewed_at) * 1000)::bigint as reviewed_ms,
                {ESSAY_COLUMNS}, {DEPTH_COLUMNS}, {TRANSLATION_COLUMNS}
           from public.memes m \
          where m.moderation_status in ('approved', 'limited') \
          order by m.published_at desc nulls last, m.id desc \
          limit {PAGE} offset $1"
    )
}

struct Memes<'a> {
    site: &'a Site<'a>,
    now: i64,
}

impl Memes<'_> {
    /// Adds complete entries, or returns `Err` if a page cannot be read.
    async fn add_all(
        &self,
        db: &Db,
        entries: &mut Vec<Entry>,
        localized: &mut Localized,
    ) -> Result<(), ()> {
        let sql = page_sql();
        let mut from = 0;
        while from < PAGE_LIMIT {
            let sql = sql.clone();
            let rows = db
                .with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
                    Box::pin(async move {
                        sqlx::query(AssertSqlSafe(sql))
                            .bind(from)
                            .fetch_all(tx)
                            .await
                    })
                })
                .await
                .map_err(|error| tracing::warn!(%error, "sitemap catalog page"))?;
            for row in &rows {
                self.add(row, entries, localized)
                    .map_err(|error| tracing::warn!(%error, "sitemap catalog row"))?;
            }
            if (rows.len() as i64) < PAGE {
                break;
            }
            from += PAGE;
        }
        Ok(())
    }

    fn add(
        &self,
        row: &sqlx::postgres::PgRow,
        entries: &mut Vec<Entry>,
        localized: &mut Localized,
    ) -> Result<(), sqlx::Error> {
        let short_id: String = row.try_get("short_id")?;
        let depth = RowDepthInput::read(row)?;
        if is_listing_alias(&short_id) || !is_publishable(&depth.input()) {
            return Ok(());
        }
        if works::work_for(&short_id).is_some() {
            localized.work_memes.insert(short_id.clone());
        }
        let slug: String = row.try_get("slug")?;
        let updated_ms: Option<i64> = row.try_get("updated_ms")?;
        let published_ms: Option<i64> = row.try_get("published_ms")?;
        let reviewed_ms: Option<i64> = row.try_get("reviewed_ms")?;
        let raw: String = row.try_get("translations")?;
        let rows: Vec<Translation> =
            serde_json::from_str(&raw).map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        // `reviewedTranslations`: a later row of a locale replaces an earlier
        // one that passed (`Map.set`).
        let translations: Vec<(&'static str, &Translation)> = SEO_CONTENT_LOCALES
            .iter()
            .filter_map(|locale| {
                rows.iter()
                    .rev()
                    .find(|t| {
                        t.locale == *locale && updated_ms.is_some_and(|ms| t.is_indexable(ms))
                    })
                    .map(|found| (*locale, found))
            })
            .collect();
        let korean_path = meme_path(&short_id, &slug);
        let localized_url = |locale: &str, translation: &Translation| {
            let path = meme_path(&short_id, translation.slug(&slug));
            self.site.absolute(&home::localized(locale, &path))
        };
        let mut languages = vec![("ko".to_owned(), self.site.absolute(&korean_path))];
        for (locale, translation) in &translations {
            languages.push((
                href_lang(locale).to_owned(),
                localized_url(locale, translation),
            ));
        }
        languages.push(("x-default".to_owned(), self.site.absolute(&korean_path)));
        let lastmod = |modified| {
            valid_ms(modified, self.now)
                .filter(|at| published_ms.is_none_or(|published| *at >= published))
        };
        let translated_lastmod = |updated: &str| lastmod(js_date::parse_ms(updated));

        for (locale, translation) in &translations {
            *localized.explore_counts.entry(locale).or_default() += 1;
            if let Some(at) = translated_lastmod(&translation.updated_at) {
                let latest = localized.modified.entry(locale).or_insert(at);
                *latest = (*latest).max(at);
            }
        }
        // The hubs above count every public meme; only an indexed one is listed.
        if !is_indexed(&short_id, &depth.input()) {
            return Ok(());
        }
        if entries.len() < MAX_SITEMAP_URLS {
            let edition_date = essays::from_row(row, &short_id, &depth)?
                .and_then(|story| lastmod(js_date::parse_ms(&story.reviewed)));
            let example_date = records::article_conversation(
                &short_id,
                row.try_get("title")?,
                row.try_get("red")?,
                true,
            )
            .and_then(|example| example.revised.as_deref())
            .and_then(|stamp| lastmod(js_date::parse_ms(stamp)));
            entries.push(Entry {
                last_modified: lastmod(reviewed_ms)
                    .max(example_date)
                    .max(edition_date)
                    .or_else(|| valid_ms(published_ms, self.now)),
                languages: languages.clone(),
                ..Entry::new(self.site.absolute(&korean_path), "weekly", "0.8")
            });
        }
        for (locale, translation) in &translations {
            if entries.len() >= MAX_SITEMAP_URLS {
                break;
            }
            entries.push(Entry {
                last_modified: translated_lastmod(&translation.updated_at),
                languages: languages.clone(),
                ..Entry::new(localized_url(locale, translation), "weekly", "0.75")
            });
        }
        Ok(())
    }
}

fn serialize(entries: &[Entry]) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"");
    if entries.iter().any(|entry| !entry.languages.is_empty()) {
        out.push_str(" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n");
    } else {
        out.push_str(">\n");
    }
    for entry in entries {
        out.push_str("<url>\n");
        out.push_str(&format!("<loc>{}</loc>\n", entry.url));
        for (lang, href) in &entry.languages {
            out.push_str(&format!(
                "<xhtml:link rel=\"alternate\" hreflang=\"{lang}\" href=\"{href}\" />\n"
            ));
        }
        if let Some(text) = entry.last_modified.and_then(|ms| iso_string(ms as f64)) {
            out.push_str(&format!("<lastmod>{text}</lastmod>\n"));
        }
        out.push_str(&format!(
            "<changefreq>{}</changefreq>\n",
            entry.change_frequency
        ));
        out.push_str(&format!("<priority>{}</priority>\n", entry.priority));
        out.push_str("</url>\n");
    }
    out.push_str("</urlset>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_and_languages_follow_i18n_routing() {
        assert_eq!(home::localized("en", "/"), "/");
        assert_eq!(home::localized("zh-tw", "/explore"), "/zh-tw/explore");
        assert_eq!(home::localized("ko", "/memes/a-b"), "/memes/a-b");
        assert_eq!(href_lang("zh"), "zh-Hans");
        let site = Site("https://catchmeme.com");
        assert_eq!(site.absolute("/"), "https://catchmeme.com/");
        let languages = site.home_languages();
        assert_eq!(languages[0].1, "https://catchmeme.com/ko");
        assert_eq!(
            languages.last().unwrap(),
            &("x-default".to_owned(), "https://catchmeme.com/".to_owned())
        );
    }

    #[test]
    fn static_paired_languages_are_absolute_and_reciprocal() {
        let site = Site("https://memes.example");
        let (entries, explore) = static_entries(&site, 1_798_000_000_000);
        let xml = serialize(&entries);
        let mut pairs = documents::en_trust::TRUST_PAIRS.to_vec();
        pairs.push(("/guides", documents::en_guides::INDEX_PATH));

        for (ko, en) in pairs {
            let expected = vec![
                ("ko".to_owned(), site.absolute(ko)),
                ("en".to_owned(), site.absolute(en)),
                ("x-default".to_owned(), site.absolute(en)),
            ];
            for path in [ko, en] {
                let url = site.absolute(path);
                let matching: Vec<_> = entries.iter().filter(|entry| entry.url == url).collect();
                assert_eq!(matching.len(), 1, "{path}");
                assert_eq!(matching[0].languages, expected, "{path}");
                assert!(matching[0].languages.iter().any(|(_, href)| href == &url));
            }
            for (language, url) in &expected {
                let link = format!(
                    r#"<xhtml:link rel="alternate" hreflang="{language}" href="{url}" />"#
                );
                assert_eq!(xml.matches(link.as_str()).count(), 2, "{link}");
            }
        }

        assert!(!xml.contains("href=\"/"));
        for (language, path) in home::LANGUAGE_PATHS {
            if language == "x-default" {
                continue;
            }
            let url = site.absolute(path);
            let entry = entries.iter().find(|entry| entry.url == url).unwrap();
            assert_eq!(entry.languages, site.home_languages(), "{path}");
        }
        assert_eq!(entries[explore].url, site.absolute("/explore"));
        assert!(entries[explore].languages.is_empty());
    }

    #[test]
    fn serialization_is_resolve_sitemap() {
        let entries = [Entry {
            last_modified: Some(1_795_998_055_949),
            ..Entry::new("https://catchmeme.com/about".to_owned(), "daily", "0.6")
        }];
        assert_eq!(
            serialize(&entries),
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<url>\n<loc>https://catchmeme.com/about</loc>\n<lastmod>2026-11-30T00:20:55.949Z</lastmod>\n<changefreq>daily</changefreq>\n<priority>0.6</priority>\n</url>\n</urlset>\n"
        );
    }
}
