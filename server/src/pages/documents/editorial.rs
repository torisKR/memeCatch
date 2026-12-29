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
use crate::pages::document::Head;
use crate::pages::kit::{self, Icon};
use crate::pages::labels::SafetyLevel;
use crate::pages::meme_card::safety_badge;

const TITLE: &str = "편집 원칙 — 수록 기준·출처 확인·정정 기록";
const DESCRIPTION: &str = "밈캐치가 밈을 수록하는 기준과 사용 안전 신호를 매기는 근거를 공개합니다. 출처 확인과 저작권 검수 절차, 오류 정정 요청 방법과 실제 정정 기록도 확인할 수 있습니다.";

pub const REVISED_ON: &str = "2026-12-27";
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
    fn label(&self) -> (Icon, &'static str) {
        match self {
            Self::Fact => (Icon::PenLine, "내용 수정"),
            Self::Merge => (Icon::Layers, "문서 통합"),
            Self::Unpublish => (Icon::TriangleAlert, "비공개"),
            Self::Source => (Icon::Link, "출처 정정"),
        }
    }
}

/// The newest corrections stay in view; the older ones fold away.
const RECENT_CORRECTIONS: usize = 10;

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

/// The anchor a meme page links to: the meme's newest row, which may sit in the fold
/// (a fragment inside a closed `details` opens it).
pub fn correction_anchor(short_id: &str) -> String {
    format!("correction-{short_id}")
}

fn anchor(entry: &Correction) -> Option<String> {
    let id = entry.meme_short_id.as_deref()?;
    let newest = CORRECTIONS
        .iter()
        .find(|e| e.meme_short_id.as_deref() == Some(id))?;
    std::ptr::eq(newest, entry).then(|| correction_anchor(id))
}

pub fn corrections_for(short_id: &str) -> usize {
    CORRECTIONS
        .iter()
        .filter(|entry| entry.meme_short_id.as_deref() == Some(short_id))
        .count()
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let head = Head {
        languages: super::en_trust::pair_languages("/editorial", "/en/editorial"),
        ..korean_share(&state.pages.site, TITLE, DESCRIPTION, "/editorial", false)
    };
    respond(&state, &request, head, main())
}

fn corrections() -> Markup {
    let split = RECENT_CORRECTIONS.min(CORRECTIONS.len());
    let (recent, older) = CORRECTIONS.split_at(split);
    html! {
        (correction_table("정정 기록", recent))
        @if !older.is_empty() {
            details {
                summary class="cursor-pointer py-2 font-semibold" {
                    (kit::lead(Icon::History, &format!("이전 정정 {}건", older.len())))
                }
                (correction_table("이전 정정 기록", older))
            }
        }
    }
}

