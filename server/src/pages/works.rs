//! Editorial work facts and verified short-id associations shipped with the app.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;
use sqlx::Row;

use super::document::{self, Head, Site};
use super::kit::{self, Icon};
use super::{error, html as html_response, json_ld, meme_detail, not_found, path_and_query};
use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::routes::public::explore_previews;
use crate::routes::public::labels::meme_path;
use crate::routes::public::meme_delivery::{PreviewContent, normalize_source_url};

const MIN_HUB_MEMES: usize = 3;
const NOINDEX_FOLLOW: &str = "noindex, follow";
const FILE: &str = include_str!("../../../data/works/works.json");

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    Film,
    Drama,
    Variety,
}

impl WorkKind {
    fn label(self) -> &'static str {
        match self {
            Self::Film => "영화",
            Self::Drama => "드라마",
            Self::Variety => "예능",
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct FactsSource {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct Work {
    pub slug: String,
    pub title: String,
    pub kind: WorkKind,
    pub source: String,
    pub network_or_distributor: Option<String>,
    pub years: String,
    pub director: Option<String>,
    pub cast: Vec<String>,
    pub facts_source: FactsSource,
    pub kmdb_id: Option<String>,
    pub intro: String,
    pub intro_sources: Vec<String>,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub english_title: Option<String>,
    #[serde(default)]
    pub production_companies: Vec<String>,
    pub license: String,
}

#[derive(Deserialize)]
struct Catalog {
    version: u32,
    works: Vec<Work>,
    memes: HashMap<String, String>,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let catalog: Catalog = serde_json::from_str(FILE).expect("valid works.json");
    assert_eq!(catalog.version, 1, "supported works catalog version");
    catalog
});

fn lookup(slug: &str) -> Option<&'static Work> {
    CATALOG.works.iter().find(|work| work.slug == slug)
}

/// An editorial association independent of current publication status.
pub fn work_for(short_id: &str) -> Option<&'static Work> {
    CATALOG.memes.get(short_id).and_then(|slug| lookup(slug))
}

/// File candidates. A caller must check the live catalog before linking a hub.
pub fn hub_slugs() -> impl Iterator<Item = &'static str> {
    CATALOG
        .works
        .iter()
        .filter(|work| {
            (200..=400).contains(&work.intro.chars().count())
                && !work.intro_sources.is_empty()
                && short_ids(&work.slug).count() >= MIN_HUB_MEMES
        })
        .map(|work| work.slug.as_str())
}

fn short_ids<'a>(slug: &'a str) -> impl Iterator<Item = &'static str> + 'a {
    CATALOG
        .memes
        .iter()
        .filter(move |(_, work_slug)| work_slug.as_str() == slug)
        .map(|(short_id, _)| short_id.as_str())
}

fn fact(label: &str, value: &str) -> Markup {
    html! {
        div class="min-w-0 rounded-xl bg-surface-2 px-3 py-2" {
            dt class="text-sm text-muted" { (label) }
            dd class="text-base font-semibold [overflow-wrap:anywhere]" { (value) }
        }
    }
}

fn facts(work: &Work) -> Markup {
    html! {
        dl class="flex flex-wrap gap-2" {
            (fact("종류", work.kind.label()))
            @if let Some(network) = &work.network_or_distributor {
                (fact(if work.kind == WorkKind::Film { "배급" } else { "방송·공개" }, network))
            }
            (fact(if work.kind == WorkKind::Film { "제작연도" } else { "방영·공개 연도" }, &work.years))
            @if let Some(director) = &work.director {
                (fact("감독", director))
            }
            @if !work.cast.is_empty() {
                (fact("주요 출연", &work.cast.join(" · ")))
            }
            @if !work.production_companies.is_empty() {
                (fact("제작사", &work.production_companies.join(" · ")))
            }
        }
    }
}

