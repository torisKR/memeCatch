//! `GET /guides` and `GET /guides/{slug}` (`app/(default)/guides/`):
//! articles with editorial additions and links checked against the public catalog.
//! An unknown slug is the not-found document.

use std::sync::LazyLock;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use super::{korean_share, respond, revision_date};
use crate::AppState;
use crate::pages::{
    ads::{self, Page, Placement},
    directory::{self, Item},
    document::{self, Head, Site},
    editor, json_ld,
};
use crate::routes::public::labels::meme_path;

const GUIDES_JSON: &str = include_str!("../../../i18n/guides.json");
const REVISED_ON: &str = "2026-12-01";
pub const LIST_REVISED_ON: &str = "2026-12-27";
const AD_SECTION_CHARS: usize = 1_000;
const LIST_TITLE: &str = "밈 가이드 — 안전한 쓰임과 원본 출처 확인";
const LIST_DESCRIPTION: &str = "친구의 별명, 팬덤 용어, 짤에 붙일 문구를 상황별로 비교해 보세요. 같은 농담도 친구와 직장 동료가 다르게 받아들이는 이유를 예문으로 풀고, 영상의 원래 출처와 숏폼 챌린지의 권리도 살펴봅니다.";
const LINK: &str = "text-accent-text underline underline-offset-2";

#[derive(Deserialize)]
struct Guide {
    slug: String,
    title: String,
    description: String,
    /// YYYY-MM-DD.
    updated: String,
    intro: String,
    sections: Vec<Section>,
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Section {
    heading: String,
    paragraphs: Vec<String>,
    links: Option<Vec<GuideLink>>,
    practice: Option<Practice>,
}

#[derive(Deserialize)]
struct Practice {
    terms: Vec<String>,
    former_id: String,
    question: String,
    reply: String,
    reason: String,
    reference: Source,
}

#[derive(Deserialize)]
struct GuideLink {
    href: String,
    label: String,
}

#[derive(Deserialize)]
struct Source {
    title: String,
    publisher: String,
    url: String,
}

/// The slugs of `GUIDES`, in its order (the sitemap lists them).
pub(crate) fn slugs() -> impl Iterator<Item = &'static str> {
    GUIDES.iter().map(|guide| guide.slug.as_str())
}

pub(super) fn revised_on(slug: &str) -> Option<&'static str> {
    GUIDES
        .iter()
        .find(|guide| guide.slug == slug)
        .map(Guide::revised_on)
}

impl Guide {
    fn revised_on(&self) -> &str {
        match self.slug.as_str() {
            "usage-signals"
            | "before-sending-at-work"
            | "korean-meme-eras"
            | "checking-meme-sources"
            | "short-form-challenge-rights" => REVISED_ON,
            _ => &self.updated,
        }
    }
}

static GUIDES: LazyLock<Vec<Guide>> = LazyLock::new(|| {
    let mut guides: Vec<Guide> =
        serde_json::from_str(GUIDES_JSON).expect("i18n/guides.json parses");
    for guide in &mut guides {
        apply_edits(guide);
    }
    let mut context: Vec<Guide> = serde_json::from_str(include_str!(
        "../../../../data/editorial/context-guides.json"
    ))
    .expect("context guides parse");
    context.extend(guides);
    context
});

/// Only explicit, independently written answers have a destination here.
/// Read no fields from a withdrawn article. The ordinary public row wins
/// if an editor later republishes the topic.
pub(crate) fn context_for(former_id: &str) -> Option<String> {
    GUIDES.iter().find_map(|guide| {
        let index = guide.sections.iter().position(|section| {
            section
                .practice
                .as_ref()
                .is_some_and(|p| p.former_id == former_id)
        })?;
        Some(format!("/guides/{}#guide-part-{}", guide.slug, index + 1))
    })
}

fn search_key(value: &str) -> String {
    value
        .nfkc()
        .filter(|c| c.is_alphanumeric() || *c == '%')
        .collect()
}

