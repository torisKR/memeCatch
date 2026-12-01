//! Film facts from the Korean Film Archive and the catalog's verified links.

use std::collections::BTreeMap;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use sqlx::{AssertSqlSafe, Row};

use super::document::{self, Head, Site};
use super::kit::{self, Icon};
use super::{error, html as html_response, json_ld, not_found, path_and_query};
use crate::AppState;
use crate::db::{Db, DbIdentity, IdentityOptions};
use crate::routes::public::{explore_previews, labels::meme_path};

const MIN_INDEXABLE_MEMES: usize = 2;
const NOINDEX_FOLLOW: &str = "noindex, follow";
const WORK_COLUMNS: &str = "w.slug, w.title, w.original_title, w.english_title, w.production_year,
                            w.directors, w.principal_cast, w.production_companies,
                            w.kmdb_url, w.source_url, w.source_label, w.source_license";

pub(super) struct Work {
    slug: String,
    pub(super) title: String,
    pub(super) original_title: Option<String>,
    pub(super) english_title: Option<String>,
    pub(super) production_year: i16,
    pub(super) directors: Vec<String>,
    pub(super) principal_cast: Vec<String>,
    pub(super) production_companies: Vec<String>,
    pub(super) kmdb_url: String,
    source_url: String,
    source_label: String,
    source_license: String,
}

impl Work {
    fn from_row(row: &sqlx::postgres::PgRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            slug: row.try_get("slug")?,
            title: row.try_get("title")?,
            original_title: row.try_get("original_title")?,
            english_title: row.try_get("english_title")?,
            production_year: row.try_get("production_year")?,
            directors: row.try_get("directors")?,
            principal_cast: row.try_get("principal_cast")?,
            production_companies: row.try_get("production_companies")?,
            kmdb_url: row.try_get("kmdb_url")?,
            source_url: row.try_get("source_url")?,
            source_label: row.try_get("source_label")?,
            source_license: row.try_get("source_license")?,
        })
    }
}

struct LinkedMeme {
    id: String,
    short_id: String,
    slug: String,
    title: String,
    summary: String,
}

fn canonical_aliases() -> [&'static str; super::meme_detail::CANONICAL_ALIASES.len()] {
    super::meme_detail::CANONICAL_ALIASES.map(|(alias, _)| alias)
}

fn work_path(slug: &str) -> String {
    format!("/works/{slug}")
}

fn attribution(work: &Work) -> Markup {
    html! {
        a href=(work.source_url) class="text-sm text-muted underline underline-offset-4 hover:text-foreground" {
            "출처: " (work.source_label)
        }
    }
}

fn facts(work: &Work, cast_limit: usize, show_companies: bool) -> Markup {
    html! {
        dl class="flex flex-wrap gap-2" {
            (kit::labeled_fact(Icon::Calendar, "제작연도", &format!("{}년", work.production_year)))
            @if !work.directors.is_empty() {
                (kit::labeled_fact(Icon::Play, "감독", &work.directors.join(" · ")))
            }
            @if !work.principal_cast.is_empty() {
                (kit::labeled_fact(Icon::MessagesSquare, "출연", &work.principal_cast[..cast_limit.min(work.principal_cast.len())].join(" · ")))
            }
            @if show_companies && !work.production_companies.is_empty() {
                (kit::labeled_fact(Icon::Layers, "제작사", &work.production_companies.join(" · ")))
            }
        }
    }
}

fn origin_block(works: &[Work]) -> Markup {
    html! {
        @if !works.is_empty() {
            section aria-labelledby="meme-origin-work" data-detail-order="origin-work" class="space-y-3 rounded-2xl border border-border bg-surface p-4 [word-break:keep-all]" {
                h2 id="meme-origin-work" class="text-lg font-bold" { (kit::lead(Icon::Play, "이 밈이 나온 작품")) }
                @for work in works {
                    div class="space-y-2" {
                        p class="text-base font-bold" { (work.title) }
                        (facts(work, 3, false))
                        div class="flex flex-wrap items-center gap-x-3 gap-y-2" {
                            (kit::chip_link(Icon::ChevronRight, &work_path(&work.slug), "작품과 관련 밈 보기"))
                            (attribution(work))
                        }
                    }
                }
            }
        }
    }
}

pub(super) async fn for_meme(db: &Db, meme_id: &str) -> Markup {
    let works = load_for_meme(db, meme_id)
        .await
        .inspect_err(|error| tracing::warn!(%error, "meme work lookup failed"))
        .unwrap_or_default();
    origin_block(&works)
}

