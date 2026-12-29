//! Editorial hubs for phrases, challenges, songs and scenes. Keep the
//! annotated introduction and every real link in the initial document.
//! A single ledger pass selects optional stills for the gallery and timeline.

use std::sync::{Arc, LazyLock};

use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;

use super::document::{self, Head, ShareImage, Site};
use super::kit::{self, Icon};
use super::meme_card::{self, CardMeme};
use super::{html_cached, json_ld};
use crate::AppState;
use crate::db::Db;
use crate::routes::public::{csp_report, explore_previews, meme_delivery};

/// One source of an introduction, cited as `[n]` in its order.
#[derive(Deserialize)]
pub struct Source {
    pub label: String,
    pub url: String,
}

#[derive(Deserialize)]
pub struct Hub {
    pub slug: String,
    pub path: String,
    pub title: String,
    pub description: String,
    icon: String,
    pub intro: String,
    pub sources: Vec<Source>,
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct Catalog {
    hubs: Vec<Hub>,
}

static HUBS: LazyLock<Vec<Hub>> = LazyLock::new(|| {
    serde_json::from_str::<Catalog>(include_str!("../../i18n/collections.json"))
        .expect("i18n/collections.json parses")
        .hubs
});

pub fn all() -> &'static [Hub] {
    &HUBS
}

pub fn find(slug: &str) -> Option<&'static Hub> {
    HUBS.iter().find(|hub| hub.slug == slug)
}

/// The decades of a list, newest first: key (the anchor), label, years.
pub const DECADES: [(&str, &str, i32, i32); 4] = [
    ("y2020s", "2020년대", 2020, 2029),
    ("y2010s", "2010년대", 2010, 2019),
    ("y2000s", "2000년대", 2000, 2009),
    ("y1990s", "1990년대까지", i32::MIN, 1999),
];
/// Keep the editorial index bounded. The player is shared and created only on request.
const LIMIT: usize = 400;
/// The rows read to find them.
const SCAN: usize = 5000;
/// Revalidate the document before reusing a previous release’s asset URLs.
const CACHE: &str = "public, max-age=0, must-revalidate, s-maxage=300";

impl Hub {
    pub(crate) fn icon(&self) -> Icon {
        match self.icon.as_str() {
            "activity" => Icon::Activity,
            "play" => Icon::Play,
            "film" => Icon::Film,
            _ => Icon::Quote,
        }
    }
}

/// Text with `[n]` citations as links to the `n`th source of `prefix`.
pub fn prose(text: &str, prefix: &str) -> Markup {
    let mut parts: Vec<(&str, Option<&str>)> = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']').map(|close| open + close) else {
            break;
        };
        let number = &rest[open + 1..close];
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            parts.push((&rest[..=open], None));
            rest = &rest[open + 1..];
            continue;
        }
        parts.push((&rest[..open], Some(number)));
        rest = &rest[close + 1..];
    }
    parts.push((rest, None));
    html! {
        @for (text, number) in parts {
            (text)
            @if let Some(number) = number {
                a href=(format!("#{prefix}-source-{number}")) class="align-super text-xs font-semibold text-accent-text" aria-label=(format!("출처 {number}")) { "[" (number) "]" }
            }
        }
    }
}

/// The numbered sources of an introduction.
pub fn sources(sources: &[Source], prefix: &str) -> Markup {
    html! {
        ol class="flex flex-col gap-1.5 text-sm text-muted" {
            @for (index, source) in sources.iter().enumerate() {
                li id=(format!("{prefix}-source-{}", index + 1)) class="flex gap-2" {
                    span class="tabular-nums" { "[" (index + 1) "]" }
                    a href=(source.url) rel="noopener" class="break-words text-accent-text underline underline-offset-2" { (source.label) " ↗" }
                }
            }
        }
    }
}

/// How much of a summary a line shows: one line on a phone.
const SUMMARY_CHARS: usize = 60;
/// The memes a decade shows before the rest fold under "N개 더 보기".
const SHOWN: usize = 12;

