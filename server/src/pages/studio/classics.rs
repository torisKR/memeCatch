//! `GET /studio/classics`: 고전짤 만들기. A reader picks one of the paintings
//! of `classics.json` (works whose licence allows changes and commercial use,
//! each checked on its source page), types captions and a speech bubble, and
//! saves a PNG with the attribution printed under the painting.
//!
//! Indexed and linked only once `super::LISTED` is on (see there).
//!
//! The page is static: the manifest is compiled in. The drawing happens in
//! the browser (`ui/classics.js` with `ui/lib/meme-artifacts.ts`, the canvas
//! code of `/studio`), from the web-size copies in `public/images/classics`.
//! Nothing a reader makes is uploaded.

use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, PreEscaped, html};
use serde::Deserialize;

use super::super::document::{self, Head, ShareImage};
use super::super::documents::PRERENDERED_PAGE_CACHE;
use super::super::kit::{self, Icon};
use super::super::{html_cached, path_and_query};
use super::{BUTTON, FIELD, FOCUS, robots};
use crate::AppState;

const TITLE: &str = "고전짤 만들기";
const DESCRIPTION: &str = "이용 허락이 확인된 김홍도 풍속화 20점에 자막과 말풍선을 넣어 짤을 만들고, 출처가 자동으로 표기된 PNG로 저장하세요. 그림마다 무엇을 그렸는지 해설도 함께 읽을 수 있어요.";
pub const PATH: &str = "/studio/classics";
/// Licences that allow captions (changes) and an ad-supported site
/// (commercial use) on the condition of attribution, or with no condition.
pub const ALLOWED_LICENSES: [&str; 3] = ["CC BY 4.0", "공공누리 제0유형", "공공누리 제1유형"];
const IMAGE_DIR: &str = "/images/classics/";
const SECONDARY: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-xl border border-border bg-surface px-4 text-sm font-bold text-foreground transition-colors hover:border-accent hover:text-accent-text disabled:cursor-not-allowed disabled:opacity-45 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none";
/// Where the speech bubble's tail points: the painting's own suggestion, or
/// a corner (fractions of the painting).
const BUBBLE_PLACES: [(&str, &str); 5] = [
    ("suggested", "그림 속 인물(추천)"),
    ("0.2,0.25", "왼쪽 위"),
    ("0.8,0.25", "오른쪽 위"),
    ("0.2,0.7", "왼쪽 아래"),
    ("0.8,0.7", "오른쪽 아래"),
];

/// Line icons kit.rs does not have yet (lucide's, drawn as `kit::icon`
/// draws its own). kit.rs belongs to another lane during the renewal; move
/// these there when a second page needs them.
#[derive(Clone, Copy)]
enum Glyph {
    Download,
    ExternalLink,
    Image,
    Landmark,
    Palette,
    Share,
    Type,
}

impl Glyph {
    const fn paths(self) -> &'static str {
        match self {
            Self::Download => {
                r#"<path d="M12 15V3"></path><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><path d="m7 10 5 5 5-5"></path>"#
            }
            Self::ExternalLink => {
                r#"<path d="M15 3h6v6"></path><path d="M10 14 21 3"></path><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>"#
            }
            Self::Image => {
                r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"></rect><circle cx="9" cy="9" r="2"></circle><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"></path>"#
            }
            Self::Landmark => {
                r#"<path d="M10 18v-7"></path><path d="M11.12 2.198a2 2 0 0 1 1.76.006l7.866 3.847c.476.233.31.949-.22.949H3.474c-.53 0-.695-.716-.22-.949z"></path><path d="M14 18v-7"></path><path d="M18 18v-7"></path><path d="M3 22h18"></path><path d="M6 18v-7"></path>"#
            }
            Self::Palette => {
                r#"<path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z"></path><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"></circle><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"></circle><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"></circle><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"></circle>"#
            }
            Self::Share => {
                r#"<circle cx="18" cy="5" r="3"></circle><circle cx="6" cy="12" r="3"></circle><circle cx="18" cy="19" r="3"></circle><path d="m8.59 13.51 6.83 3.98"></path><path d="m15.41 6.51-6.82 3.98"></path>"#
            }
            Self::Type => {
                r#"<path d="M12 4v16"></path><path d="M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2"></path><path d="M9 20h6"></path>"#
            }
        }
    }
}