async fn load_for_meme(db: &Db, meme_id: &str) -> Result<Vec<Work>, sqlx::Error> {
    let sql = format!(
        "select {WORK_COLUMNS} from public.kmdb_works w
         join public.meme_works mw on mw.work_id = w.kmdb_id
         where mw.meme_id = $1::uuid order by w.slug"
    );
    let id = meme_id.to_owned();
    let works = db
        .with_identity(
            &DbIdentity::anon(),
            IdentityOptions::default(),
            move |conn| {
                Box::pin(async move {
                    sqlx::query(AssertSqlSafe(sql.as_str()))
                        .bind(id)
                        .fetch_all(conn)
                        .await?
                        .iter()
                        .map(Work::from_row)
                        .collect::<Result<Vec<_>, _>>()
                })
            },
        )
        .await?;
    if works.is_empty()
        || explore_previews::public_live_video_ids(db, vec![meme_id.to_owned()])
            .await?
            .is_empty()
    {
        return Ok(Vec::new());
    }
    Ok(works)
}

pub(crate) async fn indexable_paths(db: &Db) -> Result<Vec<String>, sqlx::Error> {
    let links: Vec<(String, String)> = db
        .with_identity(
            &DbIdentity::anon(),
            IdentityOptions::default(),
            move |conn| {
                Box::pin(async move {
                    sqlx::query_as(
                        "select w.slug, m.id::text from public.kmdb_works w
                     join public.meme_works mw on mw.work_id = w.kmdb_id
                     join public.memes m on m.id = mw.meme_id
                     where m.short_id <> all($1)",
                    )
                    .bind(canonical_aliases())
                    .fetch_all(conn)
                    .await
                })
            },
        )
        .await?;
    let video_ids = explore_previews::public_live_video_ids(
        db,
        links.iter().map(|(_, id)| id.clone()).collect(),
    )
    .await?;
    let mut counts = BTreeMap::<_, usize>::new();
    for (slug, id) in links {
        if video_ids.contains(&id) {
            *counts.entry(slug).or_default() += 1;
        }
    }
    Ok(counts
        .into_iter()
        .filter(|(_, count)| *count >= MIN_INDEXABLE_MEMES)
        .map(|(slug, _)| work_path(&slug))
        .collect())
}

async fn load_hub(db: &Db, slug: String) -> Result<Option<(Work, Vec<LinkedMeme>)>, sqlx::Error> {
    let sql = format!(
        "select {WORK_COLUMNS}, m.id::text as meme_id, m.short_id as meme_short_id, m.slug as meme_slug,
                m.title as meme_title, m.summary as meme_summary
            from public.kmdb_works w
            join public.meme_works mw on mw.work_id = w.kmdb_id
            join public.memes m on m.id = mw.meme_id
            where w.slug = $1 and m.short_id <> all($2)
            order by m.published_at desc, m.id desc"
    );
    let (work, mut memes) = db
        .with_identity(
            &DbIdentity::anon(),
            IdentityOptions::default(),
            move |conn| {
                Box::pin(async move {
                    let rows = sqlx::query(AssertSqlSafe(sql.as_str()))
                        .bind(slug)
                        .bind(canonical_aliases())
                        .fetch_all(conn)
                        .await?;
                    let work = rows.first().map(Work::from_row).transpose()?;
                    let memes = rows
                        .iter()
                        .map(|row| {
                            Ok(LinkedMeme {
                                id: row.try_get("meme_id")?,
                                short_id: row.try_get("meme_short_id")?,
                                slug: row.try_get("meme_slug")?,
                                title: row.try_get("meme_title")?,
                                summary: row.try_get("meme_summary")?,
                            })
                        })
                        .collect::<Result<Vec<_>, sqlx::Error>>()?;
                    Ok::<_, sqlx::Error>((work, memes))
                })
            },
        )
        .await?;
    let Some(work) = work else { return Ok(None) };
    let video_ids = explore_previews::public_live_video_ids(
        db,
        memes.iter().map(|meme| meme.id.clone()).collect(),
    )
    .await?;
    memes.retain(|meme| video_ids.contains(&meme.id));
    Ok((!memes.is_empty()).then_some((work, memes)))
}

pub async fn page(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let site = &state.pages.site;
    let target = path_and_query(&request);
    match load_hub(&state.db, slug).await {
        Ok(Some((work, memes))) => html_response(StatusCode::OK, hub(site, target, &work, &memes)),
        Ok(None) => {
            not_found::response_titled(site, target, "이 작품은 아직 없어요", NOINDEX_FOLLOW)
        }
        Err(error) => {
            tracing::warn!(%error, "work page read failed");
            error::response(site, target)
        }
    }
}

