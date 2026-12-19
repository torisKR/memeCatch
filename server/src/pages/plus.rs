//! `/plus` (route id `page-plus`): what MemeCatch Plus is, what it costs
//! and how it is paid for and ended. Groble reviews this page as the
//! product's entry page, so the price and the terms here are the ones
//! registered there (docs/monetization/groble-plus.md).
//!
//! The page shows the caller's own Plus, so it is never cached.

use axum::extract::{Request, State};
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use maud::{Markup, html};

mod compare;

use super::about::grouped;
use super::document::{Head, ShareImage};
use super::kit::{self, Icon};
use crate::AppState;
use crate::auth::resolve_session;
use crate::routes::plus::{self, CHECKOUT_PATH, Membership, SIGN_IN_TO_CHECKOUT};

const TITLE: &str = "MemeCatch Plus — 광고 없이, 워터마크 없이";
const DESCRIPTION: &str = "밈캐치의 사전·검색·커뮤니티는 계속 무료입니다. MemeCatch Plus는 광고 없는 화면과 워터마크 없는 밈 카드를 원하는 분을 위한 월 구독입니다.";
/// Groble's "주문조회": a buyer's payments, where a subscription is ended.
const ORDERS_URL: &str = "https://www.groble.im/account/purchases";
const REFUND_URL: &str = "https://www.groble.im/legal/refund";
const BUTTON: &str = "inline-flex min-h-11 items-center rounded-full bg-accent-strong px-6 text-sm font-bold text-white transition-transform active:scale-[0.97]";
const LINK: &str = "text-accent-text underline underline-offset-2";
const PANEL: &str = "mt-6 rounded-xl border border-border bg-surface p-5";

enum Viewer {
    SignedOut,
    Free,
    Member(Membership),
}

pub async fn page(State(state): State<AppState>, request: Request) -> Response {
    let user = resolve_session(&state, request.headers())
        .await
        .ok()
        .flatten();
    // Without an answer the page offers nothing it cannot check, and leaves
    // the hint cookie as it is.
    let (viewer, known) = match &user {
        None => (Viewer::SignedOut, false),
        Some(user) => match plus::membership(&state, &user.id).await {
            Ok(Some(member)) => (Viewer::Member(member), true),
            Ok(None) => (Viewer::Free, true),
            Err(error) => {
                tracing::warn!(%error, "plus status could not be read");
                (Viewer::Free, false)
            }
        },
    };
    let groble = &state.config.groble;
    let price = groble.checkout_url().and(groble.price_krw);
    let returned = request
        .uri()
        .query()
        .is_some_and(|query| query.split('&').any(|pair| pair == "paid=1"));
    let head = Head {
        title: TITLE.to_owned(),
        description: Some(DESCRIPTION.to_owned()),
        canonical: Some("/plus".to_owned()),
        image: Some(ShareImage::site_default(&state.pages.site)),
        ..Head::default()
    };
    let member = matches!(viewer, Viewer::Member(_));
    let mut response = super::account::respond(
        &state,
        &request,
        "private, no-store",
        head,
        main(
            &viewer,
            price,
            returned,
            super::ads::live(&state.pages.site),
        ),
    );
    if known {
        response
            .headers_mut()
            .insert(SET_COOKIE, plus::hint_cookie(&state, member));
    }
    response
}

fn price_line(price: u32) -> Markup {
    html! {
        p class="text-2xl font-extrabold" {
            "월 " (grouped(price as usize)) "원"
            span class="ml-2 text-sm font-medium text-muted" { "부가세 포함 · 매월 자동 결제 · 언제든 해지" }
        }
    }
}

/// A member's state in a word, and the sentence that goes with it
/// (empty when there is no date to give). `/my` shows the same.
pub(super) fn state_of(member: &Membership) -> (&'static str, String) {
    match (member.status.as_str(), member.next_billing_date.as_deref()) {
        ("cancel_requested", Some(day)) => ("해지 예정", format!("{day}까지 이용할 수 있어요.")),
        ("cancel_requested", None) => (
            "해지 예정",
            "결제한 기간이 끝날 때까지 이용할 수 있어요.".to_owned(),
        ),
        ("past_due", _) => (
            "결제 확인 필요",
            "최근 결제가 실패했어요. 그로블 주문 조회에서 결제 수단을 확인해 주세요.".to_owned(),
        ),
        (_, Some(day)) => ("이용 중", format!("다음 결제일은 {day}입니다.")),
        (_, None) => ("이용 중", String::new()),
    }
}

