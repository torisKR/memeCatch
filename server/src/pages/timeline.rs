//! `GET /timeline` (02-plan §6.5): the Korean meme timeline as a decade
//! hub. Each decade has an editorial introduction with its sources
//! (`i18n/timeline.json`), then every year's public memes, the most read
//! first. The same reviewed scenes and lazy player as the category hubs
//! accompany the server-rendered links. Decades are anchors
//! (`#y1990s` …), which the folded era lists redirect to.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;

use super::document::{self, Head, ShareImage};
use super::hubs::{self, Source};
use super::kit::{self, Icon};
use super::meme_card::{self, CardMeme};
use super::{html_cached, json_ld, path_and_query};
use crate::AppState;
use crate::db::Db;

const TITLE: &str = "한국 밈 연표 — 1990년대부터 지금까지";
const DESCRIPTION: &str = "PC통신과 텔레비전 유행어부터 커뮤니티 짤방, 메신저와 인터넷 방송, 숏폼 챌린지까지 — 연대별 소개와 출처, 해마다 공개한 밈을 한 줄씩 정리한 한국 밈 연표.";
/// The memes a year lists at most, the most read first.
const PER_YEAR: usize = 8;
/// The memes a decade lists at most without a checked year.
const UNCHECKED_PER_DECADE: usize = 24;
/// The rows read to fill the years.
const SCAN: usize = 5000;
const TAKE: usize = 2500;
/// The page's `Cache-Control`: an hour at the CDN.
const CACHE: &str = "public, max-age=0, must-revalidate, s-maxage=300";
// A catalog edit drops it at once (`pages::expire_catalog`).
pub const TIMELINE_TTL: Duration = Duration::from_secs(300);

#[derive(Deserialize)]
struct DecadeCopy {
    key: String,
    label: String,
    from: i32,
    to: i32,
    intro: String,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Copy {
    decades: Vec<DecadeCopy>,
}

static COPY: LazyLock<Copy> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../i18n/timeline.json")).expect("i18n/timeline.json")
});

/// Each checked year's memes, oldest year first, and the memes of each
/// decade (in `COPY` order) whose exact year is not checked.
#[derive(Default)]
pub struct Years {
    checked: Vec<(i32, Vec<CardMeme>)>,
    unchecked: Vec<Vec<CardMeme>>,
}

pub type Timeline = Arc<Years>;

async fn read(db: &Db) -> Result<Timeline, sqlx::Error> {
    let mut rows = meme_card::indexable(
        db,
        "m.moderation_status = 'approved' and m.origin_year is not null",
        "m.trend_score desc nulls last, m.id desc",
        SCAN,
        TAKE,
        Vec::new(),
    )
    .await?;
    hubs::select_scenes(db, &mut rows).await;
    Ok(Arc::new(by_year(rows)))
}

/// `memes` (most read first) by checked year, oldest year first, `PER_YEAR`
/// each, and up to `UNCHECKED_PER_DECADE` of the others by decade.
fn by_year(memes: Vec<CardMeme>) -> Years {
    let mut years: Vec<(i32, Vec<CardMeme>)> = Vec::new();
    let mut unchecked: Vec<Vec<CardMeme>> = COPY.decades.iter().map(|_| Vec::new()).collect();
    for meme in memes {
        let Some(year) = meme.definite_year else {
            let decade = COPY.decades.iter().position(|decade| {
                meme.origin_year
                    .is_some_and(|year| (decade.from..=decade.to).contains(&year))
            });
            if let Some(list) = decade.map(|index| &mut unchecked[index])
                && list.len() < UNCHECKED_PER_DECADE
            {
                list.push(meme);
            }
            continue;
        };
        match years.iter_mut().find(|(known, _)| *known == year) {
            Some((_, list)) if list.len() < PER_YEAR => list.push(meme),
            Some(_) => {}
            None => years.push((year, vec![meme])),
        }
    }
    years.sort_by_key(|(year, _)| *year);
    Years {
        checked: years,
        unchecked,
    }
}

fn decade(copy: &DecadeCopy, years: &[(i32, Vec<CardMeme>)], unchecked: &[CardMeme]) -> Markup {
    let years: Vec<&(i32, Vec<CardMeme>)> = years
        .iter()
        .filter(|(year, _)| (copy.from..=copy.to).contains(year))
        .collect();
    let prefix = format!("timeline-{}", copy.key);
    html! {
        section aria-labelledby=(format!("{}-title", copy.key)) id=(copy.key) class="mt-12 scroll-mt-24" {
            div class="archive-head" {
                h2 id=(format!("{}-title", copy.key)) class="text-2xl font-extrabold tracking-tight" { (kit::lead(Icon::History, &copy.label)) }
                @if years.iter().map(|(_, items)| items.len()).sum::<usize>() + unchecked.len() > 1 { (kit::deck_button("ko")) }
            }
            details class="gallery-history" {
                summary { (kit::lead(Icon::BookOpen, "이야기와 출처")) }
                p { (hubs::prose(&copy.intro, &prefix)) }
                div class="mt-3" { (hubs::sources(&copy.sources, &prefix)) }
            }
            @for (year, memes) in &years {
                div class="mt-6" {
                    h3 class="text-lg font-bold tabular-nums text-accent-text" { (year) "년" }
                    ul class="gallery-grid" {
                        @for meme in memes { (hubs::line(meme, false)) }
                    }
                }
            }
            @if !unchecked.is_empty() {
                details class="gallery-history mt-6" {
                    summary { (kit::lead(Icon::Calendar, "연도 미확인")) " " (unchecked.len()) "개" }
                    ul class="gallery-grid" {
                        @for meme in unchecked { (hubs::line(meme, false)) }
                    }
                }
            }
        }
    }
}