/// `text` up to `SUMMARY_CHARS`; a longer one is cut at its last word break
/// (or at the limit, when it has none) and marked with "…".
fn clip(text: &str) -> String {
    let Some((end, _)) = text.char_indices().nth(SUMMARY_CHARS) else {
        return text.to_owned();
    };
    let head = &text[..end];
    let cut = if text[end..].starts_with(char::is_whitespace) {
        head
    } else {
        head.rfind(char::is_whitespace)
            .filter(|&space| space > 0)
            .map_or(head, |space| &head[..space])
    };
    format!("{}…", cut.trim_end())
}

/// Reduce a cached list to one verified, permitted YouTube scene per meme.
/// A missing or slow ledger still permits ordinary links to all the articles.
pub(super) async fn select_scenes(db: &Db, cards: &mut [CardMeme]) {
    if cards.is_empty() {
        return;
    }
    let ids = cards.iter().map(|item| item.id.clone()).collect();
    let lookup = explore_previews::gallery_sources(db, ids);
    let sources = match tokio::time::timeout(std::time::Duration::from_millis(900), lookup).await {
        Ok(Ok(sources)) => sources,
        _ => {
            tracing::warn!("gallery ledger unavailable; retaining article links");
            for card in cards {
                card.contents.clear();
            }
            return;
        }
    };
    let now = csp_report::now_ms();
    for card in cards {
        let reviewed = sources.get(&card.id).map_or(&[][..], Vec::as_slice);
        let best = card
            .contents
            .iter()
            .filter(|content| {
                super::content_depth::verified_youtube_id(
                    content.moderation_status.as_deref(),
                    content.availability.as_deref(),
                    content.kind.as_deref(),
                    content.platform.as_deref(),
                    content.content_id.as_deref(),
                    content.url.as_deref(),
                )
                .is_some()
                    && meme_delivery::gallery_video(content, reviewed, now)
            })
            .min_by_key(|content| (content.is_representative != Some(true), &content.content_id))
            .cloned();
        card.contents = best.into_iter().collect();
    }
}

/// The link and the play control are siblings. The image belongs to the
/// article link, so a blocked player or a script failure never blocks reading.
/// `show_year` is false under a heading that already names the year.
pub fn line(meme: &CardMeme, show_year: bool) -> Markup {
    let summary = clip(&meme.summary);
    let video = meme.contents.first().and_then(|c| c.content_id.as_deref());
    html! {
        li {
            a href=(meme.path()) data-dictionary-entry {
                @if let Some(id) = video {
                    span class="gallery-still" {
                        img src=(format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"))
                            width="480" height="360" alt="" aria-hidden="true" data-meme-card-art="video"
                            decoding="async" loading="lazy" referrerpolicy="no-referrer";
                    }
                }
                span class="gallery-meta" {
                    @if let Some(year) = meme.definite_year && show_year { time { (year) } }
                    @if let Some(level) = meme.safety_level {
                        span data-entry-signal class=(level.tone()) { (level.label()) }
                    }
                }
                b { (meme.title) }
                @if !summary.is_empty() { span data-entry-summary { (summary) } }
            }
            @if let Some(id) = video {
                button type="button" data-scene=(id) aria-haspopup="dialog" aria-label=(format!("{} 영상 보기", meme.title)) hidden {}
            }
        }
    }
}

pub(super) fn controls() -> Markup {
    html! {
        button class="gallery-mode" type="button" data-gallery-mode aria-pressed="false" hidden {
            (kit::icon(Icon::List, "size-4")) span { "간단히 보기" }
        }
    }
}

pub(super) fn player() -> Markup {
    html! {
        dialog class="gallery-dialog" aria-labelledby="scene-title" data-scene-dialog {
            div class="gallery-bar" {
                h2 id="scene-title" {}
                button type="button" data-scene-close aria-label="영상 닫기" autofocus { "×" }
            }
            div class="gallery-player" data-scene-player {}
            p data-scene-summary {}
            div class="gallery-actions" {
                a data-scene-original target="_blank" rel="noopener noreferrer" { "YouTube에서 보기 ↗" }
                a data-scene-article { "밈 해설 보기" (kit::icon(Icon::ChevronRight, "size-4")) }
            }
        }
    }
}

/// A decade's memes: its anchor key, label and memes.
type Group<'a> = (&'static str, &'static str, Vec<&'a CardMeme>);

