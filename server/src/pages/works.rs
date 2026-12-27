//! Editorial work facts and verified short-id associations shipped with the app.

mod readings;

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;

use super::ads::{self, Placement};
use super::directory::{self, Item};
use super::document::{self, Head, Site};
use super::kit::{self, Icon};
use super::{editor, error, html as html_response, json_ld, not_found, path_and_query};
use crate::AppState;
use crate::routes::public::labels::meme_path;

const MIN_HUB_MEMES: usize = 3;
/// The list of the public hubs.
pub const INDEX_PATH: &str = "/works";
const INDEX_TITLE: &str = "작품에서 나온 밈";
/// `WorkAfterList` shows only under a list this long (renewal plan, L4 table).
const MIN_AD_MEMES: usize = 6;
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
    pub intro_sources: Vec<FactsSource>,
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
    assert_eq!(catalog.version, 2, "supported works catalog version");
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
                && short_ids_of(&work.slug).count() >= MIN_HUB_MEMES
        })
        .map(|work| work.slug.as_str())
}

/// The short ids the file links to a work, public or not.
pub fn short_ids_of<'a>(slug: &'a str) -> impl Iterator<Item = &'static str> + 'a {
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
        section aria-labelledby="meme-origin-work" data-detail-order="work" class="space-y-3 rounded-2xl border border-border bg-surface p-4 [word-break:keep-all]" {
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

/// Whether a file candidate is a public hub: at least `MIN_HUB_MEMES` of its
/// memes pass the publication gate (`content_depth::is_publishable`, aliases
/// excluded). The route asks it of the directory and the sitemap of its own
/// read of the same gate, so both list the same hubs.
pub fn is_public_hub(slug: &str, is_public: impl Fn(&str) -> bool) -> bool {
    hub_slugs().any(|candidate| candidate == slug)
        && short_ids_of(slug).filter(|id| is_public(id)).count() >= MIN_HUB_MEMES
}

/// The work's memes in the public directory, in its order.
fn public_memes<'a>(catalog: &'a [Item], slug: &str) -> Vec<&'a Item> {
    catalog
        .iter()
        .filter(|item| {
            CATALOG
                .memes
                .get(&item.short_id)
                .is_some_and(|work| work == slug)
        })
        .collect()
}

/// Only an actual, currently visible comparison has an editorial update date.
pub fn comparison_date(catalog: &[Item], slug: &str) -> Option<&'static str> {
    readings::comparison(slug, &public_memes(catalog, slug)).map(|_| readings::UPDATED)
}

/// Whether the directory makes any work hub public.
pub fn any_public_hub(catalog: &[Item]) -> bool {
    let listed: HashSet<&str> = catalog.iter().map(|item| item.short_id.as_str()).collect();
    hub_slugs().any(|slug| is_public_hub(slug, |id| listed.contains(id)))
}

/// Whether a work hub is public, from the directory (cached). Reading it
/// also tells the frame (`Site::works_public`).
pub async fn has_public_hub(state: &AppState) -> bool {
    directory::load(&state.pages, &state.db)
        .await
        .is_some_and(|catalog| any_public_hub(&catalog))
}

/// The hubs the directory makes public, in file order, with how many of
/// their memes it lists. What `/works`, the frame and the sitemap link.
pub fn public_hubs(catalog: &[Item]) -> Vec<(&'static Work, usize)> {
    hub_slugs()
        .filter_map(|slug| {
            let count = public_memes(catalog, slug).len();
            is_public_hub(slug, |id| catalog.iter().any(|item| item.short_id == id))
                .then(|| (lookup(slug).expect("a hub slug names a work"), count))
        })
        .collect()
}

