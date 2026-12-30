//! `GET /privacy` (`app/(default)/privacy/page.tsx`): the privacy policy.
//!
//! Static copy.

use axum::extract::{Request, State};
use axum::response::Response;
use maud::{Markup, html};

use super::{korean_share, respond};
use crate::AppState;
use crate::pages::document::Head;

pub const REVISED_ON: &str = "2026-12-30";
const TITLE: &str = "개인정보처리방침 — 수집 항목·보관 기간·이용자 권리";
const DESCRIPTION: &str = "밈캐치 가입·로그인과 서비스 이용 중 수집하는 개인정보의 항목, 이용 목적, 보관 기간을 확인하세요. 정보 열람·정정·삭제 등 이용자 권리와 행사 방법도 안내합니다.";

/// The privacy policy. Its robots tag says `index, follow` explicitly.
pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let head = Head {
        robots: Some("index, follow"),
        languages: super::en_trust::pair_languages("/privacy", "/en/privacy"),
        ..korean_share(&state.pages.site, TITLE, DESCRIPTION, "/privacy", true)
    };
    respond(&state, &request, head, main())
}

fn main() -> Markup {
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            h1 class="page-title" { "개인정보처리방침" }
            p class="mt-2 text-sm text-muted" {
                (super::revision_date(REVISED_ON))
                " · 기존 방침 시행일 2026년 11월 25일"
            }
            div class="prose-sm mt-8 max-w-3xl space-y-8 text-base leading-relaxed" {
                section {
                    h2 class="text-xl font-bold" { "1. 수집하는 개인정보와 방법" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li {
                            strong { "회원가입(이메일)" }
                            ": 이메일 주소, 비밀번호(복원할 수 없는 해시 값으로만 저장), 닉네임 — 이용자가 가입 시 직접 입력"
                        }
                        li {
                            strong { "회원가입(카카오·구글 소셜 로그인)" }
                            ": 이메일 주소, 소셜 계정 식별자, 닉네임 — 이용자가 로그인 시 직접 제공"
                        }
                        li {
                            strong { "회원가입(TikTok 로그인)" }
                            ": TikTok 앱 전용 계정 식별자(open_id), 표시 이름, 프로필 사진 — 로그인 시 TikTok에서 제공받습니다. 계정 식별자는 일방향 변환한 값만 저장하며 TikTok 계정의 이메일 주소는 제공받지 않습니다."
                        }
                        li {
                            strong { "TikTok 공개 영상 가져오기(선택)" }
                            ": 공개 영상 ID·제목·설명·공유 URL — 이용자가 video.list 권한을 허용한 경우 최신 공개 영상 최대 20개를 검수 대기 제보로 저장합니다. 로그인과 영상 가져오기에 사용하는 TikTok 액세스 토큰은 요청 처리 중에만 사용하고 저장하지 않습니다."
                        }
                        li {
                            strong { "서비스 이용 중 생성" }
                            ": 제보·댓글·좋아요·저장 활동 기록, 관심 카테고리, 가명 세션 식별자와 조회·복사·공유·퀴즈·유입 이벤트"
                        }
                        li {
                            strong { "MemeCatch Plus 구독(선택)" }
                            ": 결제는 그로블(Groble) 결제창에서 이루어지며 카드 정보는 밈캐치에 전달되지 않습니다. 밈캐치는 그로블이 알려 주는 주문·구독 식별자, 상품명, 결제 금액·시각, 구독 상태와 다음 결제일만 저장합니다. 그로블이 함께 보내는 구매자 이름·이메일·전화번호는 저장하지 않습니다."
                        }
                        li {
                            strong { "2026년 11월에 종료된 이전 MemeCatch Plus 구매 기록" }
                            ": 이전에 받은 주문·거래 식별자, 결제 상태·금액·통화·시각은 문의 대응과 법정 보존 기간 동안만 분리 보관합니다."
                        }
                        li {
                            strong { "자동 수집" }
                            ": 접속 로그, 로그인 세션 쿠키, 선택적 이용 통계용 방문 식별 쿠키와 이용 기록을 서비스 서버(Oracle Cloud)에서 처리합니다."
                        }
                    }
                }
                section {
                    h2 class="text-xl font-bold" { "2. 이용 목적" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "회원 식별·로그인 상태 유지" }
                        li { "이용자가 선택한 TikTok 공개 영상을 검수 대기 제보로 가져오기" }
                        li { "제보 검수·커뮤니티 운영·부정 이용 방지" }
                        li { "저장한 밈·관심 카테고리 등 개인화 기능 제공" }
                        li { "종료된 유료 멤버십의 이전 구매·환불 문의 처리" }
                        li { "밈 유행 지표 집계(익명화된 통계 목적)" }
                    }
                }
                section {
                    h2 class="text-xl font-bold" { "3. 보관 기간 및 파기" }
                    p class="mt-3" { "회원 탈퇴 시 개인정보는 지체 없이 파기합니다. 다만 관계 법령에 따라 보존이 필요한 기록(예: 접속 로그 3개월, 통신비밀보호법)은 해당 기간 동안 보관 후 파기합니다. 탈퇴 후 제보·댓글은 작성자 정보가 분리된 상태로 남거나 삭제됩니다. 결제·취소·환불 기록은 관계 법령상 보존 의무가 있는 경우 해당 기간 동안 분리 보관한 뒤 파기합니다." }
                    p class="mt-3" { "파기 방법: 데이터베이스와 파일의 전자적 기록은 복구할 수 없는 방법으로 삭제하며, 암호화 백업에 남은 사본은 백업 보관 주기가 끝날 때 함께 삭제됩니다. 종이 문서로는 개인정보를 보관하지 않습니다." }
                }
                section {
                    h2 class="text-xl font-bold" { "4. 처리 위탁·외부 서비스 및 국외 이전" }
                    p class="mt-3" { "서비스 운영을 위해 아래 업체에 개인정보 처리를 위탁하거나 외부 서비스를 이용합니다. 국외 업체로의 이전은 서비스 이용 시점에 암호화된 네트워크(HTTPS)로 이루어지며, 보유 기간은 회원 탈퇴 또는 위탁 계약 종료 시까지(각 업체의 법정 보관 기간 제외)이며, PostHog 이용 통계는 최대 2년, 화면 기록은 30일입니다." }
                    div class="mt-3 overflow-x-auto focus-visible:outline-2 focus-visible:outline-accent" tabindex="0" role="region" aria-label="개인정보 보관 기간 표" {
                        table class="w-full min-w-[40rem] border-collapse text-sm" {
                            thead {
                                tr class="border-b border-border text-left" {
                                    th class="py-2 pr-3" { "이전받는 자(연락처)" }
                                    th class="py-2 pr-3" { "국가" }
                                    th class="py-2 pr-3" { "이전 항목" }
                                    th class="py-2" { "목적" }
                                }
                            }
                            tbody {
                                tr class="border-b border-border align-top" {
                                    td class="py-2 pr-3" { "Oracle Corporation (oracle.com/legal/privacy)" }
                                    td class="py-2 pr-3" { "일본(도쿄 리전)" }
                                    td class="py-2 pr-3" { "1항의 회원 정보·이용 기록·접속 로그 전체" }
                                    td class="py-2" { "웹 서버·데이터베이스 호스팅" }
                                }
                                tr class="border-b border-border align-top" {
                                    td class="py-2 pr-3" { "Cloudflare, Inc. (privacy@cloudflare.com)" }
                                    td class="py-2 pr-3" { "미국 등 Cloudflare 데이터센터 소재국" }
                                    td class="py-2 pr-3" { "접속 IP·요청 정보, 업로드 이미지, 암호화 백업, 인증 메일 수신 주소" }
                                    td class="py-2" { "CDN·보안 프록시, 이미지 저장소·백업(R2), 인증 메일 발송" }
                                }
                                tr class="border-b border-border align-top" {
                                    td class="py-2 pr-3" { "Google LLC (policies.google.com/privacy)" }
                                    td class="py-2 pr-3" { "미국" }
                                    td class="py-2 pr-3" { "구글 로그인 시 계정 식별자·이메일, 광고 게재 시 쿠키 기반 이용 행태" }
                                    td class="py-2" { "구글 로그인, AdSense 광고" }
                                }
                                tr class="border-b border-border align-top" {
                                    td class="py-2 pr-3" { "PostHog, Inc. (privacy@posthog.com)" }
                                    td class="py-2 pr-3" { "미국(US Cloud)" }
                                    td class="py-2 pr-3" { "쿼리 문자열 없는 페이지 경로, 이용 이벤트와 클릭·스크롤, 화면 기록, 성능·오류 정보, 설문·문의 답변, 유입 주소, 브라우저·기기 정보, IP 주소, 가명 방문자 식별자, 로그인 회원의 계정 식별 번호, 챗봇 응답의 모델·시간·토큰 수" }
                                    td class="py-2" { "이용 통계 분석과 화면 개선. 최대 2년(화면 기록 30일) 보관" }
                                }
                                tr class="border-b border-border align-top" {
                                    td class="py-2 pr-3" { "TikTok (tiktok.com/legal/privacy-policy)" }
                                    td class="py-2 pr-3" { "미국·싱가포르 등" }
                                    td class="py-2 pr-3" { "TikTok 로그인·영상 가져오기 요청 정보(1항 참고)" }
                                    td class="py-2" { "TikTok 로그인, 이용자가 선택한 공개 영상 목록 제공. 액세스 토큰은 저장하지 않음" }
                                }
                                tr class="align-top" {
                                    td class="py-2 pr-3" { "OpenRouter, Inc. (openrouter.ai/privacy)" }
                                    td class="py-2 pr-3" { "미국" }
                                    td class="py-2 pr-3" { "밈 챗봇에 입력한 질문 문장" }
                                    td class="py-2" { "밈 챗봇 답변 생성" }
                                }
                            }
                        }
                    }
                    p class="mt-3" { "국내 업체: 주식회사 카카오 — 카카오 로그인 인증(계정 식별자·이메일·닉네임)." }
                    p class="mt-3" { "MemeCatch Plus 결제는 리에종이 운영하는 그로블(groble.im) 결제창에서 처리됩니다. 결제에 필요한 휴대폰 번호와 결제 수단 정보는 그로블이 직접 수집하며 그로블의 개인정보 처리방침이 적용됩니다. 밈캐치는 결제를 계정에 연결하기 위해 회원 계정을 가리키는 참조값만 결제창 주소에 실어 보냅니다." }
                    p class="mt-3" { "국외 이전을 원하지 않으면 해당 로그인 방식이나 챗봇을 쓰지 않거나 회원 탈퇴를 요청할 수 있으며, PostHog로의 이전은 6항에서 이용 통계를 끄면 멈춥니다(개인정보가 없는 챗봇 응답 시간 등은 제외). 다만 서버 호스팅(Oracle)과 CDN(Cloudflare) 이전을 거부하면 서비스를 이용할 수 없습니다." }
                }
                section {
                    h2 class="text-xl font-bold" { "5. 이용자의 권리" }
                    p class="mt-3" { "이용자는 언제든지 자신의 개인정보 열람·정정·삭제·처리정지를 요청할 수 있습니다. MY 페이지에서 닉네임 변경이 가능하며, 탈퇴·기타 요청은 아래 문의처로 연락 주시면 지체 없이 처리합니다." }
                }
                section {
                    h2 class="text-xl font-bold" { "6. 쿠키 및 광고" }
                    p class="mt-3" { "로그인 세션 유지를 위한 필수 쿠키를 사용합니다. 브라우저 설정에서 쿠키를 거부할 수 있으나 로그인 기능이 제한될 수 있습니다." }
                    p class="mt-3" {
                        "본 서비스는 이용 통계 분석과 화면 개선을 위해 "
                        strong { "PostHog" }
                        "(PostHog, Inc., 미국)를 사용합니다. 방문 페이지, 유입 경로, 기기 유형, 클릭·스크롤과 문서 내 링크 이용, 화면 로딩 성능과 오류를 쿼리 문자열 없는 페이지 경로, 유입 주소, 브라우저·기기 정보, IP 주소, 가명 방문자 식별자와 함께 보냅니다. 로그인한 경우에는 계정 식별 번호를 함께 보내며 이메일과 닉네임은 보내지 않습니다. 예문 복사 시 문서 식별자, 버튼이 있는 화면과 선택한 말투를 집계합니다. 복사한 문장과 기기의 클립보드 내용은 수집하지 않습니다. 원본 장면 재생 이벤트(meme_video_play)에는 밈의 짧은 문서 ID(short_id)만 전송합니다. 이벤트의 사용자 지정 항목에 이메일이나 이름 같은 개인정보를 넣지 않습니다. 설문이나 문의 창이 표시되면 직접 제출한 내용이 전송됩니다."
                    }
                    p class="mt-3" { "유럽 밖의 지역에서는 불편한 부분을 찾으려고 화면과 마우스·터치 움직임을 기록합니다(세션 리플레이). 입력란의 내용은 가리고, 계정 메뉴, 챗봇 대화, 검색어가 보이는 부분, 구독 상태, MY·고객센터·제보·글쓰기·밈 스튜디오 작업·가입 정보 입력·비밀번호 재설정 화면은 기록하지 않습니다. 화면 기록은 30일 동안 보관합니다." }
                    p class="mt-3" { "브라우저 시간대가 유럽(유럽 경제 지역·영국·스위스)이면 PostHog는 기기에 아무것도 저장하지 않고 화면 기록, 설문, 문의 창, 안내 팝업을 사용하지 않습니다. 그 밖의 지역에서는 방문자 식별자와 방문 정보를 브라우저 저장소에 저장합니다." }
                    p class="mt-3" { "밈 챗봇이 답변을 만들면 사용한 모델, 응답 시간, 토큰 수, 오류 여부를 PostHog에 보냅니다. 질문과 답변 내용은 보내지 않습니다." }
                    div class="my-5 rounded-xl border border-border bg-surface p-4" id="usage-stats" {
                        h3 class="text-lg font-bold" { "이 브라우저의 이용 통계" }
                        p class="mt-2" { "어떤 글을 함께 읽고 어떤 예문을 복사하는지 집계합니다. 방문을 구분하는 밈캐치 쿠키(mc_growth_session)는 최대 30일간 유지됩니다. 첫 유입 경로는 브라우저에, 이번 방문의 유입 경로는 해당 탭에 저장합니다. 검색어와 복사한 문장은 통계로 보내지 않습니다." }
                        p class="mt-2" { "통계를 끄면 이 브라우저에서 PostHog와 밈캐치의 선택적 이용 통계 전송을 멈추고 저장한 유입 경로와 PostHog가 저장한 정보를 지웁니다. 이미 집계한 기록, 로그인·결제·보안에 필요한 처리, Google 광고 동의 설정은 별도로 관리합니다. 사이트 데이터를 지우면 이 선택도 초기화됩니다." }
                        div hidden data-measurement-prefs class="mt-3" {
                            button type="button" data-measurement-toggle class="ph-no-capture inline-flex min-h-11 items-center rounded-xl border border-border bg-surface-2 px-4 font-bold text-foreground" {}
                            p role="status" class="mt-2 text-sm text-muted" {}
                        }
                    }
                    p class="mt-3" {
                        "본 서비스는 광고 게재를 위해 "
                        strong { "Google AdSense" }
                        "를 사용할 수 있습니다. 광고 게재 시 Google 등 제3자 광고 사업자가 브라우저에 쿠키를 배치하거나 읽고, 웹 비콘·IP 주소·기기 식별자를 이용해 정보를 수집할 수 있습니다. 이 정보는 광고 게재와 측정에 쓰이며, 이전 방문 기록을 바탕으로 맞춤 광고가 표시될 수 있습니다. 검색 결과에는 광고를 게재하지 않으며, 광고 요청에 검색어와 개인을 식별하는 정보를 넣지 않습니다."
                    }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li {
                            "이용자는 "
                            a href="https://adssettings.google.com" target="_blank" rel="noopener noreferrer" class="text-accent-text underline underline-offset-2" { "Google 광고 설정" }
                            "에서 맞춤 광고를 해제할 수 있습니다."
                        }
                        li {
                            "쿠키 등 광고 관련 정보의 사용 방식은 "
                            a href="https://policies.google.com/technologies/partner-sites?hl=ko" target="_blank" rel="noopener noreferrer" class="text-accent-text underline underline-offset-2" { "Google이 파트너 사이트의 정보를 사용하는 방식" }
                            "을 참고하세요."
                        }
                    }
                    p class="mt-3" { "MemeCatch Plus 회원의 브라우저에는 광고를 불러오지 않도록 표시하는 쿠키(mc_plus)를 저장합니다. 이 쿠키에는 개인을 식별하는 정보가 없습니다." }
                    p class="mt-3" { "광고가 활성화된 경우 유럽 경제 지역(EEA)·영국·스위스에서 Google의 동의 메시지가 적용됩니다. 동의 설정은 메시지에서 선택하고 언제든 다시 열어 바꿀 수 있습니다. Google이 이 브라우저에서 동의 기능을 제공할 때 광고가 적용되는 글 하단의 ‘광고·쿠키 설정’을 누르면 선택을 철회하거나 변경할 수 있습니다." }
                    p class="mt-3" { "밈캐치는 일반 대중을 대상으로 운영하며 아동 대상 서비스로 지정하지 않습니다." }
                }
                section {
                    h2 class="text-xl font-bold" { "7. 개인정보의 안전성 확보 조치" }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "모든 통신은 HTTPS로 암호화하고, 비밀번호는 복원할 수 없는 해시 값으로만 저장합니다." }
                        li { "데이터베이스는 행 단위 접근 제어(RLS)로 본인과 운영자만 비공개 정보에 접근하도록 제한합니다." }
                        li { "운영 서버와 데이터베이스 접근 권한은 보호책임자 1인으로 한정하고, 백업은 암호화해 보관합니다." }
                        li { "관리자 작업은 감사 기록으로 남깁니다." }
                    }
                }
                section {
                    h2 class="text-xl font-bold" { "8. 개인정보 보호책임자 및 문의" }
                    p class="mt-3" {
                        "개인정보 보호책임자: 유주환 (대표·운영자)"
                        br;
                        "이메일: "
                        a href="mailto:korea@toris.kr" class="text-accent-text underline underline-offset-2" { "korea@toris.kr" }
                        br;
                        "전화: "
                        a href="tel:010-4365-3921" class="text-accent-text underline underline-offset-2" { "010-4365-3921" }
                    }
                    p class="mt-3" { "개인정보 열람·정정·삭제·처리정지 요청과 고충 처리는 위 연락처로 받으며, 지체 없이 답변·처리합니다." }
                }
                section {
                    h2 class="text-xl font-bold" { "9. 권익침해 구제 방법" }
                    p class="mt-3" { "개인정보 침해로 인한 구제를 받으려면 아래 기관에 분쟁 해결이나 상담을 신청할 수 있습니다." }
                    ul class="mt-3 list-disc space-y-1.5 pl-5" {
                        li { "개인정보분쟁조정위원회: 1833-6972 (www.kopico.go.kr)" }
                        li { "개인정보침해신고센터: 118 (privacy.kisa.or.kr)" }
                        li { "대검찰청: 1301 (www.spo.go.kr)" }
                        li { "경찰청: 182 (ecrm.police.go.kr)" }
                    }
                    p class="mt-3 text-sm text-muted" { "본 방침이 변경되는 경우 시행 7일 전 사이트 공지로 알립니다." }
                }
            }
        }
    }
}