/// `memes` by the decades of `DECADES` (newest first), each in the order
/// given, with the memes of no known year last.
fn by_decade(memes: &[CardMeme]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group<'_>> = DECADES
        .iter()
        .map(|(key, label, from, to)| {
            let memes = memes
                .iter()
                .filter(|meme| {
                    meme.origin_year
                        .is_some_and(|year| (*from..=*to).contains(&year))
                })
                .collect();
            (*key, *label, memes)
        })
        .collect();
    groups.push((
        "y-unknown",
        "연도 미상",
        memes
            .iter()
            .filter(|meme| meme.origin_year.is_none())
            .collect(),
    ));
    groups.retain(|(_, _, memes)| !memes.is_empty());
    groups
}

/// The public memes of the hub's categories, newest origin first.
async fn read(db: &Db, hub: &'static Hub) -> Result<Arc<Vec<CardMeme>>, sqlx::Error> {
    let mut cards = meme_card::indexable(
        db,
        "m.moderation_status = 'approved' and m.category::text = any(string_to_array($1, ','))",
        "m.origin_year desc nulls last, m.trend_score desc nulls last, m.id desc",
        SCAN,
        LIMIT,
        vec![hub.categories.join(",")],
    )
    .await?;
    select_scenes(db, &mut cards).await;
    // Lead each era with playable scenes while retaining every article.
    cards.sort_by_key(|meme| meme.contents.is_empty());
    Ok(Arc::new(cards))
}

fn breadcrumb(hub: &Hub) -> Markup {
    html! {
        nav aria-label="브레드크럼" class="text-sm text-muted" {
            ol class="flex flex-wrap items-center gap-1" {
                li { a class="hover:text-foreground" href="/ko" { "홈" } }
                li aria-hidden="true" { "›" }
                li { a class="hover:text-foreground" href="/collections" { "분류" } }
                li aria-hidden="true" { "›" }
                li { span aria-current="page" { (hub.title) } }
            }
        }
    }
}

/// The way to the other hubs, the timeline and, when one is public, the
/// work hubs.
fn others(hub: &Hub, works: bool) -> Markup {
    html! {
        div class="flex flex-wrap gap-2" {
            @for other in all().iter().filter(|other| other.slug != hub.slug) {
                (kit::chip_link(other.icon(), &other.path, &other.title))
            }
            (kit::chip_link(Icon::History, "/timeline", "연도별"))
            @if works {
                (kit::chip_link(Icon::Film, super::works::INDEX_PATH, "작품별"))
            }
        }
    }
}

fn body(hub: &Hub, memes: &[CardMeme], works: bool) -> Markup {
    let groups = by_decade(memes);
    let prefix = format!("hub-{}", hub.slug);
    html! {
        (breadcrumb(hub))
        div class="gallery-heading" {
            h1 class="page-title" { (hub.title) }
            span class="gallery-count" { (memes.len()) "개" }
            @if !groups.is_empty() { (controls()) }
        }
        div class="gallery-intro" {
            details {
                summary { (hub.title) "의 유래" }
                p { (prose(&hub.intro, &prefix)) }
            }
        }
        @if groups.len() > 1 {
            nav aria-label="연대 바로가기" class="gallery-eras" {
                @for (key, label, _) in &groups {
                    a href=(format!("#{key}")) { (label) }
                }
            }
        }
        @if groups.is_empty() {
            a href="/explore" class="gallery-return" { "다른 밈 둘러보기" }
        }
        @for (key, label, memes) in &groups {
            section aria-labelledby=(format!("{key}-title")) id=(key) class="gallery-section" {
                div class="archive-head" {
                    h2 id=(format!("{key}-title")) class="flex items-baseline gap-2 text-xl font-bold" {
                        (kit::lead(Icon::Calendar, label))
                        span class="text-sm font-medium tabular-nums text-muted" { (memes.len()) "개" }
                    }
                    @if memes.len() > 1 { (kit::deck_button("ko")) }
                }
                ul class="gallery-grid" {
                    @for meme in memes.iter().take(SHOWN) { (line(meme, true)) }
                }
                @if memes.len() > SHOWN {
                    details class="gallery-more" {
                        summary { (kit::icon(Icon::ChevronRight, "size-4")) (memes.len() - SHOWN) "개 더 보기" }
                        ul class="gallery-grid" {
                            @for meme in memes.iter().skip(SHOWN) { (line(meme, true)) }
                        }
                    }
                }
            }
        }
        (player())
        section aria-labelledby=(format!("{prefix}-sources")) class="mt-12 border-t border-border pt-6" {
            h2 id=(format!("{prefix}-sources")) class="text-lg font-bold" { (kit::lead(Icon::Link, "출처")) }
            div class="mt-3" { (sources(&hub.sources, &prefix)) }
        }
        section aria-labelledby="hub-others" class="mt-10" {
            h2 id="hub-others" class="text-lg font-bold" { (kit::lead(Icon::Compass, "다른 분류")) }
            div class="mt-3" { (others(hub, works)) }
        }
    }
}