fn attribution(work: &Work) -> Markup {
    html! {
        p class="text-sm text-muted" {
            "작품 정보: "
            a href=(work.facts_source.url) class="underline underline-offset-4 hover:text-foreground" {
                (work.facts_source.label)
            }
            " · " (work.license)
        }
    }
}

/// The detail page supplies a hub link only when the public count permits it.
pub fn work_block(work: &Work, hub_href: Option<&str>) -> Markup {
    html! {
        section aria-labelledby="meme-origin-work" data-detail-order="origin-work" class="space-y-3 rounded-2xl border border-border bg-surface p-4 [word-break:keep-all]" {
            h2 id="meme-origin-work" class="text-lg font-bold" { (kit::lead(Icon::Play, "이 밈이 나온 작품")) }
            p class="text-base font-bold" { (work.title) }
            (facts(work))
            (attribution(work))
            @if let Some(href) = hub_href {
                (kit::chip_link(Icon::ChevronRight, href, "같은 작품의 밈 보기"))
            }
        }
    }
}

struct LinkedMeme {
    id: String,
    short_id: String,
    slug: String,
    title: String,
    summary: String,
}

/// The live filter is shared by the hub, and is available to sitemap and detail
/// callers. Switch this read to the L2 publication gate when integrating it.
async fn public_memes(db: &Db, slug: &str) -> Result<Vec<LinkedMeme>, sqlx::Error> {
    let ids: Vec<_> = short_ids(slug)
        .filter(|id| !meme_detail::is_canonical_alias(id))
        .collect();
    if ids.len() < MIN_HUB_MEMES {
        return Ok(Vec::new());
    }
    let rows = db
        .with_identity(&DbIdentity::anon(), IdentityOptions::default(), move |conn| {
            Box::pin(async move {
                sqlx::query(
                    "select m.id::text as id, m.short_id, m.slug, m.title, m.summary,
                        (select coalesce(json_agg(row_to_json(c)), '[]'::json)::text
                           from public.meme_contents c
                          where c.meme_id = m.id and c.type in ('video', 'embed')
                            and c.moderation_status = 'approved' and c.availability = 'live') as videos
                     from public.memes m
                     where m.short_id = any($1) and m.moderation_status in ('approved', 'limited')
                       and m.published_at is not null and m.origin_kind = 'catalog'
                     order by m.published_at desc, m.id desc",
                )
                .bind(ids)
                .fetch_all(conn)
                .await
            })
        })
        .await?;
    let mut memes = Vec::with_capacity(rows.len());
    let mut candidates = Vec::new();
    for row in rows {
        let id: String = row.try_get("id")?;
        let videos: &str = row.try_get("videos")?;
        let videos: Vec<PreviewContent> =
            serde_json::from_str(videos).map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        for video in videos {
            let is_supported = video
                .url
                .as_deref()
                .and_then(normalize_source_url)
                .is_some_and(|source| {
                    video.content_id.as_deref() == Some(source.external_id.as_str())
                        && (source.platform != "instagram"
                            || !source.canonical_url.contains("/p/")
                            || video.manual_video_verified == Some(true))
                });
            if is_supported {
                candidates.push((id.clone(), vec![video]));
            }
        }
        memes.push(LinkedMeme {
            id,
            short_id: row.try_get("short_id")?,
            slug: row.try_get("slug")?,
            title: row.try_get("title")?,
            summary: row.try_get("summary")?,
        });
    }

    // Each eligible video is checked independently so multiple clips on one
    // meme never prevent a valid clip from counting or inflate the meme count.
    let candidate_ids: Vec<_> = candidates.iter().map(|(id, _)| id.clone()).collect();
    let previews = explore_previews::ledger_previews(db, candidates).await?;
    let with_video: HashSet<_> = candidate_ids
        .into_iter()
        .zip(previews)
        .filter(|(_, preview)| !preview.is_empty())
        .map(|(id, _)| id)
        .collect();
    memes.retain(|meme| with_video.contains(&meme.id));
    Ok(memes)
}