/// `GET /works`: the public work hubs. Without one there is no page.
pub async fn index(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let target = path_and_query(&request);
    let Some(catalog) = directory::load(&state.pages, &state.db).await else {
        return error::response(site, target);
    };
    let hubs = public_hubs(&catalog);
    if hubs.is_empty() {
        return not_found::response_titled(site, target, "작품 목록이 아직 없어요", NOINDEX_FOLLOW);
    }
    let head = Head {
        title: format!("{INDEX_TITLE} — 영화·드라마·예능 원본 장면"),
        description: Some(format!(
            "영화·드라마·예능 {}편에서 나온 밈을 작품별로 모았습니다. 온라인에 퍼진 대사나 장면의 작품 정보와 제작 출처를 살펴보고, 개별 해설에서 원본과 용례를 확인하세요.",
            hubs.len()
        )),
        canonical: Some(INDEX_PATH.to_owned()),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-3xl space-y-6 px-4 pb-14 pt-8 [word-break:keep-all]" {
            h1 class="page-title" { (kit::lead(Icon::Film, INDEX_TITLE)) }
            p class="page-lede" { "온라인에서 따로 퍼진 대사나 장면이 어느 작품에서 나왔는지 찾을 수 있는 목록입니다. 드라마는 방영 당시의 대사와 이후 퍼진 표현을, 예능은 코너 속 상황과 그 장면을 따온 용례를 구분해 볼 수 있습니다. 작품을 열면 방영 시기와 제작 정보를 먼저 확인하고, 같은 작품에서 나온 밈을 비교할 수 있습니다. 작품마다 제작 정보의 출처를 밝히고, 각 밈의 원본 장면과 용례는 개별 해설에 연결합니다." }
            ul class="grid gap-2 sm:grid-cols-2" {
                @for (work, count) in &hubs {
                    li {
                        @let members = public_memes(&catalog, &work.slug);
                        @let comparison = readings::comparison(&work.slug, &members);
                        a href=(format!("/works/{}", work.slug)) class="block h-full rounded-xl border border-border bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                            span class="block text-base font-bold" { (kit::lead(Icon::Film, &work.title)) }
                            span class="mt-1 block text-sm text-muted" {
                                (work.kind.label()) " · " (work.years) " · 밈 " (count) "개"
                            }
                            @if let Some(guide) = comparison {
                                span class="mt-3 block text-base font-semibold text-accent-text" { (guide.question()) " →" }
                            }
                        }
                    }
                }
            }
        }
    };
    html_response(StatusCode::OK, document::page(site, &head, target, main))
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

    let Some(catalog) = directory::load(&state.pages, &state.db).await else {
        return error::response(site, target);
    };
    let memes = public_memes(&catalog, &slug);
    if !is_public_hub(&slug, |id| memes.iter().any(|meme| meme.short_id == id)) {
        return missing();
    }
    html_response(StatusCode::OK, hub(site, target, work, &memes))
}