/// Where the subscribe button leads and what it says, for a viewer who can
/// start paying now.
fn step(
    viewer: &Viewer,
    price: Option<u32>,
    returned: bool,
) -> Option<(&'static str, &'static str)> {
    match (viewer, price) {
        _ if returned => None,
        (Viewer::SignedOut, Some(_)) => Some((SIGN_IN_TO_CHECKOUT, "로그인하고 구독하기")),
        (Viewer::Free, Some(_)) => Some((CHECKOUT_PATH, "구독하기")),
        _ => None,
    }
}

/// The same step once more under the comparison, which is a screen or two
/// below the panel.
fn again(viewer: &Viewer, price: Option<u32>, returned: bool) -> Markup {
    let (Some((href, label)), Some(price)) = (step(viewer, price, returned), price) else {
        return html! {};
    };
    html! {
        div class="mt-8 flex flex-wrap items-center justify-between gap-x-5 gap-y-3 rounded-xl bg-surface-2 px-5 py-4" {
            p class="font-bold" {
                "월 " (grouped(price as usize)) "원"
                span class="ml-2 text-sm font-medium text-muted" { "언제든 해지" }
            }
            a class=(BUTTON) href=(href) rel="nofollow" { (label) }
        }
    }
}

/// The caller's state and the one thing to do next.
fn panel(viewer: &Viewer, price: Option<u32>, returned: bool) -> Markup {
    match (viewer, price) {
        (Viewer::Member(member), _) => {
            let (state, detail) = state_of(member);
            html! {
                section class=(PANEL) aria-label="내 구독" {
                    p class="inline-flex items-center gap-2 text-lg font-bold" {
                        (kit::icon(Icon::ShieldCheck, "size-5 text-accent-text"))
                        "Plus " (state)
                    }
                    @if returned {
                        p class="mt-2" role="status" { "결제가 확인됐어요. 지금부터 Plus 혜택이 적용됩니다." }
                    }
                    @if !detail.is_empty() {
                        p class="mt-2 text-muted" { (detail) }
                    }
                    @if returned {
                        // `ui/page.js` turns this into the way back to the
                        // meme whose card panel led here.
                        p class="mt-4" { a class=(BUTTON) href="/explore" data-plus-back { "밈 보러 가기" } }
                    }
                    p class="mt-4" {
                        a class=(LINK) href=(ORDERS_URL) target="_blank" rel="noopener noreferrer" { "그로블 주문 조회에서 결제 수단 변경·해지" }
                    }
                }
            }
        }
        (_, None) => html! {
            section class=(PANEL) aria-label="구독" {
                p class="text-lg font-bold" { "곧 시작합니다" }
                p class="mt-2 text-muted" { "결제 준비가 끝나면 이 페이지에서 구독할 수 있어요." }
            }
        },
        // Back from the payment window without a session (another browser,
        // or signed out since): the payment belongs to the account that paid.
        (Viewer::SignedOut, Some(_)) if returned => html! {
            section class=(PANEL) aria-label="구독" {
                p class="text-lg font-bold" { "결제를 마치셨나요?" }
                p class="mt-2 text-muted" { "구독은 결제할 때 로그인했던 계정에 연결돼요. 그 계정으로 로그인하면 바로 확인할 수 있어요." }
                p class="mt-4" { a class=(BUTTON) href="/login?next=%2Fplus%3Fpaid%3D1" { "로그인하고 확인하기" } }
            }
        },
        (Viewer::SignedOut, Some(price)) => html! {
            section class=(PANEL) aria-label="구독" {
                (price_line(price))
                p class="mt-4" { a class=(BUTTON) href=(SIGN_IN_TO_CHECKOUT) rel="nofollow" { "로그인하고 구독하기" } }
                p class="mt-3 text-sm text-muted" { "구독은 로그인한 계정에 연결됩니다. 로그인하면 그로블 결제창으로 이어져요." }
            }
        },
        // Back from the payment window before Groble's event: asking to pay
        // again here would charge twice. `ui/page.js` asks
        // `/api/plus/status` and draws the page again once Plus is there;
        // when its checks run out it shows the `data-plus-late` parts, the
        // way out for someone who came back without paying.
        (Viewer::Free, Some(_)) if returned => html! {
            section class=(PANEL) aria-label="구독" data-plus-waiting {
                div data-plus-checking {
                    p class="flex items-center gap-2.5 text-lg font-bold" role="status" {
                        span aria-hidden="true" class="h-4 w-4 animate-spin rounded-full border-2 border-current/30 border-t-current" {}
                        "결제를 확인하고 있어요"
                    }
                    p class="mt-2 text-muted" { "보통 몇 초 안에 끝나고, 확인되면 이 화면이 바뀝니다." }
                }
                div hidden data-plus-late {
                    p class="text-lg font-bold" role="status" { "아직 결제가 확인되지 않았어요" }
                    p class="mt-2 text-muted" { "결제를 마쳤다면 다시 결제하지 말고 조금 뒤에 다시 확인해 주세요. 결제창을 닫았거나 결제하지 않았을 때만 구독 화면에서 다시 시작하세요." }
                }
                p class="mt-4 flex flex-wrap items-center gap-x-5 gap-y-2" {
                    a class=(BUTTON) href="/plus?paid=1" { "다시 확인" }
                    a class={(LINK) " inline-flex min-h-11 items-center"} href="/plus" hidden data-plus-late { "결제하지 않았다면 구독 화면으로" }
                }
                p class="mt-3 text-sm text-muted" {
                    "몇 분이 지나도 그대로라면 "
                    a class=(LINK) href="/contact" { "문의" }
                    "로 알려 주세요. 결제를 다시 하지 않아도 됩니다."
                }
            }
        },
        (Viewer::Free, Some(price)) => html! {
            section class=(PANEL) aria-label="구독" {
                (price_line(price))
                p class="mt-4" { a class=(BUTTON) href=(CHECKOUT_PATH) rel="nofollow" { "구독하기" } }
                p class="mt-3 text-sm text-muted" { "그로블 결제창으로 이동합니다." }
            }
        },
    }
}