/// One glyph beside its label, hidden from assistive technology.
fn glyph(mark: Glyph, class: &str) -> Markup {
    html! {
        svg viewBox="0 0 24 24" class=(format!("shrink-0 {class}")) fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            (PreEscaped(mark.paths()))
        }
    }
}

/// `kit::lead` with a glyph of this page.
fn lead(mark: Glyph, label: &str) -> Markup {
    html! {
        span class="inline-flex items-center gap-2" { (glyph(mark, "size-[1.15em] text-accent-text")) (label) }
    }
}

/// `kit::fact` with a glyph of this page.
fn fact(mark: Glyph, name: &str, value: &str) -> Markup {
    html! {
        div class="inline-flex min-h-7 items-center gap-1.5 rounded-full bg-surface-2 px-2.5 py-1 text-[13px] font-semibold leading-none text-foreground" {
            dt class="sr-only" { (name) }
            (glyph(mark, "size-3.5 text-muted"))
            dd { (value) }
        }
    }
}

/// `kit::steps` with glyphs of this page.
fn steps(label: &str, items: &[(Glyph, &str)]) -> Markup {
    html! {
        ol aria-label=(label) class="flex items-start" {
            @for (index, (mark, text)) in items.iter().enumerate() {
                @if index > 0 {
                    li aria-hidden="true" class="mt-2.5 text-muted" { (kit::icon(Icon::ChevronRight, "size-4")) }
                }
                li class="flex min-w-0 flex-1 flex-col items-center gap-1.5 text-center" {
                    span class="grid size-9 place-items-center rounded-full bg-accent-soft text-accent-text" { (glyph(*mark, "size-[18px]")) }
                    span class="text-xs font-semibold leading-tight text-foreground [word-break:keep-all]" { (text) }
                }
            }
        }
    }
}

/// One painting of `classics.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub slug: String,
    pub title: String,
    pub source_title: String,
    pub artist: String,
    pub era: String,
    pub album: String,
    pub holder: String,
    pub license: String,
    pub license_url: String,
    pub rights: String,
    pub source: String,
    pub provider: String,
    pub source_url: String,
    pub uci: String,
    pub checked_at: String,
    pub image: String,
    pub thumb: String,
    pub width: u32,
    pub height: u32,
    pub alt: String,
    pub note: String,
    pub example_top: String,
    pub example_bottom: String,
    pub bubble: [f64; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    checked_at: String,
    works: Vec<Work>,
}

/// The works of `classics.json`, refused whole if any of them cannot be
/// published: an unknown licence, a missing attribution field, a source that
/// is not an https page, an image outside `public/images/classics`.
pub fn parse(json: &str) -> Result<Vec<Work>, String> {
    let manifest: Manifest = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if manifest.works.is_empty() {
        return Err("no works".to_owned());
    }
    let mut slugs = std::collections::HashSet::new();
    for work in &manifest.works {
        let fail = |why: &str| Err(format!("{}: {why}", work.slug));
        if !slugs.insert(work.slug.as_str()) {
            return fail("duplicate slug");
        }
        if !ALLOWED_LICENSES.contains(&work.license.as_str()) {
            return fail("licence not allowed");
        }
        let required = [
            &work.slug,
            &work.title,
            &work.source_title,
            &work.artist,
            &work.era,
            &work.holder,
            &work.source,
            &work.provider,
            &work.uci,
            &work.checked_at,
            &work.alt,
            &work.note,
        ];
        if required.iter().any(|value| value.trim().is_empty()) {
            return fail("missing attribution field");
        }
        if !work.source_url.starts_with("https://") || !work.license_url.starts_with("https://") {
            return fail("source and licence must be https pages");
        }
        for path in [&work.image, &work.thumb] {
            if !path.starts_with(IMAGE_DIR) || path.contains("..") {
                return fail("image outside /images/classics");
            }
        }
        if work.width == 0 || work.height == 0 {
            return fail("no image size");
        }
        if work.bubble.iter().any(|value| !(0.0..=1.0).contains(value)) {
            return fail("bubble outside the painting");
        }
        if work.checked_at != manifest.checked_at {
            return fail("checked on another day than the manifest");
        }
    }
    Ok(manifest.works)
}