/// The hub's page; `target` is the request's path and query.
pub async fn page(state: &AppState, hub: &'static Hub, target: &str) -> Response {
    let site = &state.pages.site;
    let (loaded, works) = tokio::join!(
        state
            .pages
            .collections
            .get_or_load(hub.slug.as_str(), || read(&state.db, hub)),
        super::works::has_public_hub(state)
    );
    let memes = match loaded {
        Ok(memes) => memes,
        Err(error) => {
            tracing::warn!(%error, hub = hub.slug, "hub read failed");
            return super::error::response(site, target);
        }
    };
    let head = Head {
        title: format!("{} 밈 모음 — 뜻과 원본 장면", hub.title),
        description: Some(hub.description.clone()),
        script: Some("gallery"),
        stylesheet: Some("gallery"),
        canonical: Some(hub.path.clone()),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    let main = html! {
        main data-gallery class="gallery-page mx-auto max-w-site px-4 pb-16" {
            (schema(site, hub, &memes))
            (body(hub, &memes, works))
        }
    };
    html_cached(
        StatusCode::OK,
        CACHE,
        document::page(site, &head, target, main),
    )
}

/// The page's JSON-LD: a glossary for the phrases, a list for the others.
fn schema(site: &Site, hub: &Hub, memes: &[CardMeme]) -> Markup {
    const ITEMS: usize = 20;
    if hub.slug == "phrase" {
        let terms: Vec<(String, String, String)> = memes
            .iter()
            .take(ITEMS * 3)
            .map(|meme| (meme.title.clone(), meme.summary.clone(), meme.path()))
            .collect();
        return json_ld::slang_term_set(site, &terms);
    }
    let items: Vec<(String, String)> = memes
        .iter()
        .take(ITEMS)
        .map(|meme| (meme.title.clone(), meme.path()))
        .collect();
    json_ld::collection_page(
        site,
        &hub.title,
        Some(&hub.description),
        &hub.path,
        memes.len(),
        0,
        &items,
    )
}

/// Characters of an introduction as read, without its `[n]` citations.
pub fn prose_chars(text: &str) -> usize {
    let mut count = 0;
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        count += rest[..open].chars().count();
        match rest[open..].find(']') {
            Some(close)
                if rest[open + 1..open + close]
                    .bytes()
                    .all(|b| b.is_ascii_digit()) =>
            {
                rest = &rest[open + close + 1..];
            }
            _ => {
                count += 1;
                rest = &rest[open + 1..];
            }
        }
    }
    count + rest.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meme(year: Option<i32>) -> CardMeme {
        CardMeme {
            id: format!("{year:?}"),
            category: "phrase".to_owned(),
            short_id: "aaaa0001".to_owned(),
            slug: "slug".to_owned(),
            title: "밈".to_owned(),
            summary: "한 줄 뜻".to_owned(),
            safety_level: None,
            origin_year: year,
            definite_year: year,
            trend_score: None,
            contents: Vec::new(),
        }
    }

    #[test]
    fn every_hub_has_an_editorial_introduction_with_its_sources() {
        assert_eq!(
            all()
                .iter()
                .map(|hub| hub.path.as_str())
                .collect::<Vec<_>>(),
            [
                "/slang",
                "/collections/challenge",
                "/collections/song",
                "/collections/image"
            ]
        );
        for hub in all() {
            let chars = prose_chars(&hub.intro);
            assert!(
                (400..=600).contains(&chars),
                "{} intro is {chars}",
                hub.slug
            );
            for number in 1..=hub.sources.len() {
                assert!(
                    hub.intro.contains(&format!("[{number}]")),
                    "{} cites [{number}]",
                    hub.slug
                );
            }
            assert!(!hub.intro.contains(&format!("[{}]", hub.sources.len() + 1)));
            assert!(
                hub.sources
                    .iter()
                    .all(|source| source.url.starts_with("https://"))
            );
        }
    }

    #[test]
    fn citations_link_to_their_sources() {
        let html = prose("가[1] 나[x] 다[2]", "hub-a").into_string();
        assert!(html.contains(r##"href="#hub-a-source-1""##));
        assert!(html.contains(r##"href="#hub-a-source-2""##));
        assert!(html.contains("나[x] 다"));
        assert_eq!(prose_chars("가[1] 나[x] 다[2]"), 8);
    }

    #[test]
    fn memes_are_grouped_by_decade_newest_first() {
        let memes = [
            meme(Some(1995)),
            meme(Some(2021)),
            meme(None),
            meme(Some(1987)),
            meme(Some(2012)),
        ];
        let groups: Vec<(&str, usize)> = by_decade(&memes)
            .iter()
            .map(|(key, _, memes)| (*key, memes.len()))
            .collect();
        assert_eq!(
            groups,
            [
                ("y2020s", 1),
                ("y2010s", 1),
                ("y1990s", 2),
                ("y-unknown", 1)
            ]
        );
    }

    #[test]
    fn an_entry_without_a_reviewed_video_keeps_its_link_without_a_fake_preview() {
        let hub = find("song").unwrap();
        let html = body(hub, &[meme(Some(2020))], false).into_string();
        assert!(!html.contains("<img"));
        assert!(!html.contains("meme-card-art"));
        assert!(html.contains("data-dictionary-entry"));
        assert!(!html.contains("data-scene="));
        for empty in ["아직", "준비 중", "곧 열려요"] {
            assert!(!html.contains(empty), "{empty}");
        }
        assert!(html.contains(r#"id="y2020s""#));
    }

    #[test]
    fn a_reviewed_scene_has_a_real_link_and_lazy_still_but_no_embedded_player() {
        let mut entry = meme(Some(2021));
        entry.contents.push(meme_card::CardContent {
            content_id: Some("hubTest0001".into()),
            ..Default::default()
        });
        let html = body(find("song").unwrap(), &[entry], false).into_string();
        assert!(html.contains("https://i.ytimg.com/vi/hubTest0001/hqdefault.jpg"));
        assert!(html.contains(r#"loading="lazy""#));
        assert!(html.contains(r#"data-scene="hubTest0001""#));
        assert!(html.contains("data-dictionary-entry"));
        assert!(!html.contains("<iframe"));
        assert!(html.contains("hub-song-source-1"));
    }

    #[test]
    fn a_full_hub_stays_light() {
        let hub = find("phrase").unwrap();
        let mut memes: Vec<CardMeme> = (0..LIMIT)
            .map(|n| meme(Some(1990 + (n % 37) as i32)))
            .collect();
        for meme in &mut memes {
            meme.title = "열 글자 정도 되는 밈 이름".to_owned();
            meme.summary = "가".repeat(120);
            meme.safety_level = Some(crate::pages::labels::SafetyLevel::Yellow);
        }
        let html = body(hub, &memes, false).into_string();
        assert!(html.len() < 280 * 1024, "{} bytes", html.len());
    }

    #[test]
    fn a_long_summary_is_cut_at_a_word_and_marked() {
        let short = "가".repeat(SUMMARY_CHARS);
        assert_eq!(clip(&short), short);
        let long = format!("{}가나다라마바사", "가나다 ".repeat(14));
        assert_eq!(clip(&long), format!("{}가나다…", "가나다 ".repeat(13)));
        let unbroken = "가".repeat(SUMMARY_CHARS + 5);
        assert_eq!(clip(&unbroken), format!("{short}…"));
    }

    #[test]
    fn a_long_decade_folds_its_rest_but_keeps_every_link() {
        let memes: Vec<CardMeme> = (0..SHOWN + 3)
            .map(|n| CardMeme {
                short_id: format!("aaaa{n:04}"),
                ..meme(Some(2021))
            })
            .collect();
        let html = body(find("phrase").unwrap(), &memes, false).into_string();
        assert!(html.contains("3개 더 보기"));
        assert_eq!(html.matches("data-dictionary-entry").count(), SHOWN + 3);
        assert!(!html.contains("gallery-note"));
    }
}