fn main(viewer: &Viewer, price: Option<u32>, returned: bool, ads_live: bool) -> Markup {
    let member = matches!(viewer, Viewer::Member(_));
    html! {
        main class="mx-auto max-w-site px-4 pb-16 pt-10" {
            div class="max-w-3xl" {
                p class="text-sm font-semibold text-accent-text" { "MemeCatch Plus" }
                h1 class="page-title" { "광고 없이, 워터마크 없이" }
                p class="page-lede" { "밈캐치의 사전·검색·커뮤니티는 지금처럼 무료입니다. Plus는 더 깔끔하게 쓰고 싶은 분을 위한 월 구독이고, 구독료는 밈 기록을 이어 가는 데 씁니다." }
                (panel(viewer, price, returned))
                (compare::section(ads_live, member))
                (again(viewer, price, returned))
                section class="mt-10 space-y-3" {
                    h2 class="text-xl font-bold" { (kit::lead(Icon::Info, "결제 안내")) }
                    ul class="list-disc space-y-1.5 pl-5 text-base leading-relaxed" {
                        @if let Some(price) = price {
                            li { "월 " (grouped(price as usize)) "원(부가세 포함)이 가입일을 기준으로 매월 자동 결제됩니다." }
                        }
                        li { "결제는 그로블(Groble) 결제창에서 이루어지며, 밈캐치는 카드 정보를 받지 않습니다." }
                        li { "혜택은 결제가 확인되는 즉시 로그인한 계정에 적용됩니다." }
                        li {
                            "해지는 언제든 "
                            a class=(LINK) href=(ORDERS_URL) target="_blank" rel="noopener noreferrer" { "그로블 주문 조회" }
                            "에서 할 수 있고, 해지해도 이미 결제한 기간이 끝날 때까지 혜택이 유지됩니다."
                        }
                        li {
                            "청약철회와 환불은 결제창에 표시된 환불 규정과 "
                            a class=(LINK) href=(REFUND_URL) target="_blank" rel="noopener noreferrer" { "그로블 환불 규정" }
                            "을 따릅니다. 궁금한 점은 "
                            a class=(LINK) href="/contact" { "문의" }
                            "로 알려 주세요."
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

    fn member(status: &str, day: Option<&str>) -> Viewer {
        Viewer::Member(Membership {
            status: status.to_owned(),
            next_billing_date: day.map(str::to_owned),
        })
    }

    #[test]
    fn the_panel_offers_one_next_step_for_each_viewer() {
        let shown = |viewer: &Viewer, price, returned| panel(viewer, price, returned).into_string();
        let signed_out = shown(&Viewer::SignedOut, Some(3900), false);
        // Signing in leads on to the payment window, not back to this page.
        assert!(signed_out.contains("월 3,900원"));
        assert!(signed_out.contains(r#"href="/login?next=%2Fapi%2Fplus%2Fcheckout""#));
        let free = shown(&Viewer::Free, Some(3900), false);
        assert!(free.contains(r#"href="/api/plus/checkout""#));
        // Back from the payment window: no second way to pay.
        let waiting = shown(&Viewer::Free, Some(3900), true);
        assert!(
            waiting.contains("결제를 확인하고 있어요") && !waiting.contains("/api/plus/checkout")
        );
        assert!(waiting.contains("data-plus-waiting"));
        // The way out once the checks run out starts hidden.
        assert_eq!(waiting.matches("hidden data-plus-late").count(), 2);
        assert!(waiting.contains(r#"href="/plus" hidden data-plus-late"#));
        // Back without a session: sign in to the account that paid.
        let back = shown(&Viewer::SignedOut, Some(3900), true);
        assert!(back.contains("/login?next=%2Fplus%3Fpaid%3D1") && !back.contains("월 3,900원"));
        // Not configured: nothing to pay with.
        let closed = shown(&Viewer::Free, None, false);
        assert!(closed.contains("곧 시작합니다") && !closed.contains("/api/plus/checkout"));
        let active = shown(&member("active", Some("2027-01-17")), Some(3900), true);
        assert!(active.contains("Plus 이용 중") && active.contains("다음 결제일은 2027-01-17"));
        assert!(active.contains("결제가 확인됐어요") && active.contains("data-plus-back"));
        // Only right after paying: a later visit has nowhere to go back to.
        assert!(!shown(&member("active", None), Some(3900), false).contains("data-plus-back"));
        assert!(active.contains(r#"href="https://www.groble.im/account/purchases""#));
        assert!(!active.contains("/api/plus/checkout"));
        let leaving = shown(&member("cancel_requested", Some("2027-01-17")), None, false);
        assert!(leaving.contains("해지 예정") && leaving.contains("2027-01-17까지"));
        assert!(shown(&member("past_due", None), Some(3900), false).contains("결제 확인 필요"));
    }

    #[test]
    fn the_step_is_offered_again_under_the_comparison_only_to_those_who_can_pay() {
        let shown = |viewer: &Viewer, price, returned| again(viewer, price, returned).into_string();
        let signed_out = shown(&Viewer::SignedOut, Some(3900), false);
        assert!(signed_out.contains("월 3,900원") && signed_out.contains("로그인하고 구독하기"));
        assert!(shown(&Viewer::Free, Some(3900), false).contains(r#"href="/api/plus/checkout""#));
        for quiet in [
            shown(&Viewer::Free, Some(3900), true),
            shown(&Viewer::SignedOut, Some(3900), true),
            shown(&Viewer::Free, None, false),
            shown(&member("active", None), Some(3900), false),
        ] {
            assert_eq!(quiet, "");
        }
    }
}