/// The manifest compiled in; its tests keep it valid.
pub static WORKS: LazyLock<Vec<Work>> =
    LazyLock::new(|| parse(include_str!("classics.json")).expect("classics.json"));

/// The attribution printed under the painting on every PNG, as lines: who
/// made it, where it came from and its identifier, the licence and the
/// change (CC BY 4.0 §3(a)(1)).
pub fn credit(work: &Work) -> [String; 3] {
    [
        format!(
            "{} 〈{}〉 · {} · {} 소장",
            work.artist, work.title, work.era, work.holder
        ),
        format!("출처: {}({}) UCI {}", work.source, work.provider, work.uci),
        format!("{} · 원작에 자막을 더함 · catchmeme.com", work.license),
    ]
}

fn picker(works: &[Work]) -> Markup {
    html! {
        // `min-w-0`: a fieldset is as wide as its content by default, and the
        // strip of paintings would widen the page on a phone.
        fieldset class="min-w-0" {
            legend class="text-sm font-bold" { (lead(Glyph::Image, "그림 고르기")) }
            ul class="mt-3 -mx-4 flex snap-x gap-3 overflow-x-auto px-4 pb-2 sm:mx-0 sm:grid sm:grid-cols-5 sm:overflow-visible sm:px-0 lg:grid-cols-10" {
                @for (index, work) in works.iter().enumerate() {
                    li class="w-24 shrink-0 snap-start sm:w-auto" {
                        label class="group relative block cursor-pointer rounded-xl border-2 border-transparent p-1 transition-colors hover:border-border has-[:checked]:border-accent has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-accent motion-reduce:transition-none" {
                            input type="radio" name="work" value=(work.slug) checked[index == 0] class="sr-only"
                                data-image=(work.image) data-title=(work.title) data-bubble=(format!("{},{}", work.bubble[0], work.bubble[1]))
                                data-credit=(credit(work).join("\n")) data-top=(work.example_top) data-bottom=(work.example_bottom);
                            img src=(work.thumb) alt="" aria-hidden="true" width="360" height=(work.height * 360 / work.width) loading="lazy" decoding="async" class="aspect-[4/5] w-full rounded-lg bg-surface-2 object-cover";
                            span class="mt-1 block truncate text-center text-xs font-semibold text-muted group-has-[:checked]:text-foreground" { (work.title) }
                        }
                    }
                }
            }
        }
    }
}

fn field(name: &str, label: &str, placeholder: &str) -> Markup {
    html! {
        label class="block text-sm font-bold" {
            (label)
            input name=(name) maxlength="80" autocomplete="off" placeholder=(placeholder) class=(FIELD) value="";
        }
    }
}