fn correction_table(caption: &str, entries: &[Correction]) -> Markup {
    html! {
        table class="w-full border-collapse text-left text-sm [overflow-wrap:anywhere]" {
            caption class="sr-only" { (caption) }
            thead class="border-b border-border" {
                tr {
                    th scope="col" class="py-2 pr-2" { "날짜" }
                    th scope="col" class="py-2 pr-2" { "유형" }
                    th scope="col" class="py-2" { "변경 내용과 이유" }
                }
            }
            tbody {
                @for entry in entries {
                    @let (mark, label) = entry.kind.label();
                    tr id=[anchor(entry)] class="border-b border-border align-top" {
                        td class="py-3 pr-2" {
                            time datetime=(entry.date) { (entry.date) }
                        }
                        td class="py-3 pr-2" { (kit::lead(mark, label)) }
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
                nav aria-label="문서 바로가기" class="mt-4 flex flex-wrap gap-2" {
                    (kit::chip_link(Icon::ShieldCheck, "#signal", "사용 안전 신호"))
                    (kit::chip_link(Icon::Scale, "#external-materials", "외부 자료와 라이선스"))
                    (kit::chip_link(Icon::History, "#corrections", "정정 기록"))
                }
                div class="mt-10 space-y-10 text-base leading-relaxed" {
                    section class=(SECTION) {
                        h2 class=(HEADING) { "무엇을 수록하나" }
                        p { "한국어권에서 모방·변형되며 실제로 퍼진 밈·유행어·챌린지를 다룹니다. 다른 밈을 몰라도 이해할 수 있게 뜻과 쓰임을 정리합니다. 사회적 논란은 사건의 배경과 표현을 피해야 하는 이유를 기록합니다. 확인되지 않은 신상 주장이나 특정인을 겨냥한 조롱은 피합니다." }
                        p { "수록한 밈은 모두 사이트에서 볼 수 있습니다. 검색엔진에 추천하는 밈 문서에는 날짜와 원문 링크가 있는 서로 다른 자료 세 건 이상이 필요합니다. 그중 한 건 이상에서 원래 표현이나 장면을 다른 맥락에 가져온 쓰임을 골라 어떻게 달라졌는지 해설합니다. 출연 소식이나 상품 출시 기사만 모인 문서는 자료가 많아도 추천하지 않습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "영상 기준" }
                        p { "대표 영상은 제작사·방송사·창작자가 공개한 HD(720p 이상) 장면을 우선 찾고, 영상의 주제와 재생 여부를 점검합니다. 실제 재생 화질은 원본과 연결 환경에 따라 달라집니다. 원래 쓰인 장면과 뒤에 다른 사람이 참여한 영상은 설명에서 구분합니다. 영상이 없거나 공개 여부가 달라진 경우에도 뜻·유래와 보존할 가치가 있는 설명은 남깁니다. 원촬영자를 알 수 없는 외부 클립은 밈캐치 제작물로 표시하지 않습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "출처 기준" }
                        p { "유래를 확인할 때는 원 게시물이나 원 보도를 우선 보고, 서로 독립된 자료와 대조합니다. 문서 끝의 번호가 붙은 출처 목록에는 확인한 자료를, 쓰임을 보여 주는 예시 옆에는 해당 원문 링크를 둡니다. 문서마다 확인한 출처 수가 다릅니다. 같은 행사를 촬영한 다른 영상, 같은 표현이 쓰인 별개 사례는 맥락을 살피는 자료로 안내합니다. 자료 공개가 중단되면 무엇을 참고했는지 알 수 있도록 수집 당시 제목과 게시처를 남길 수 있습니다. 긴 기사 제목은 일부만 인용합니다." }
                    }
                    section id="signal" class={(SECTION) " scroll-mt-24"} {
                        h2 class=(HEADING) { "사용 안전 신호" }
                        p { "지금 이 표현이 어떻게 받아들여질지 판단하고, 무엇을 보고 판단했는지 신호 옆에 표시합니다. 같은 표현도 상황에 따라 판정이 다를 때만 해당 상황의 신호를 보여 줍니다." }
                        ul class="list-disc space-y-1.5 pl-5" {
                            li { strong { "사용 기록 N건" } " · 공개 기록 중 다른 상황에 쓰인 사례를 따로 골라 해설했습니다. ‘관련 자료’는 인물이나 작품에 관한 보도도 포함합니다. 기록이 없는 상황은 판정을 지우고 ‘판정 보류’로 표시합니다." }
                            li { strong { "뜻·유래로 판단" } " · 아직 사용 기록을 모으지 않아 뜻과 유래만 보고 정했습니다. 문서의 절반 가까이가 여기에 해당합니다." }
                            li { strong { "출처와 기록" } " · 같은 글에서 세 가지 사례를 확인했다면 출처 1개, 기록 3건으로 셉니다. 사용법 목록은 밈별로 센 수를 합합니다." }
                            li { strong { "예문" } " · 대화에서 어떻게 들리는지 비교하도록 밈캐치가 쓴 문장입니다. 공개 기록 건수에서 제외합니다." }
                        }
                        ul class="list-disc space-y-1.5 pl-5" {
                            li { (safety_badge(SafetyLevel::Green)) " · 널리 이해되고 대체로 무리 없이 쓰입니다." }
                            li { (safety_badge(SafetyLevel::Yellow)) " · 관계나 대화의 성격에 따라 받아들이는 방식이 달라집니다." }
                            li { (safety_badge(SafetyLevel::Gray)) " · 새로 쓰면 유행이 지난 표현으로 받아들여질 수 있습니다." }
                            li { (safety_badge(SafetyLevel::Red)) " · 비하나 조롱으로 받아들여질 가능성이 커 사용을 피하는 편이 좋습니다. 추천과 광고에서도 제외합니다." }
                        }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "날짜" }
                        p { "‘처음 공개’는 밈캐치에 문서를 처음 공개한 날입니다. 검토일이 있는 문서는 ‘내용 검토’에 그 날짜를 표시합니다. 예문을 보강한 날은 해당 문단의 ‘예문 수정’에 따로 적습니다. 조회 수와 자동 상태 갱신은 내용 검토일에 반영하지 않습니다. 문서에는 확인된 해만 ‘○○년생 밈’으로 적습니다. 목록에도 확인된 해만 적고, 해를 확인하지 못한 밈은 연표에서 연대별로만 묶습니다." }
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "AI 사용" }
                        p { "자료 검색, 글·번역과 대화 예문의 초안에 AI를 활용합니다. 날짜·게시처·인용문은 원문과 대조하고, 상황을 가정해 쓴 답장은 밈캐치 예문으로 구분합니다. 예문은 실제 대화에서 수집한 개인정보를 사용하지 않습니다." }
                    }
                    section id="external-materials" class="scroll-mt-24 space-y-3" {
                        h2 class=(HEADING) { "외부 자료와 라이선스" }
                        p {
                            "제3자 영상은 내려받아 저장하지 않고 공식 임베드와 출처 링크로 연결합니다. 쿠팡 파트너스 상품 사진은 표시용 축소본(400px)만 보관합니다. 이용 허락을 확인한 공공 저작물은 아래 제작용 소재 기준에 따라 사용합니다."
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
                                "는 영화의 작품명·공개 연도·제작진 등 사실 항목의 출처로 씁니다. 드라마와 예능은 방송사·OTT의 공식 프로그램 페이지를 같은 용도로 씁니다. 작품마다 출처 링크를 함께 보여 주고, 스틸과 포스터는 사용하지 않습니다."
                            }
                        }
                        details class="space-y-3" {
                            summary class="cursor-pointer pt-2 font-bold" { (kit::lead(Icon::Scale, "제작용 소재 기준")) }
                            p id="materials" class="scroll-mt-24" { "「고전짤 만들기」에서 자막을 넣을 수 있는 그림은 아래 조건을 모두 만족하는 것만 씁니다." }
                            ul class="list-disc space-y-2 pl-5" {
                                li {
                                    strong { "이용 허락" }
                                    " · 작품별 원문 페이지에서 "
                                    a class=(LINK) href="https://creativecommons.org/licenses/by/4.0/deed.ko" { "CC BY 4.0" }
                                    ", "
                                    a class=(LINK) href="https://www.kogl.or.kr/" { "공공누리" }
                                    " 제0유형 또는 제1유형이 확인된 그림입니다. 상업적 이용이나 변경을 막는 조건(공공누리 제2·3·4유형, CC BY-NC·CC BY-ND)은 쓰지 않습니다. 같은 사이트 안에서도 저작물마다 조건이 다르므로 한 건씩 원문을 확인하고 확인한 날짜를 기록합니다."
                                }
                                li {
                                    strong { "받는 방법과 보관" }
                                    " · 로그인 없이 원문 페이지가 제공하는 다운로드로 받은 파일만 씁니다. 원본 해상도 파일은 다시 배포하지 않고 가로 1080px 웹 사본과 작은 미리보기만 둡니다."
                                }
                                li {
                                    strong { "기록" }
                                    " · 작품마다 작품명·작가·시대·소장처·라이선스·원문 주소·식별자(UCI 등)·확인 날짜를 목록으로 관리합니다. 지금은 "
                                    a class=(LINK) href="https://gongu.copyright.or.kr/" { "공유마당" }
                                    "에서 받은 저작권 보호기간 만료 그림을 씁니다."
                                }
                            }
                            p { "저장하는 PNG 아래쪽에는 작가·작품명·시대·소장처, 출처와 식별자(UCI), 라이선스, ‘원작에 자막을 더함’이 자동으로 들어갑니다. 이 표기가 없는 PNG는 만들어지지 않습니다. 화면에는 작품마다 원문 링크와 확인 날짜를 함께 보여 줍니다." }
                            p { "그림은 누구나 쓸 수 있어도 자막으로 생기는 책임은 만든 사람에게 있습니다. 특정인을 비방하거나 혐오를 담은 자막은 만들지 말아 주세요. 밈캐치는 만든 짤을 서버에 올리거나 대신 게시하지 않습니다." }
                            p {
                                "이용 조건이 바뀌었거나 잘못 확인된 그림을 발견하면 "
                                a class=(LINK) href="/contact#rights" { "저작권·초상권 삭제 요청" }
                                "에 작품명과 페이지 주소, 근거를 보내 주세요. 권리자 본인의 요청은 확인보다 먼저 해당 그림을 목록에서 내립니다. 원문 조건이 바뀐 사실이 확인되면 그 그림을 제작 목록과 해설에서 함께 뺍니다."
                            }
                        }
                    }
                    section id="corrections" class="scroll-mt-24 space-y-3" {
                        h2 class=(HEADING) { "정정 기록" }
                        p {
                            a class=(LINK) href="/contact#correction" { "정정 제보" }
                            "로 문서 주소와 고칠 부분, 근거 링크를 보내 주세요. 편집자가 확인하고 영업일 3일 안에 회신합니다."
                        }
                        (corrections())
                    }
                    section class=(SECTION) {
                        h2 class=(HEADING) { "광고와 편집의 분리" }
                        p { "영상이 공개돼 있거나 공식 플레이어로 재생할 수 있어도 그 장면을 광고와 함께 쓸 수 있는지는 따로 살핍니다. 상세 글에서는 각 영상의 허가 근거와 아동용 여부를 확인할 수 있어야 광고를 허용합니다. 확인이 끝나기 전에도 글과 참고 자료는 읽을 수 있습니다." }
                        p { "광고를 게재할 때는 본문 흐름 안에 ‘광고’라고 표시하고 영상과 내비게이션에서 떨어뜨려 배치합니다. 광고주는 밈 수록과 사용 안전 신호 결정에 관여하지 않습니다." }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn repository_corrections_parse_as_typed_editorial_entries() {
    for correction in CORRECTIONS.iter() {
        assert!(!correction.date.trim().is_empty());
        assert!(!correction.what.trim().is_empty());
        assert!(!correction.why.trim().is_empty());
    }
}

#[cfg(test)]
#[test]
fn only_the_newest_corrections_stay_open() {
    let html = corrections().into_string();
    let (open, folded) = html.split_once("<details").expect("older corrections fold");
    assert_eq!(open.matches("align-top\"").count(), RECENT_CORRECTIONS);
    assert_eq!(
        folded.matches("align-top\"").count(),
        CORRECTIONS.len() - RECENT_CORRECTIONS
    );
    assert!(folded.contains(&format!(
        "이전 정정 {}건",
        CORRECTIONS.len() - RECENT_CORRECTIONS
    )));
    for id in CORRECTIONS
        .iter()
        .filter_map(|e| e.meme_short_id.as_deref())
    {
        let anchor = format!(r#"id="{}""#, correction_anchor(id));
        assert_eq!(html.matches(&anchor).count(), 1, "{id} has one anchor");
    }
}