fn view(years: &Years) -> Markup {
    html! {
        nav aria-label="연대 바로가기" class="mt-6 flex flex-wrap gap-2" {
            @for copy in &COPY.decades {
                a href=(format!("#{}", copy.key)) class="inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-4 text-sm font-semibold hover:border-accent hover:text-accent-text" { (copy.label) }
            }
        }
        @for (index, copy) in COPY.decades.iter().enumerate() {
            (decade(copy, &years.checked, years.unchecked.get(index).map_or(&[], Vec::as_slice)))
        }
    }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let years = state
        .pages
        .timeline
        .get_or_load(|| read(&state.db))
        .await
        .inspect_err(|error| tracing::warn!(%error, "timeline failed"))
        .unwrap_or_default();
    let site = &state.pages.site;
    let head = Head {
        title: TITLE.to_owned(),
        script: Some("gallery"),
        stylesheet: Some("gallery"),
        description: Some(DESCRIPTION.to_owned()),
        canonical: Some("/timeline".to_owned()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let items: Vec<(String, String)> = COPY
        .decades
        .iter()
        .map(|copy| (copy.label.clone(), format!("/timeline#{}", copy.key)))
        .collect();
    let main = html! {
        main data-gallery class="gallery-page mx-auto max-w-site px-4 pb-16" {
            (json_ld::collection_page(site, "한국 밈 연표", Some(DESCRIPTION), "/timeline", items.len(), 0, &items))
            nav aria-label="브레드크럼" class="text-sm text-muted" {
                a class="hover:text-foreground" href="/ko" { "홈" }
                " " span aria-hidden="true" { "›" } " "
                a class="hover:text-foreground" href="/collections" { "분류" }
                " " span aria-hidden="true" { "›" } " 연표"
            }
            div class="gallery-heading" { h1 class="page-title" { "한국 밈 연표" } (hubs::controls()) }
            (view(&years))
            (hubs::player())
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head, path_and_query(&request), main),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meme(year: i32, title: &str) -> CardMeme {
        CardMeme {
            id: title.to_owned(),
            category: "phrase".to_owned(),
            short_id: "aaaa0001".to_owned(),
            slug: "slug".to_owned(),
            title: title.to_owned(),
            summary: "한 줄 뜻을 조금 길게 적은 요약 문장입니다".to_owned(),
            safety_level: Some(crate::pages::labels::SafetyLevel::Green),
            origin_year: Some(year),
            definite_year: Some(year),
            trend_score: None,
            contents: Vec::new(),
        }
    }

    #[test]
    fn every_decade_has_an_introduction_with_its_sources() {
        let keys: Vec<&str> = COPY.decades.iter().map(|d| d.key.as_str()).collect();
        assert_eq!(keys, ["y1990s", "y2000s", "y2010s", "y2020s"]);
        for decade in &COPY.decades {
            let chars = hubs::prose_chars(&decade.intro);
            assert!((300..=500).contains(&chars), "{} is {chars}", decade.key);
            for number in 1..=decade.sources.len() {
                assert!(
                    decade.intro.contains(&format!("[{number}]")),
                    "{} [{number}]",
                    decade.key
                );
            }
        }
    }

    #[test]
    fn years_keep_the_most_read_first_up_to_eight() {
        let memes: Vec<CardMeme> = (0..20)
            .map(|n| meme(if n % 2 == 0 { 2021 } else { 1999 }, &n.to_string()))
            .collect();
        let years = by_year(memes);
        assert_eq!(
            years.checked.iter().map(|(y, _)| *y).collect::<Vec<_>>(),
            [1999, 2021]
        );
        assert_eq!(years.checked[1].1.len(), PER_YEAR);
        assert_eq!(years.checked[1].1[0].title, "0");
    }

    #[test]
    fn a_guessed_year_is_listed_by_decade_and_never_printed() {
        let guessed = CardMeme {
            definite_year: None,
            ..meme(2013, "추정한 밈")
        };
        let html = view(&by_year(vec![guessed, meme(2015, "확인한 밈")])).into_string();
        assert!(html.contains("연도 미확인"));
        assert!(html.contains("추정한 밈") && html.contains("2015년"));
        assert!(!html.contains("2013"));
        // The year heading names the year once; its cards do not repeat it.
        assert!(!html.contains("<time>"));
    }

    #[test]
    fn a_full_timeline_stays_light() {
        // Every year from 1990 full: far more than the catalogue has.
        let memes: Vec<CardMeme> = (1990..2027)
            .flat_map(|year| (0..PER_YEAR).map(move |n| meme(year, &format!("밈 이름 {year}-{n}"))))
            .collect();
        let html = view(&by_year(memes)).into_string();
        assert!(html.len() < 300 * 1024, "{} bytes", html.len());
        for key in ["y1990s", "y2000s", "y2010s", "y2020s"] {
            assert!(html.contains(&format!(r#"id="{key}""#)));
        }
        assert!(!html.contains("<img"));
    }
}