fn maker(works: &[Work]) -> Markup {
    let first = &works[0];
    html! {
        section id="classics-maker" aria-labelledby="classics-maker-title" class="mt-8 scroll-mt-20 rounded-2xl border border-border bg-background p-4 sm:p-6" {
            h2 id="classics-maker-title" class="text-xl font-extrabold" { "그림 고르고 자막 넣기" }
            form data-classics-form class="mt-4" {
                (picker(works))
                div class="mt-6 grid gap-6 lg:grid-cols-[minmax(0,1fr)_360px] lg:items-start" {
                    figure class="min-w-0 rounded-2xl border border-border bg-surface-2 p-3" {
                        canvas role="img" aria-label=(format!("{} 미리보기", first.title)) data-classics-canvas class="mx-auto block max-h-[72vh] w-full cursor-crosshair object-contain" width=(first.width) height=(first.height) {}
                        figcaption class="mt-3 rounded-xl bg-surface px-3 py-2 text-xs leading-relaxed text-muted" {
                            span class="block font-bold text-foreground" { "PNG 아래에 자동으로 들어가는 출처 표기" }
                            span data-classics-credit class="block whitespace-pre-line" { (credit(first).join("\n")) }
                        }
                    }
                    div class="space-y-4" {
                        (field("top", "위 자막", "예: 마지막 남은 치킨 한 조각"))
                        (field("bottom", "아래 자막", "예: 형제의 난"))
                        (field("bubble", "말풍선", "예: 이건 내 거야"))
                        label class="block text-sm font-bold" {
                            "말풍선 위치"
                            select name="place" class=(FIELD) {
                                @for (value, label) in BUBBLE_PLACES {
                                    option value=(value) selected[value == "suggested"] { (label) }
                                }
                                option value="custom" hidden { "그림에서 누른 곳" }
                            }
                        }
                        p class="text-xs text-muted" { "미리보기 그림을 누르면 그 자리로 말풍선이 옮겨 가요." }
                        div class="flex flex-wrap gap-2" {
                            button type="button" data-classics-example class=(SECONDARY) { (glyph(Glyph::Type, "size-4")) "예시 자막 넣기" }
                            button type="button" data-classics-clear class=(SECONDARY) { (kit::icon(Icon::RotateCcw, "size-4")) "자막 지우기" }
                        }
                        div class="flex flex-wrap gap-2 border-t border-border pt-4" {
                            button type="button" disabled data-classics-save class=(format!("{BUTTON} gap-2")) { (glyph(Glyph::Download, "size-4")) "PNG 저장" }
                            button type="button" disabled data-classics-share class=(SECONDARY) { (glyph(Glyph::Share, "size-4")) "공유하기" }
                        }
                        p role="status" aria-live="polite" data-classics-status class="min-h-5 text-sm text-muted" {}
                    }
                }
            }
            noscript {
                p class="mt-4 rounded-xl bg-surface-2 px-3 py-2 text-sm text-muted" { "자막 넣기와 PNG 저장은 자바스크립트가 켜져 있어야 해요. 그림과 해설은 아래에서 볼 수 있어요." }
            }
        }
    }
}

fn work_article(work: &Work) -> Markup {
    let id = format!("classic-{}", work.slug);
    html! {
        li {
            article aria-labelledby=(id) class="grid h-full grid-cols-[88px_minmax(0,1fr)] gap-3 rounded-2xl border border-border bg-surface p-4 sm:grid-cols-[140px_minmax(0,1fr)] sm:gap-4" {
                img src=(work.thumb) alt=(work.alt) width="360" height=(work.height * 360 / work.width) loading="lazy" decoding="async" class="w-full rounded-xl bg-surface-2 object-cover";
                div class="min-w-0" {
                    h3 id=(id) class="text-lg font-extrabold" { (work.title) }
                    dl class="mt-2 flex flex-wrap gap-1.5" {
                        (fact(Glyph::Palette, "작가", &work.artist))
                        (kit::fact(Icon::Calendar, "시대", &work.era))
                        (fact(Glyph::Landmark, "소장", &work.holder))
                        (kit::fact(Icon::ShieldCheck, "이용 조건", &work.license))
                    }
                    p class="mt-3 text-base leading-relaxed sm:text-sm" { (work.note) }
                    p class="mt-2 text-sm text-muted" {
                        span class="font-bold text-foreground" { "자막 예시 " }
                        "“" (work.example_top) "” / “" (work.example_bottom) "”"
                    }
                    div class="mt-3 flex flex-wrap gap-2" {
                        a href=(format!("{PATH}?work={}#classics-maker", work.slug)) data-classics-pick=(work.slug) class=(format!("inline-flex min-h-11 items-center gap-2 rounded-full bg-accent-strong px-4 text-sm font-bold text-white transition-[filter] hover:brightness-110 {FOCUS}")) {
                            (glyph(Glyph::Type, "size-4"))
                            "이 그림으로 만들기"
                            span class="sr-only" { " — " (work.title) }
                        }
                        a href=(work.source_url) rel="noopener noreferrer" target="_blank" class=(format!("inline-flex min-h-11 items-center gap-2 rounded-full border border-border px-4 text-sm font-semibold text-muted transition-colors hover:border-accent hover:text-accent-text {FOCUS}")) {
                            (glyph(Glyph::ExternalLink, "size-4"))
                            "공유마당 원문"
                            span class="sr-only" { " — " (work.source_title) ", 새 창" }
                        }
                    }
                    p class="mt-2 text-xs text-muted" { "UCI " (work.uci) " · 이용 조건 확인 " (work.checked_at) }
                }
            }
        }
    }
}

