//! `GET /contact` (`app/(default)/contact/page.tsx`): how to reach the operator.
//!
//! Static copy.

use axum::extract::{Request, State};
use axum::response::Response;
use maud::{Markup, html};

use super::{korean_share, respond};
use crate::AppState;
use crate::pages::document::Head;

pub const REVISED_ON: &str = "2026-12-01";
const TITLE: &str = "문의";
const DESCRIPTION: &str = "밈캐치의 콘텐츠 정정, 저작권 삭제, 제휴 문의를 보낼 이메일 주소와 정정 제보에 적을 내용을 안내합니다. 정정 제보에는 영업일 3일 안에 회신합니다.";

/// The contact page.
pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let head = Head {
        languages: super::en_trust::pair_languages("/contact", "/en/contact"),
        ..korean_share(
            &state.pages.site,
            "문의 — 콘텐츠 정정·저작권·제휴",
            DESCRIPTION,
            "/contact",
            false,
        )
    };
    respond(&state, &request, head, main())
}

fn main() -> Markup {
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            div class="max-w-3xl" {
                h1 class="page-title" { (TITLE) }
                p class="mt-3 text-lg leading-relaxed text-muted" { "콘텐츠 정정, 저작권 삭제, 제휴 문의는 이메일로 보내 주세요." }
                p class="mt-6 text-base leading-relaxed" {
                    a href="mailto:toris@toris.kr" class="text-accent-text underline underline-offset-2" { "toris@toris.kr" }
                }
                p class="mt-4 text-base leading-relaxed" { "정정 제보에는 영업일 3일 안에 회신합니다." }
                p class="mt-3 text-sm text-muted" { (super::revision_date(REVISED_ON)) }
                section class="mt-10" {
                    h2 class="text-xl font-bold" { "문의 종류별로 보내 주실 내용" }
                    dl class="mt-4 space-y-5 text-base leading-relaxed" {
                        div id="correction" class="scroll-mt-24" {
                            dt class="font-bold" { "정정 제보" }
                            dd class="mt-1 text-muted" { "메일 제목에 ‘정정 제보’를 적고, 밈 문서 주소와 고칠 부분, 근거가 되는 링크를 보내 주세요. 고친 내용은 편집 원칙의 정정 기록에 남깁니다." }
                        }
                        div id="rights" class="scroll-mt-24" {
                            dt class="font-bold" { "저작권·초상권 삭제 요청" }
                            dd class="mt-1 text-muted" { "해당 문서 주소, 내릴 링크나 소재의 작품명, 권리 근거를 알려 주세요. 확인 후 해당 링크·임베드나 제작용 소재를 내리고 결과를 이메일로 알려 드립니다." }
                        }
                        div {
                            dt class="font-bold" { "개인정보" }
                            dd class="mt-1 text-muted" {
                                "계정 삭제나 수집 정보 확인은 "
                                a class="text-accent-text underline underline-offset-2" href="/privacy" { "개인정보처리방침" }
                                "의 절차를 따릅니다. 같은 주소로 보내 주시면 됩니다."
                            }
                        }
                        div {
                            dt class="font-bold" { "제휴·광고" }
                            dd class="mt-1 text-muted" { "회사나 단체 이름, 제안 내용, 원하는 일정을 적어 주세요. 사용 안전 신호등과 문서 내용은 제휴와 관계없이 편집 원칙에 따라 정합니다." }
                        }
                    }
                }
                section class="mt-10" {
                    h2 class="text-xl font-bold" { "로그인했다면" }
                    p class="mt-3 text-base leading-relaxed text-muted" {
                        "버그 신고나 건의는 "
                        a class="text-accent-text underline underline-offset-2" href="/support" { "고객센터" }
                        "에 남기면 답변이 같은 화면에 표시돼 진행 상황을 확인할 수 있어요."
                    }
                }
                section class="mt-10" {
                    h2 class="text-xl font-bold" { "누가 답하나요" }
                    p class="mt-3 text-base leading-relaxed text-muted" {
                        "밈캐치는 1인이 기획·개발·편집을 맡아 운영합니다. 모든 문의는 운영자가 직접 읽고 답합니다. 운영 방식과 수록 기준은 "
                        a class="text-accent-text underline underline-offset-2" href="/about" { "소개" }
                        "와 "
                        a class="text-accent-text underline underline-offset-2" href="/editorial" { "편집 원칙" }
                        "에 공개해 두었습니다."
                    }
                }
            }
        }
    }
}