/// Search only names the editor supplied, never an old row or a substring
/// in the body. In particular, a search for 전쟁 must not match 쟁.
pub(crate) fn answer(query: &str) -> Option<Markup> {
    if query.is_empty() || query.chars().count() > 64 {
        return None;
    }
    let key = search_key(query);
    let term = key.strip_suffix("뜻").unwrap_or(&key);
    if term.is_empty() {
        return None;
    }
    GUIDES.iter().find_map(|guide| {
        let (index, section) = guide.sections.iter().enumerate().find(|(_, section)| {
            section.practice.as_ref().is_some_and(|practice| {
                practice.terms.iter().any(|t| search_key(t) == term)
            })
        })?;
        let intro = section.paragraphs.first()?;
        Some(html! {
            section class="mt-7" aria-labelledby="guide-answer" data-guide-answer {
                h2 class="text-lg font-bold" id="guide-answer" { (section.heading) }
                p class="mt-2 leading-relaxed" { (intro) }
                div class="context-links" {
                    a href=(format!("/guides/{}#guide-part-{}", guide.slug, index + 1)) { "가이드에서 예문과 출처 보기 →" }
                }
            }
        })
    })
}

fn apply_edits(guide: &mut Guide) {
    for paragraph in guide
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.paragraphs)
    {
        let replacement = if paragraph.contains("게이지는 사이트 안의 조회 추이로 계산")
        {
            "사용 안전 신호는 표현이 대화에서 어떻게 받아들여질 수 있는지 알려 줍니다. 뜻과 실제 사용 예를 함께 확인하세요."
        } else if paragraph.contains("판단 근거도 용례의 맥락보다 조회 추이") {
            "‘이미 늦음’은 유행이 지나 지금 쓰면 어색하게 들리는 경우에 붙습니다. 편집자가 유행한 때와 쓰이는 맥락을 보고 정합니다."
        } else if paragraph.contains("‘이 판정의 근거’") {
            "친한 친구 사이에서 통하는 표현도 직장에서는 다르게 들릴 수 있습니다. 상세 문서에는 판정이 다른 상황의 신호를 표시합니다. 같은 표현이라도 상대와 대화의 목적을 함께 살펴보세요."
        } else if paragraph.contains("‘출처 확인 중’ 표시") {
            "밈캐치는 원본 장면과 나중에 따라 한 장면을 구분하고, 문서마다 확인한 자료를 표시합니다. 원본을 알고 있거나 출처 오류를 발견했다면 문의 페이지의 정정 제보로 알려 주세요."
        } else {
            continue;
        };
        *paragraph = replacement.to_owned();
    }

    let tips: &[(&str, &str)] = match guide.slug.as_str() {
        "checking-meme-sources" => &[
            (
                "큐레이션할 때 원작자와 출처 남기기",
                "밈을 카드뉴스나 모음 글에 소개할 때는 확인한 최초 게시물과 원작자 계정을 본문에 연결하세요. 원작자가 재업로드를 금지했는지 살피고, 영리 이용을 허용하는 라이선스가 있는지 확인하세요. 허용 범위가 불분명하면 사용 전에 권리자에게 문의하세요.",
            ),
            (
                "AI로 합성한 발언인지 확인하기",
                "유명인이 말하는 짧은 영상은 공식 채널에서 같은 발언이 나오는 전체 장면을 찾고, 발언 날짜와 장소를 원문을 인용한 보도와 대조하세요. 영상 설명의 합성 표시나 워터마크도 살펴보세요. 출처를 확인할 수 없는 장면은 실제 발언으로 공유하지 않습니다. 풍자나 패러디를 공유할 때는 원본으로 오해하지 않도록 표시하세요.",
            ),
        ],
        "short-form-challenge-rights" => &[(
            "홍보 계정과 공개 촬영에서 확인할 점",
            "계정 유형과 게시 목적에 맞는 플랫폼의 정식 라이선스 음원을 고르세요. 상업용 음원도 광고 게시나 다른 플랫폼으로 옮길 때 적용 범위가 달라질 수 있으므로 각 플랫폼의 안내를 확인하세요. 동의를 받기 어려운 행인이 식별된다면 그 장면을 자르거나 얼굴을 가린 뒤 올리세요.",
        )],
        _ => &[],
    };
    guide
        .sections
        .extend(tips.iter().map(|(heading, paragraph)| Section {
            heading: (*heading).to_owned(),
            paragraphs: vec![(*paragraph).to_owned()],
            links: None,
            practice: None,
        }));
}