fn gallery(works: &[Work]) -> Markup {
    html! {
        section aria-labelledby="classics-gallery-title" class="mt-12" {
            h2 id="classics-gallery-title" class="text-xl font-extrabold" { (kit::lead(Icon::BookOpen, "그림 20점 해설")) }
            p class="mt-2 max-w-3xl text-base leading-relaxed text-muted sm:text-sm" { "무엇을 그린 그림인지 알고 나면 자막이 더 잘 붙어요. 해설은 밈캐치가 그림을 보고 직접 썼고, 작품 정보는 공유마당 원문을 기준으로 적었어요." }
            ul class="mt-5 grid gap-4 lg:grid-cols-2" {
                @for work in works { (work_article(work)) }
            }
        }
    }
}

fn rights(works: &[Work]) -> Markup {
    let checked = works.first().map_or("", |work| work.checked_at.as_str());
    html! {
        section aria-labelledby="classics-rights-title" class="mt-12 max-w-3xl" {
            h2 id="classics-rights-title" class="text-xl font-extrabold" { (kit::lead(Icon::ShieldCheck, "이용 허락과 출처 표기")) }
            ul class="mt-4 space-y-3 text-base leading-relaxed sm:text-sm" {
                li { "20점 모두 공유마당(한국저작권위원회)이 " strong { "CC BY 4.0" } "으로 제공하는 저작권 보호기간 만료 저작물이에요. 출처를 밝히면 고치거나 광고가 있는 곳에서 써도 되는 조건이고, " (checked) "에 작품별 원문에서 다시 확인했어요." }
                li { "저장하는 PNG 아래에는 작가·작품명·소장처·출처(UCI)·라이선스와 ‘원작에 자막을 더함’이 자동으로 들어가요. 이 표기를 지우거나 가리고 다시 올리면 이용 조건을 어기게 돼요." }
                li { "밈캐치는 원본 해상도 파일을 다시 배포하지 않아요. 짤 제작에 필요한 가로 1080px 웹용 사본만 두고, 원본은 공유마당에서 받을 수 있어요." }
                li { "특정인을 비방하거나 혐오를 담은 자막은 만들지 말아 주세요. 그림은 누구나 쓸 수 있어도, 자막으로 생기는 책임은 만든 사람에게 있어요." }
                li {
                    "소재 선정 기준과 신고·삭제 방법은 "
                    a href="/editorial#materials" class="text-accent-text underline underline-offset-2" { "편집 원칙 · 제작용 소재" }
                    "에 정리했어요."
                }
            }
            p class="mt-4 text-sm leading-relaxed text-muted" { "그림은 모두 국립중앙박물관이 소장한 보물 ‘김홍도 필 풍속도 화첩’(단원풍속도첩) 25점 가운데 20점이에요. 화첩 안에서도 솜씨 차이가 있어 일부를 다른 화가의 그림으로 보는 견해가 있다는 점도 함께 적어 둡니다." }
        }
    }
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let site = &state.pages.site;
    let head = Head {
        title: TITLE.to_owned(),
        description: Some(DESCRIPTION.to_owned()),
        robots: robots(),
        canonical: Some(PATH.to_owned()),
        image: Some(ShareImage::site_default(site)),
        script: Some("studio"),
        ..Head::default()
    };
    html_cached(
        StatusCode::OK,
        PRERENDERED_PAGE_CACHE,
        document::page(site, &head, path_and_query(&request), main(&WORKS)),
    )
}

