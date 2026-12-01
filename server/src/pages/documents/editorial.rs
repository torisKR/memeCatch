//! `GET /editorial` (`app/(default)/editorial/page.tsx`): what is listed, how the usage signal is set, how content is reviewed and corrected.
//!
//! Static copy.

use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::response::Response;
use maud::{Markup, html};
use serde::Deserialize;

use super::{korean_share, respond};
use crate::AppState;

const TITLE: &str = "편집 원칙";
const DESCRIPTION: &str = "밈캐치가 밈을 수록하는 기준, 사용 안전 신호를 매기는 근거, 사실확인·저작권 검수 절차와 오류 정정 요청 방법을 공개합니다.";

pub const REVISED_ON: &str = "2026-12-01";
const LINK: &str = "text-accent-text underline underline-offset-2";
const HEADING: &str = "text-xl font-bold";
const SECTION: &str = "space-y-3";

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Fact,
    Merge,
    Unpublish,
    Source,
}

impl Kind {
    fn label(&self) -> &'static str {
        match self {
            Self::Fact => "내용 수정",
            Self::Merge => "문서 통합",
            Self::Unpublish => "비공개",
            Self::Source => "출처 정정",
        }
    }
}

#[derive(Deserialize)]
struct Correction {
    date: String,
    meme_short_id: Option<String>,
    what: String,
    why: String,
    kind: Kind,
}

static CORRECTIONS: LazyLock<Vec<Correction>> = LazyLock::new(|| {
    let mut entries: Vec<Correction> =
        serde_json::from_str(include_str!("../../../../data/editorial/corrections.json"))
            .expect("valid corrections.json");
    entries.sort_by(|a, b| b.date.cmp(&a.date));
    entries
});

pub fn corrections_for(short_id: &str) -> usize {
    CORRECTIONS
        .iter()
        .filter(|entry| entry.meme_short_id.as_deref() == Some(short_id))
        .count()
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let head = korean_share(&state.pages.site, TITLE, DESCRIPTION, "/editorial", false);
    respond(&state, &request, head, main())
}

fn correction_table() -> Markup {
    html! {
        table class="w-full border-collapse text-left text-sm [overflow-wrap:anywhere]" {
            caption class="sr-only" { "정정 기록" }
            thead class="border-b border-border" {
                tr {
                    th scope="col" class="py-2 pr-2" { "날짜" }
                    th scope="col" class="py-2 pr-2" { "유형" }
                    th scope="col" class="py-2" { "변경 내용과 이유" }
                }
            }
            tbody {
                @for entry in CORRECTIONS.iter() {
                    tr class="border-b border-border align-top" {
                        td class="py-3 pr-2" {
                            time datetime=(entry.date) { (entry.date) }
                        }
                        td class="py-3 pr-2" { (entry.kind.label()) }
                        td class="space-y-1 py-3" {
                            p { (entry.what) }
                            p class="text-muted" { (entry.why) }
                        }
                    }
                }
            }
        }
    }
}