/// The list of guides.
pub async fn list(State(state): State<AppState>, request: Request) -> Response {
    let head = Head {
        languages: super::en_trust::pair_languages("/guides", super::en_guides::INDEX_PATH),
        ..korean_share(
            &state.pages.site,
            LIST_TITLE,
            LIST_DESCRIPTION,
            "/guides",
            false,
        )
    };
    let main = html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            div class="max-w-3xl" {
                h1 class="page-title" { "밈캐치 가이드" }
                p class="page-lede" { "친구에게 건넬 말을 직접 골라 보세요. 밈캐치가 쓴 예문과 표현이 실제로 쓰인 자료를 함께 읽을 수 있습니다." }
                p class="mt-2 text-sm text-muted" { (revision_date(LIST_REVISED_ON)) }
                ul class="mt-10 space-y-6" {
                    @for guide in GUIDES.iter() {
                        li {
                            h2 class="text-xl font-bold" {
                                a class="underline decoration-transparent underline-offset-4 hover:decoration-current" href=(format!("/guides/{}", guide.slug)) { (guide.title) }
                            }
                            p class="mt-1.5 text-base leading-relaxed text-muted" { (guide.description) }
                            @if guide.sections.iter().any(|s| s.practice.is_some()) {
                                ul class="context-links" {
                                    @for (i, section) in guide.sections.iter().enumerate() {
                                        li {
                                            a href=(format!("/guides/{}#guide-part-{}", guide.slug, i + 1)) {
                                                (section.heading.split([',', '—']).next().unwrap_or(&section.heading).trim())
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    respond(&state, &request, head, main)
}

/// One guide, or the not-found document for a slug that is not one.
pub async fn article(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let Some(guide) = GUIDES.iter().find(|guide| guide.slug == slug) else {
        return crate::pages::not_found::response(
            &state.pages.site,
            crate::pages::path_and_query(&request),
        );
    };
    let path = format!("/guides/{}", guide.slug);
    let site = &state.pages.site;
    let head = Head {
        article: true,
        ads: Some(Page::Guide),
        ..korean_share(site, &guide.title, &guide.description, &path, false)
    };
    let has_meme_links = guide
        .sections
        .iter()
        .flat_map(|section| section.links.iter().flatten())
        .any(|link| link.href.starts_with("/memes/"));
    let catalog = if has_meme_links {
        directory::load(&state.pages, &state.db).await
    } else {
        None
    };
    let public_memes = catalog
        .as_deref()
        .map(|catalog| &catalog[..])
        .unwrap_or(&[]);
    let main = article_main(site, guide, &path, public_memes);
    let document = document::page(site, &head, crate::pages::path_and_query(&request), main);
    // Choices depend on the current public catalog and the active ad flags.
    crate::pages::html(StatusCode::OK, document)
}

fn article_main(site: &Site, guide: &Guide, path: &str, public_memes: &[Item]) -> Markup {
    let mut chars = guide.intro.chars().count();
    let mut placements = 0;
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            article class="max-w-3xl" {
                p class="text-sm" {
                    a class=(LINK) href="/guides" { "가이드" }
                }
                h1 class="page-title mt-2" { (guide.title) }
                div class="mt-2" {
                    (editor::byline(Some(&guide.updated), Some(guide.revised_on())))
                }
                (json_ld::article(site, path, &guide.title, Some(&guide.updated), Some(guide.revised_on())))
                p class="page-lede" { (guide.intro) }
                @for (index, section) in guide.sections.iter().enumerate() {
                    @let placement = {
                        let placement = if placements < 3 && chars >= AD_SECTION_CHARS {
                            placements += 1;
                            chars = 0;
                            Some(Placement::GuideSection(placements))
                        } else {
                            None
                        };
                        chars += section.paragraphs.iter().map(|p| p.chars().count()).sum::<usize>();
                        placement
                    };
                    @if let Some(placement) = placement {
                        (ads::slot(site, placement, Page::Guide.allows(path)))
                    }
                    section class="mt-12" {
                        h2 id=(format!("guide-part-{}", index + 1)) class="text-xl font-bold" { (section.heading) }
                        @for paragraph in &section.paragraphs {
                            p class="mt-3 text-base leading-relaxed" { (paragraph) }
                        }
                        @if let Some(task) = &section.practice {
                            div class="context-practice" {
                                p { (task.question) }
                                details {
                                    summary { "밈캐치 예문과 풀이" }
                                    p class="context-reply" { (task.reply) }
                                    p { (task.reason) }
                                }
                            }
                            p class="context-source" {
                                (task.reference.publisher) " · "
                                a class=(LINK) href=(task.reference.url) target="_blank" rel="noopener noreferrer" {
                                    (task.reference.title)
                                }
                            }
                        }
                        @let links: Vec<_> = section.links.iter().flatten()
                            .filter_map(|link| guide_link(&link.href, public_memes).map(|href| (href, &link.label)))
                            .collect();
                        @if !links.is_empty() {
                            ul class="mt-4 list-disc space-y-1.5 pl-5 text-base" {
                                @for (href, label) in links {
                                    li { a class=(LINK) href=(href) { (label) } }
                                }
                            }
                        }
                    }
                }
                @if !guide.sources.is_empty() {
                    section class="mt-12" {
                        h2 id="guide-references" class="text-xl font-bold" { "참고한 자료" }
                        ul class="mt-3 list-disc space-y-1.5 pl-5 text-base leading-relaxed" {
                            @for source in &guide.sources {
                                li {
                                    a href=(source.url) target="_blank" rel="noopener noreferrer" class=(LINK) { (source.title) }
                                    " "
                                    span class="text-muted" { "— " (source.publisher) }
                                }
                            }
                        }
                    }
                }
                p class="mt-12 text-base leading-relaxed text-muted" {
                    "이 글은 밈캐치의 "
                    a class=(LINK) href="/editorial" { "편집 원칙" }
                    "을 바탕으로 썼습니다. 틀린 내용을 발견하셨다면 "
                    a class=(LINK) href="/editorial#corrections" { "정정 요청" }
                    "으로 알려 주세요."
                }
            }
        }
    }
}

fn guide_link<'a>(href: &'a str, public_memes: &[Item]) -> Option<&'a str> {
    if href.starts_with("/memes/") {
        return public_memes
            .iter()
            .any(|item| meme_path(&item.short_id, &item.slug) == href)
            .then_some(href);
    }
    Some(match href {
        "/collections/2000s" => "/timeline#y2000s",
        "/collections/2010s" => "/timeline#y2010s",
        "/collections/2020s" => "/timeline#y2020s",
        _ => href,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_former_address_lands_on_one_sourced_example() {
        let mut seen = std::collections::HashSet::new();
        let mut names = std::collections::HashSet::new();
        for guide in GUIDES.iter() {
            for (i, section) in guide.sections.iter().enumerate() {
                let Some(p) = &section.practice else {
                    continue;
                };
                assert!(seen.insert(&p.former_id));
                assert!(!p.terms.is_empty());
                for term in &p.terms {
                    assert!(names.insert(search_key(term)), "duplicate term {term}");
                    let answer = answer(term).unwrap().into_string();
                    assert!(answer.contains(&context_for(&p.former_id).unwrap()));
                    assert!(!answer.contains(&p.former_id));
                }
                assert!(p.reference.url.starts_with("https://"));
                assert!(!p.reply.is_empty() && !p.reason.is_empty());
                assert_eq!(
                    context_for(&p.former_id),
                    Some(format!("/guides/{}#guide-part-{}", guide.slug, i + 1))
                );
            }
        }
        assert_eq!(seen.len(), 16);
        assert!(context_for("unknown1").is_none());
        for unrelated in ["", "뜻", "전쟁", "피", "쟁이", "메린이 지구정복"] {
            assert!(answer(unrelated).is_none());
        }
    }

    #[test]
    fn guides_only_emit_meme_links_with_a_public_catalog_match() {
        assert_eq!(GUIDES.len(), 9);
        assert!(GUIDES.iter().all(|guide| !guide.sections.is_empty()));
        let public = [Item {
            id: "fixture".to_owned(),
            short_id: "shortid".to_owned(),
            slug: "a".to_owned(),
            title: "공개 밈".to_owned(),
            summary: String::new(),
            category: "phrase".to_owned(),
            origin_year: None,
            red: false,
            essay: None,
            recorded: None,
        }];
        assert_eq!(guide_link("/memes/shortid-a", &[]), None);
        assert_eq!(guide_link("/memes/another-a", &public), None);
        assert_eq!(
            guide_link("/memes/shortid-a", &public),
            Some("/memes/shortid-a")
        );
        assert_eq!(
            guide_link("/collections/2000s", &public),
            Some("/timeline#y2000s")
        );
        assert_eq!(revised_on("usage-signals"), Some(REVISED_ON));
        assert_eq!(revised_on("korean-meme-eras"), Some(REVISED_ON));
        assert_eq!(revised_on("missing"), None);
    }
}