fn main(works: &[Work]) -> Markup {
    html! {
        main class="bg-background text-foreground" data-classics {
            div class="mx-auto max-w-site px-4 pb-16 pt-8 sm:pt-10" {
                header class="max-w-3xl" {
                    a href="/studio" class=(format!("inline-flex min-h-11 items-center gap-1 text-sm font-bold text-accent-text {FOCUS}")) { "밈 스튜디오" }
                    h1 class="mt-1 text-3xl font-extrabold tracking-tight sm:text-4xl" { (TITLE) }
                    p class="mt-3 text-base leading-relaxed text-muted sm:text-sm" { "단원 김홍도의 풍속화에 요즘 말로 자막을 달아 보세요. 그림은 모두 출처를 밝히면 고쳐 써도 되는 공공 저작물이고, 저장하는 PNG에는 출처가 자동으로 붙어요." }
                    div class="mt-5" {
                        (steps("만드는 순서", &[
                            (Glyph::Image, "그림 고르기"),
                            (Glyph::Type, "자막 넣기"),
                            (Glyph::Download, "PNG 저장"),
                            (Glyph::Share, "공유"),
                        ]))
                    }
                }
                (maker(works))
                (gallery(works))
                (rights(works))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_with(edit: impl FnOnce(&mut serde_json::Value)) -> String {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("classics.json")).expect("json");
        edit(&mut value);
        value.to_string()
    }

    #[test]
    fn the_manifest_loads_twenty_works_with_allowed_licences() {
        assert_eq!(WORKS.len(), 20);
        for work in WORKS.iter() {
            assert!(
                ALLOWED_LICENSES.contains(&work.license.as_str()),
                "{}",
                work.slug
            );
            assert!(
                work.source_url
                    .starts_with("https://gongu.copyright.or.kr/"),
                "{}",
                work.slug
            );
            assert!(work.uci.starts_with("G905-"), "{}", work.slug);
        }
    }

    #[test]
    fn every_image_of_the_manifest_is_in_public() {
        let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
        for work in WORKS.iter() {
            for path in [&work.image, &work.thumb] {
                let file = public.join(path.trim_start_matches('/'));
                assert!(file.is_file(), "{} is missing", file.display());
            }
        }
    }

    #[test]
    fn a_work_that_cannot_be_published_refuses_the_manifest() {
        let licence = manifest_with(|value| value["works"][3]["license"] = "CC BY-NC 4.0".into());
        assert_eq!(
            parse(&licence).unwrap_err(),
            "dambae-sseolgi: licence not allowed"
        );
        let nameless = manifest_with(|value| value["works"][0]["artist"] = " ".into());
        assert_eq!(
            parse(&nameless).unwrap_err(),
            "ssireum: missing attribution field"
        );
        let outside =
            manifest_with(|value| value["works"][1]["image"] = "/images/../x.webp".into());
        assert_eq!(
            parse(&outside).unwrap_err(),
            "seodang: image outside /images/classics"
        );
        let unknown = manifest_with(|value| value["works"][0]["extra"] = true.into());
        assert!(parse(&unknown).is_err());
    }

    #[test]
    fn the_credit_names_the_artist_the_source_the_licence_and_the_change() {
        let lines = credit(&WORKS[0]).join("\n");
        assert_eq!(
            lines,
            "김홍도 〈씨름〉 · 조선 18세기 후반 · 국립중앙박물관 소장\n출처: 공유마당(한국데이터베이스산업진흥원) UCI G905-13216448\nCC BY 4.0 · 원작에 자막을 더함 · catchmeme.com"
        );
    }

    #[test]
    fn the_page_lists_every_work_with_its_licence_source_and_credit() {
        let html = main(&WORKS).into_string();
        for work in WORKS.iter() {
            assert!(
                html.contains(&format!(r#"value="{}""#, work.slug)),
                "{}",
                work.slug
            );
            assert!(
                html.contains(&maud::html! { (work.source_url) }.into_string()),
                "{}",
                work.slug
            );
            assert!(html.contains(&format!("UCI {}", work.uci)), "{}", work.slug);
            assert!(
                html.contains(&maud::html! { (work.note) }.into_string()),
                "{}",
                work.slug
            );
            // The credit the canvas prints travels with each choice.
            let credit = maud::html! { (credit(work).join("\n")) }.into_string();
            assert!(
                html.contains(&format!(r#"data-credit="{credit}""#)),
                "{}",
                work.slug
            );
        }
        assert_eq!(html.matches(r#"type="radio""#).count(), 20);
        assert_eq!(
            html.matches(r#"" checked class="#).count(),
            1,
            "one painting starts chosen"
        );
        assert!(html.contains(r#"href="/editorial#materials""#));
        // Every external source opens without handing over this page.
        assert_eq!(
            html.matches(r#"rel="noopener noreferrer" target="_blank""#)
                .count(),
            20
        );
    }
}