fn main() -> Markup {
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            div class="max-w-3xl" {
                h1 class="page-title" { "편집 원칙" }
                p class="mt-2 text-sm text-muted" {
                    (super::revision_date(REVISED_ON))
                }
                p class="page-lede" { "밈을 공개하는 기준과, 틀린 내용을 고치는 방법을 공개합니다." }
                div class="mt-10 space-y-10 text-base leading-relaxed" {
                    section class=(SECTION) {
                        h2 class=(HEADING) { "무엇을 수록하나" }
                        p { "한국어권에서 모방·변형되며 실제로 퍼진 밈·유행어·챌린지를 다룹니다. 다른 밈을 몰라도 이해할 수 있는 뜻과 관찰한 용례를 정리하고, 공식·원본 영상 장면이 확인된 밈만 공개합니다. 사건이나 인물 자체를 다루는 기록, 확인되지 않은 신상 주장, 특정 개인을 겨냥한 조롱은 수록하지 않습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "영상 기준" }
                        p { "제작사·방송사·창작자의 공식 또는 원본 채널에서 장면과 HD 화질(720p 이상)을 확인합니다. 다시 올린 사본이나 TikTok·Instagram 영상 하나만으로는 공개 기준을 충족할 수 없습니다. 매일 링크를 확인하며, 장면이 삭제되면 확인한 날 문서를 비공개로 전환합니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "출처 기준" }
                        p { "서로 독립된 출처를 두 곳 이상 대조합니다. 그중 한 곳 이상은 원 게시물이나 원 보도처럼 위키 밖에서 확인할 수 있는 자료를 씁니다. 출처가 뒷받침하는 문장 끝에 번호를 붙여 원문을 열어 볼 수 있게 합니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "사용 안전 신호" }
                        p { "편집자가 공개된 대화와 게시물의 실제 용례를 살펴 지금 이 표현이 어떻게 받아들여질지 판단합니다. 같은 표현도 상황에 따라 판정이 다를 때만 해당 상황의 신호를 보여 줍니다." }
                        ul class="list-disc space-y-1.5 pl-5" {
                            li { strong { "써도 됨" } " · 널리 이해되고 대체로 무리 없이 쓰입니다." }
                            li { strong { "맥락 주의" } " · 관계나 대화의 성격에 따라 받아들이는 방식이 달라집니다." }
                            li { strong { "이미 늦음" } " · 새로 쓰면 유행이 지난 표현으로 받아들여질 수 있습니다." }
                            li { strong { "쓰면 위험" } " · 비하나 조롱으로 받아들여질 가능성이 커 사용을 피하는 편이 좋습니다. 추천과 광고에서도 제외합니다." }
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "유행 단계" }
                        p { "편집자가 최근에 확인한 용례와 다시 쓰이는 맥락을 보고 급상승, 유행 중, 식는 중, 추억으로 구분합니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "날짜" }
                        p { "‘처음 공개’는 밈캐치에 문서를 처음 공개한 날입니다. ‘내용 검토’는 편집자가 본문과 출처를 대조한 기록이 있는 날에 표시합니다. 조회 수와 자동 상태 갱신은 내용 검토일에 반영하지 않습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "AI 사용" }
                        p { "자료 검색과 글·번역의 초안에 AI를 활용합니다. 공개 문장은 편집자가 출처와 대조해 고칩니다. 편집자 검수를 거쳐 공개합니다." }
                    }
                    section id="external-materials" class="scroll-mt-24 space-y-3" {
                        h2 class=(HEADING) { "외부 자료와 라이선스" }
                        p {
                            "제3자 영상·사진 파일은 내려받아 서비스에 저장하지 않습니다. 공식 임베드와 출처 링크로 연결합니다. 이용 허락을 확인한 공공 저작물은 아래 제작용 소재 기준에 따라 사용합니다."
                        }
                        ul class="list-disc space-y-2 pl-5" {
                            li {
                                a class=(LINK) href="https://opendict.korean.go.kr/" { "국립국어원 우리말샘" }
                                "의 뜻풀이를 인용할 때는 원문 그대로 표시하고 항목 링크와 "
                                a class=(LINK) href="https://creativecommons.org/licenses/by-sa/2.0/kr/" { "CC BY-SA 2.0 KR" }
                                "을 밝힙니다."
                            }
                            li {
                                a class=(LINK) href="https://www.kmdb.or.kr/" { "한국영상자료원 KMDb" }
                                "는 작품명·공개 연도·제작진 등 사실 항목의 출처로 씁니다. 스틸과 포스터는 사용하지 않습니다."
                            }
                        }
                        h3 class="pt-2 font-bold" { "제작용 소재" }
                        p {
                            "고전짤 제작에는 "
                            a class=(LINK) href="https://gongu.copyright.or.kr/" { "공유마당" }
                            "의 CC BY·저작권 보호기간 만료 저작물과 "
                            a class=(LINK) href="https://www.kogl.or.kr/" { "공공누리" }
                            " 0·1유형 이미지만 사용합니다. 결과물에 작품명·작가·출처·라이선스를 자동으로 표시합니다. 원본 해상도 파일은 재배포하지 않습니다."
                        }
                        p {
                            "소재 이용에 문제가 있으면 "
                            a class=(LINK) href="/contact#rights" { "저작권·초상권 삭제 요청" }
                            "에 작품명과 페이지 주소, 권리 근거를 보내 주세요. 확인 후 문제가 있는 소재를 내리고 결과를 이메일로 알려 드립니다."
                        }
                    }
                    section id="corrections" class="scroll-mt-24 space-y-3" {
                        h2 class=(HEADING) { "정정 기록" }
                        p {
                            a class=(LINK) href="/contact#correction" { "정정 제보" }
                            "로 문서 주소와 고칠 부분, 근거 링크를 보내 주세요. 편집자가 확인하고 영업일 3일 안에 회신합니다."
                        }
                        (correction_table())
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "광고와 편집의 분리" }
                        p { "광고를 게재할 때는 본문 흐름 안에 ‘광고’라고 표시하고 영상과 내비게이션에서 떨어뜨려 배치합니다. 광고주는 밈 수록과 사용 안전 신호 결정에 관여하지 않습니다." }
                    }
                }
            }
        }
    }
}