fn hub(site: &Site, target: &str, work: &Work, memes: &[LinkedMeme]) -> Markup {
    let indexable = memes.len() >= MIN_INDEXABLE_MEMES;
    let path = work_path(&work.slug);
    let head = Head {
        title: format!("{}에서 나온 밈 · 작품 정보", work.title),
        description: Some(format!(
            "영화 {}의 작품 정보와 이 영화에서 나온 밈 {}개를 확인해 보세요.",
            work.title,
            memes.len()
        )),
        canonical: Some(path.clone()),
        robots: (!indexable).then_some(NOINDEX_FOLLOW),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-3xl space-y-8 px-4 pb-14 pt-8 [word-break:keep-all]" data-ads=[site.ads_client().filter(|_| indexable)] {
            @if indexable {
                (json_ld::movie(site, &path, work))
            }
            header class="space-y-3 rounded-2xl border border-border bg-surface p-4 sm:p-6" {
                h1 class="page-title" { (work.title) }
                @for title in work.original_title.iter().chain(&work.english_title) {
                    p class="text-base text-muted" { (title) }
                }
                (facts(work, 5, true))
                div class="flex flex-wrap items-center gap-x-3 gap-y-2" {
                    @if work.source_url != work.kmdb_url {
                        (kit::chip_link(Icon::Link, &work.kmdb_url, "KMDb 작품 정보"))
                    }
                    (attribution(work))
                    span class="text-sm text-muted" { (work.source_license) }
                }
            }
            section aria-labelledby="work-memes" class="space-y-3" {
                h2 id="work-memes" class="text-xl font-bold" { (kit::lead(Icon::List, "이 작품에서 나온 밈")) }
                ul class="space-y-2" {
                    @for meme in memes {
                        li {
                            a href=(meme_path(&meme.short_id, &meme.slug)) class="block rounded-xl border border-border bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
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

    fn work() -> Work {
        Work {
            slug: "test-film".to_owned(),
            title: "테스트 </script> 작품".to_owned(),
            original_title: None,
            english_title: Some("Test Film".to_owned()),
            production_year: 2001,
            directors: vec!["감독 이름".to_owned()],
            principal_cast: ["A", "B", "C", "D"].map(str::to_owned).to_vec(),
            production_companies: vec!["제작사 이름".to_owned()],
            kmdb_url: "https://www.kmdb.or.kr/db/kor/detail/movie/K/00001".to_owned(),
            source_url: "https://www.data.go.kr/data/15109019/fileData.do".to_owned(),
            source_label: "한국영상자료원 KMDb(공공데이터포털)".to_owned(),
            source_license: "이용허락범위 제한 없음".to_owned(),
        }
    }

    #[test]
    fn origin_block_renders_only_with_facts_and_explicit_production_year() {
        assert!(origin_block(&[]).into_string().is_empty());
        let rendered = origin_block(&[work()]).into_string();
        assert!(rendered.contains("이 밈이 나온 작품"));
        assert!(rendered.contains("제작연도"));
        assert!(rendered.contains("2001년"));
        assert!(rendered.contains("A · B · C"));
        assert!(!rendered.contains("C · D"));
        assert!(rendered.contains(r#"href="/works/test-film""#));
        assert!(rendered.contains("출처: 한국영상자료원 KMDb(공공데이터포털)"));
        assert!(rendered.contains("테스트 &lt;/script&gt; 작품"));
    }

    #[test]
    fn movie_json_ld_uses_only_sourced_facts() {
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
        let rendered = json_ld::movie(&site, "/works/test-film", &work()).into_string();
        let (_, contents) = rendered.split_once('>').expect("script open");
        let data: serde_json::Value =
            serde_json::from_str(contents.strip_suffix("</script>").expect("script close"))
                .expect("valid movie JSON");
        assert_eq!(rendered.matches("</script>").count(), 1);
        assert_eq!(data["@type"], "Movie");
        assert_eq!(data["name"], work().title);
        assert_eq!(data["dateCreated"], "2001");
        assert_eq!(data["director"][0]["name"], "감독 이름");
        assert_eq!(data["actor"][3]["name"], "D");
        assert_eq!(data["productionCompany"][0]["name"], "제작사 이름");
        assert_eq!(data["sameAs"], work().kmdb_url);
        for absent in ["image", "aggregateRating", "trailer", "datePublished"] {
            assert!(data.get(absent).is_none());
        }
    }
}