/// The same threshold as the route. Useful to callers that emit hub links.
pub async fn hub_is_available(db: &Db, slug: &str) -> Result<bool, sqlx::Error> {
    if !hub_slugs().any(|candidate| candidate == slug) {
        return Ok(false);
    }
    Ok(public_memes(db, slug).await?.len() >= MIN_HUB_MEMES)
}

pub async fn page(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let site = &state.pages.site;
    let target = path_and_query(&request);
    let missing =
        || not_found::response_titled(site, target, "이 작품은 아직 없어요", NOINDEX_FOLLOW);
    let Some(work) = lookup(&slug).filter(|_| hub_slugs().any(|candidate| candidate == slug))
    else {
        return missing();
    };

    match public_memes(&state.db, &slug).await {
        Ok(memes) if memes.len() >= MIN_HUB_MEMES => {
            html_response(StatusCode::OK, hub(site, target, work, &memes))
        }
        Ok(_) => missing(),
        Err(error) => {
            tracing::warn!(%error, "work page read failed");
            error::response(site, target)
        }
    }
}

fn hub(site: &Site, target: &str, work: &Work, memes: &[LinkedMeme]) -> Markup {
    let path = format!("/works/{}", work.slug);
    let title = format!("{}에서 나온 밈", work.title);
    let heading = format!("이 작품의 밈 {}개", memes.len());
    let head = Head {
        title: title.clone(),
        description: Some(format!(
            "{}의 작품 정보와 영상이 있는 밈 {}개를 확인해 보세요.",
            work.title,
            memes.len()
        )),
        canonical: Some(path.clone()),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-3xl space-y-8 px-4 pb-14 pt-8 [word-break:keep-all]" {
            @if work.kind == WorkKind::Film {
                (json_ld::movie(site, &path, work))
            }
            header class="space-y-3 rounded-2xl border border-border bg-surface p-4 sm:p-6" {
                h1 class="page-title" { (title) }
                @for title in work.original_title.iter().chain(&work.english_title) {
                    p class="text-base text-muted" { (title) }
                }
                (facts(work))
                (attribution(work))
            }
            section aria-labelledby="work-intro" class="space-y-2" {
                h2 id="work-intro" class="text-xl font-bold" { (kit::lead(Icon::BookOpen, "작품과 밈의 연결")) }
                p class="text-base leading-relaxed" { (work.intro) }
                ol aria-label="편집 소개 출처" class="list-decimal space-y-1 pl-5 text-sm text-muted" {
                    @for (index, source) in work.intro_sources.iter().enumerate() {
                        li {
                            a href=(source) class="underline underline-offset-4 hover:text-foreground" { "편집 소개 출처 " (index + 1) }
                        }
                    }
                }
            }
            section aria-labelledby="work-memes" class="space-y-3" {
                h2 id="work-memes" class="text-xl font-bold" { (kit::lead(Icon::Layers, &heading)) }
                ul class="grid gap-2 sm:grid-cols-2" {
                    @for meme in memes {
                        li {
                            a href=(meme_path(&meme.short_id, &meme.slug)) class="block h-full rounded-xl border border-border bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                                span class="block text-base font-bold" { (kit::lead(Icon::Play, &meme.title)) }
                                @if !meme.summary.is_empty() && meme.summary != meme.title {
                                    span class="mt-1 block text-base text-muted" { (meme.summary) }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    document::page(site, &head, target, main)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_matches_the_work_and_publication_contract() {
        let slugs: HashSet<_> = CATALOG
            .works
            .iter()
            .map(|work| work.slug.as_str())
            .collect();
        assert_eq!(slugs.len(), CATALOG.works.len());
        assert!(
            CATALOG
                .memes
                .keys()
                .all(|id| { id.len() == 8 && id.bytes().all(|byte| byte.is_ascii_alphanumeric()) })
        );
        assert!(
            CATALOG
                .memes
                .values()
                .all(|slug| slugs.contains(slug.as_str()))
        );

        for work in &CATALOG.works {
            let url = url::Url::parse(&work.facts_source.url).unwrap();
            assert_eq!(url.scheme(), "https");
            match work.kind {
                WorkKind::Film => {
                    let id = work.kmdb_id.as_ref().unwrap();
                    assert_eq!(work.source, "kmdb_detail");
                    assert_eq!(work.facts_source.label, "KMDb(한국영상자료원) 작품 상세");
                    assert_eq!(url.host_str(), Some("www.kmdb.or.kr"));
                    assert_eq!(
                        url.path(),
                        format!("/db/kor/detail/movie/{}/{}", &id[..1], &id[1..])
                    );
                    assert!(work.years.parse::<u16>().is_ok());
                }
                WorkKind::Drama | WorkKind::Variety => {
                    assert!(matches!(
                        work.source.as_str(),
                        "broadcaster_program" | "streaming_program"
                    ));
                    assert!(work.kmdb_id.is_none());
                    assert!(work.facts_source.label.ends_with(" 공식 페이지"));
                }
            }
            assert!(!work.license.is_empty());
            if short_ids(&work.slug).count() >= MIN_HUB_MEMES {
                assert!(
                    (200..=400).contains(&work.intro.chars().count()),
                    "{}",
                    work.slug
                );
                assert!(!work.intro_sources.is_empty(), "{}", work.slug);
            }
            for url in &work.intro_sources {
                assert_eq!(url::Url::parse(url).unwrap().scheme(), "https");
            }
        }
        assert!(hub_slugs().count() >= 8);
        assert!(hub_slugs().any(|slug| slug == "friend-2001"));
        assert!(!hub_slugs().any(|slug| slug == "my-sassy-girl-2001"));
        assert!(work_for("no-match").is_none());
    }

    #[test]
    fn work_block_has_visible_facts_and_optional_hub_link() {
        let work = work_for("xyfnse8f").expect("mapped meme");
        assert_eq!(work.slug, "friend-2001");

        let block = work_block(work, None).into_string();
        assert!(block.contains("이 밈이 나온 작품"));
        assert!(block.contains("<dl"));
        assert!(block.contains("제작연도"));
        assert!(block.contains("2001"));
        assert!(block.contains("곽경택"));
        assert!(block.contains("KMDb(한국영상자료원) 작품 상세"));
        assert!(block.contains(&work.facts_source.url));
        assert!(!block.contains("/works/"));
        let linked = work_block(work, Some("/works/friend-2001")).into_string();
        assert!(linked.contains(r#"href="/works/friend-2001""#));
    }

    #[test]
    fn movie_json_ld_only_exposes_facts() {
        let site = Site {
            url: "https://catchmeme.com".to_owned(),
            ga_id: None,
            adsense_client: None,
            adsense_auto_ads: false,
            css_href: String::new(),
            js_href: String::new(),
            page_js: Vec::new(),
            page_css: Vec::new(),
        };
        let work = work_for("xyfnse8f").unwrap();
        let rendered = json_ld::movie(&site, "/works/friend-2001", work).into_string();
        let (_, contents) = rendered.split_once('>').expect("script open");
        let data: serde_json::Value =
            serde_json::from_str(contents.strip_suffix("</script>").expect("script close"))
                .expect("valid movie JSON");
        assert_eq!(data["@type"], "Movie");
        assert_eq!(data["name"], "친구");
        assert_eq!(data["dateCreated"], "2001");
        assert_eq!(data["director"][0]["name"], "곽경택");
        assert_eq!(data["actor"][0]["name"], "유오성");
        assert_eq!(data["productionCompany"][0]["name"], "㈜시네라인Ⅱ");
        assert_eq!(data["sameAs"], work.facts_source.url);
        for absent in [
            "image",
            "description",
            "aggregateRating",
            "trailer",
            "datePublished",
        ] {
            assert!(data.get(absent).is_none());
        }
    }
}