fn hub(site: &Site, target: &str, work: &Work, memes: &[&Item]) -> Markup {
    let path = format!("/works/{}", work.slug);
    let title = format!("{}에서 나온 밈", work.title);
    let heading = format!("이 작품의 밈 {}개", memes.len());
    let comparison = readings::comparison(&work.slug, memes);
    let revised = comparison.as_ref().map(|_| readings::UPDATED);
    let head = Head {
        title: format!("{title} — 명대사·장면 모음"),
        description: Some(comparison.as_ref().map_or_else(|| format!(
            "{}에서 나온 밈 {}개를 작품 정보와 함께 정리했습니다. 작품의 제작 정보와 그 근거를 확인하고, 각 밈 해설에서 원본 장면과 표현이 쓰이는 상황을 살펴보세요.",
            work.title,
            memes.len()
        ), |guide| guide.description().to_owned())),
        canonical: Some(path.clone()),
        article: true,
        ads: comparison.as_ref().map(|_| ads::Page::Work),
        ..Head::default()
    };
    let main = html! {
        main class="mx-auto max-w-3xl space-y-8 px-4 pb-14 pt-8 [word-break:keep-all]" {
            @if work.kind == WorkKind::Film {
                (json_ld::movie(site, &path, work))
            }
            (json_ld::article(site, &path, &title, None, revised))
            header class="space-y-3 rounded-2xl border border-border bg-surface p-4 sm:p-6" {
                h1 class="page-title" { (title) }
                @for title in work.original_title.iter().chain(&work.english_title) {
                    p class="text-base text-muted" { (title) }
                }
                (editor::byline(None, revised))
                (facts(work))
                (attribution(work))
                @if comparison.is_some() {
                    nav class="context-links" aria-label="작품 안에서 이동" {
                        a href="#work-question" { "세 장면 비교" }
                        a href="#work-intro" { "배경과 출처" }
                        a href="#work-memes" { (heading) }
                    }
                }
            }
            @if let Some(guide) = &comparison { (guide.render()) }
            section aria-labelledby="work-intro" class="space-y-2" {
                h2 id="work-intro" class="text-xl font-bold" { (kit::lead(Icon::BookOpen, "작품과 밈의 연결")) }
                p class="text-base leading-relaxed" { (work.intro) }
                ol aria-label="편집 소개 출처" class="list-decimal space-y-1 pl-5 text-sm text-muted" {
                    @for source in &work.intro_sources {
                        li {
                            a href=(source.url) class="inline-block py-2 underline underline-offset-4 hover:text-foreground" { (source.label) }
                        }
                    }
                }
            }
            section aria-labelledby="work-memes" class="space-y-3" {
                div class="archive-head" {
                    h2 id="work-memes" class="text-xl font-bold" { (kit::lead(Icon::Layers, &heading)) }
                    @if memes.len() > 1 { (kit::deck_button("ko")) }
                }
                ul class="grid gap-2 sm:grid-cols-2" {
                    @for meme in memes {
                        li {
                            a href=(meme_path(&meme.short_id, &meme.slug)) data-dictionary-entry class="block h-full rounded-xl border border-border bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent" {
                                span data-meme-card-title class="block text-base font-bold" { (kit::lead(Icon::Play, &meme.title)) }
                                @if !meme.summary.is_empty() && meme.summary != meme.title {
                                    span data-entry-summary class="mt-1 block text-base text-muted" { (meme.summary) }
                                }
                            }
                        }
                    }
                }
            }
            (ads::slot(site, Placement::WorkAfterList, comparison.is_some() && memes.len() >= MIN_AD_MEMES))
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
            if short_ids_of(&work.slug).count() >= MIN_HUB_MEMES {
                assert!(
                    (200..=400).contains(&work.intro.chars().count()),
                    "{}",
                    work.slug
                );
                assert!(!work.intro_sources.is_empty(), "{}", work.slug);
            }
            let mut labels = HashSet::new();
            for source in &work.intro_sources {
                assert_eq!(url::Url::parse(&source.url).unwrap().scheme(), "https");
                assert!(source.label.chars().count() >= 12 && labels.insert(&source.label));
            }
        }
        assert!(hub_slugs().count() >= 8);
        assert!(hub_slugs().any(|slug| slug == "friend-2001"));
        assert!(!hub_slugs().any(|slug| slug == "my-sassy-girl-2001"));
        assert!(work_for("no-match").is_none());
    }

    #[test]
    fn a_hub_needs_three_public_memes_of_a_candidate() {
        let friend: Vec<_> = short_ids_of("friend-2001").collect();
        assert!(friend.len() >= MIN_HUB_MEMES);
        let public = |count: usize| {
            let ids: HashSet<_> = friend.iter().take(count).copied().collect();
            move |id: &str| ids.contains(id)
        };
        assert!(is_public_hub("friend-2001", public(MIN_HUB_MEMES)));
        assert!(!is_public_hub("friend-2001", public(MIN_HUB_MEMES - 1)));
        // A work outside the file candidates never becomes a hub.
        let sassy: HashSet<_> = short_ids_of("my-sassy-girl-2001").collect();
        assert!(!is_public_hub("my-sassy-girl-2001", |id| sassy.contains(id)));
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

    fn site(ads: bool) -> Site {
        Site {
            url: "https://catchmeme.com".to_owned(),
            ga_id: None,
            adsense_client: ads.then(|| ads::CLIENT_ID.to_owned()),
            ads_loader: ads,
            ads_slots: ads,
            adsense_slot_inarticle: ads.then(|| "111".to_owned()),
            adsense_slot_display: ads.then(|| "222".to_owned()),
            css_href: String::new(),
            js_href: String::new(),
            page_js: Vec::new(),
            page_css: Vec::new(),
            works_public: Default::default(),
        }
    }

    #[test]
    fn the_hub_slot_needs_a_comparison_and_six_memes() {
        let work = lookup("gag-concert").unwrap();
        let mut items: Vec<Item> = (0..MIN_AD_MEMES)
            .map(|n| Item {
                id: format!("id-{n}"),
                short_id: format!("short{n:03}"),
                slug: format!("meme-{n}"),
                title: format!("밈 {n}"),
                summary: String::new(),
                category: "phrase".to_owned(),
                origin_year: None,
                red: false,
                essay: None,
                recorded: None,
            })
            .collect();
        let site = site(true);
        let unreviewed: Vec<&Item> = items.iter().collect();
        let no_comparison = hub(&site, "/works/gag-concert", work, &unreviewed).into_string();
        assert!(!no_comparison.contains("work-after-list") && !no_comparison.contains("data-ads="));
        for (item, (id, title)) in items.iter_mut().zip([
            ("3z347zyd", "소는 누가 키울 거야"),
            ("ymaywg3g", "생활의 발견 '여기서 이러시면 안됩니다'"),
            ("3pedrmwc", "개그콘서트 달인"),
        ]) {
            item.short_id = id.to_owned();
            item.title = title.to_owned();
        }
        let memes: Vec<&Item> = items.iter().collect();
        let page =
            |count: usize| hub(&site, "/works/gag-concert", work, &memes[..count]).into_string();
        assert!(page(MIN_AD_MEMES).contains(r#"data-ad-placement="work-after-list""#));
        assert!(!page(MIN_AD_MEMES - 1).contains("work-after-list"));
        assert!(page(MIN_HUB_MEMES).contains(r#"data-ads="ca-pub-"#));
    }

    #[test]
    fn movie_json_ld_only_exposes_facts() {
        let site = site(false);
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
