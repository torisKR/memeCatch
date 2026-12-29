//! The editorial archive and the person who maintains it.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use maud::{Markup, html};

use super::document::{self, Head, ShareImage};
use super::kit::{self, Icon};
use super::{directory, editor, html as html_response};
use crate::AppState;

/// `getIndexableKoreanMemeCount`: the public memes the sitemap lists, which
/// is the /memes directory. `None` when the catalog cannot be read.
async fn indexable_meme_count(state: &AppState) -> Option<usize> {
    directory::load(&state.pages, &state.db)
        .await
        .map(|items| items.len())
}

/// `Number.prototype.toLocaleString("ko-KR")` for a count: groups of three.
pub(super) fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let count = indexable_meme_count(&state).await;
    let site = &state.pages.site;
    let head = Head {
        title: "밈캐치 소개 — 밈의 유래와 쓰임을 확인하는 편집 과정".to_owned(),
        description: Some(DESCRIPTION.to_owned()),
        robots: None,
        canonical: Some("/about".to_owned()),
        languages: super::documents::en_trust::pair_languages("/about", "/en/about"),
        image: Some(ShareImage::site_default(site)),
        ..Head::default()
    };
    html_response(
        StatusCode::OK,
        document::page(site, &head, super::path_and_query(&request), main(count)),
    )
}

pub const REVISED_ON: &str = "2026-12-27";
const DESCRIPTION: &str = "밈캐치는 한국 밈과 인터넷 문화를 해설합니다. 원 게시물과 방송·보도 자료를 대조해 유래를 찾고, 실제 쓰인 기록과 직접 만든 예문을 구분해 소개합니다.";
const LINK: &str = "text-accent-text underline underline-offset-2";
const SECTION: &str = "space-y-3";
const HEADING: &str = "text-xl font-bold";

fn main(count: Option<usize>) -> Markup {
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            div class="max-w-3xl" {
                h1 class="page-title" { "밈캐치 소개" }
                p class="page-lede" { (DESCRIPTION) }
                @if let Some(count) = count {
                    p class="mt-3" { "오늘까지 " (grouped(count)) "건의 밈을 기록하고 있습니다." }
                }
                p class="mt-3 text-sm text-muted" {
                    (super::documents::revision_date(REVISED_ON))
                }
                div class="mt-10 space-y-10 text-base leading-relaxed" {
                    section class=(SECTION) {
                        h2 class=(HEADING) { "해설을 읽는 법" }
                        p { "같은 대사도 누가 누구에게 하느냐에 따라 다르게 들립니다. 밈 해설에서는 원래 장면과 다른 곳에서 쓴 기록을 나란히 읽고, 편집자가 쓴 두 가지 예문으로 그 차이를 보여 드립니다." }
                        p { "공식 대본을 찾지 못했거나 자료마다 표현이 다르면 확인한 범위를 밝힙니다. 글에 붙인 출처와 날짜로 근거를 확인할 수 있어요." }
                    }
                    section id="editor" class="scroll-mt-24 space-y-3 rounded-xl border border-border bg-surface p-5" {
                        h2 class=(HEADING) { (editor::NAME) }
                        p class="text-sm font-semibold text-muted" { (editor::ROLE) " · 1인 운영자" }
                        p { "온라인 커뮤니티와 인터넷 방송 문화를 오래 지켜본 개인 개발자입니다. 영상과 글에서 처음 쓰인 맥락을 찾고, 지금 누구에게 어떤 뜻으로 쓰이는지 살펴 사용 안전 신호를 정합니다. 오류 제보도 직접 확인합니다." }
                        p { a class=(LINK) href=(editor::GITHUB) { "GitHub 프로필" } }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "왜 만들었나" }
                        p {
                            "밈의 뜻을 알려주는 곳은 이미 많습니다. 정작 아쉬웠던 건 뜻을 알고 난 다음이었습니다. 뜻을 알아도 “이걸 회사 단톡방에서 써도 되나”는 여전히 알 수 없었고, 유행이 지난 줄 모르고 썼다가 분위기가 식는 일도 흔했습니다. 밈은 뜻보다 "
                            strong { "쓸 자리" }
                            "에서 사고가 납니다. 밈캐치는 그 지점에 답하려고 만들었습니다."
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "어떻게 만드나" }
                        (kit::steps("만드는 순서", &[
                            (Icon::Search, "쓰임 확인"),
                            (Icon::Film, "원본 장면"),
                            (Icon::Scale, "자료 대조"),
                            (Icon::ShieldCheck, "신호 표시"),
                            (Icon::BookCheck, "출처 공개"),
                        ]))
                        details {
                            summary class="inline-flex min-h-11 cursor-pointer items-center text-sm font-semibold text-accent-text" { "자세히" }
                            ol class="list-decimal space-y-1.5 pl-5" {
                                li { "실제 쓰임을 살펴 밈 후보를 고릅니다." }
                                li { "원본 장면을 찾고, 다른 영상으로 소개할 때는 어떤 장면인지 설명합니다." }
                                li { "원 게시물과 보도 자료를 대조하고 확인하지 못한 부분을 구분합니다." }
                                li { "뜻과 유래를 쓰고 사용 안전 신호와 그 근거를 표시합니다." }
                                li { "확인된 내용과 출처를 공개합니다. 대화 예문은 실제 사용 기록과 구분하고 검토 기록이 있는 문서는 검토일을 표시합니다." }
                            }
                        }
                        (kit::chip_link(Icon::PenLine, "/originals", "밈캐치 오리지널 밈"))
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "AI를 어디에 쓰나" }
                        p { "자료 검색과 글·번역·대화 예문 초안에 AI를 활용합니다. 확인된 오류는 원문을 대조해 고치고 정정 기록에 남깁니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "외부 자료" }
                        p { "우리말샘(CC BY-SA 2.0 KR)·KMDb 인용은 출처와 함께 표시합니다." }
                        (kit::chip_link(Icon::Scale, "/editorial#external-materials", "외부 자료와 라이선스"))
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "수익과 독립성" }
                        p { "광고 수익은 운영비에 쓰입니다. 광고주는 밈 수록과 사용 안전 신호 결정에 관여하지 않습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "연락과 정정" }
                        div class="flex flex-wrap gap-2" {
                            (kit::chip_link(Icon::MessageCircle, "/contact", "오류·권리 침해 제보"))
                            (kit::chip_link(Icon::History, "/editorial#corrections", "정정 기록"))
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_is_grouped_as_korean_locale_numbers_are() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1234567), "1,234,567");
    }

    #[test]
    fn copy_states_the_count_only_when_the_catalog_was_read() {
        assert!(main(Some(13)).into_string().contains("오늘까지 13건의 밈"));
        assert!(!main(None).into_string().contains("건의 밈"));
    }
}
