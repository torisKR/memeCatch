//! MemeCatch Plus, paid through Groble's recurring payment
//! (docs/monetization/groble-plus.md).
//!
//! | id | request |
//! |---|---|
//! | `plus-checkout` | `GET /api/plus/checkout`: a signed-in user's way to Groble's payment window |
//! | `plus-status` | `GET /api/plus/status`: whether the caller has Plus |
//! | `groble-webhook` | `POST /api/webhooks/groble`: Groble's signed events |
//!
//! Only an event whose signature verifies starts or ends Plus. The buyer
//! coming back from the payment window proves nothing, and neither does the
//! `mc_plus` cookie: it only tells `ui/page.js` not to load ads.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use super::Routes;
use crate::AppState;
use crate::auth::resolve_session;
use crate::db::{DbIdentity, IdentityOptions};

/// Groble signs "{timestamp}.{body}" and asks for a five-minute window.
const SIGNATURE_WINDOW_SECS: u64 = 300;
/// Groble's events are a few kilobytes.
const MAX_BODY_BYTES: usize = 256 * 1024;
/// Days of Plus past the next billing date. Groble retries a failed renewal
/// for two days and waits seven more before it ends the subscription, and
/// says so with `subscription.terminated`; this is where Plus ends when
/// that event never arrives.
const GRACE_DAYS: i32 = 10;
/// How long a browser keeps the `mc_plus` hint before asking again.
const HINT_COOKIE_SECS: u32 = 7 * 24 * 3600;
const REF_VERSION: &str = "v1";
const NO_STORE: &str = "private, no-store";
const HINT_COOKIE: &str = "mc_plus";

/// Where a signed-in user without Plus starts paying.
pub(crate) const CHECKOUT_PATH: &str = "/api/plus/checkout";
/// The same for a visitor: signing in leads on to the payment window.
pub(crate) const SIGN_IN_TO_CHECKOUT: &str = "/login?next=%2Fapi%2Fplus%2Fcheckout";

pub fn router(state: &AppState) -> Router<AppState> {
    Routes::new(state)
        .add("plus-checkout", CHECKOUT_PATH, get(checkout))
        .add("plus-status", "/api/plus/status", get(status))
        .add("groble-webhook", "/api/webhooks/groble", post(webhook))
        .build()
}

fn mac(secret: &str) -> Hmac<Sha256> {
    Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts a key of any length")
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn ref_tag(secret: &str, user_hex: &str, nonce: &str) -> String {
    let mut mac = mac(secret);
    mac.update(format!("groble-plus-ref:{REF_VERSION}:{user_hex}:{nonce}").as_bytes());
    hex::encode(&mac.finalize().into_bytes()[..16])
}

/// The `?ref=` of one checkout: the user's id, a nonce so that every
/// checkout starts a subscription of its own, and a tag only this server can
/// make. The buyer can read and change the address, so an event's reference
/// names a user only when its tag verifies (`user_of_ref`). 77 characters of
/// `[a-z0-9.]`: inside Groble's `^[A-Za-z0-9\-_.:=~]{1,128}$`.
pub(crate) fn checkout_ref(secret: &str, user_id: &str, nonce: u32) -> Option<String> {
    let user_hex: String = user_id
        .chars()
        .filter(|c| *c != '-')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if !is_lower_hex(&user_hex, 32) {
        return None;
    }
    let nonce = format!("{nonce:08x}");
    let tag = ref_tag(secret, &user_hex, &nonce);
    Some(format!("{REF_VERSION}.{user_hex}.{nonce}.{tag}"))
}

/// The user id (a UUID) a reference of `checkout_ref` names.
fn user_of_ref(secret: &str, reference: &str) -> Option<String> {
    let mut parts = reference.split('.');
    let (version, user_hex, nonce, tag) =
        (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some()
        || version != REF_VERSION
        || !is_lower_hex(user_hex, 32)
        || !is_lower_hex(nonce, 8)
        || !is_lower_hex(tag, 32)
    {
        return None;
    }
    let expected = ref_tag(secret, user_hex, nonce);
    if expected.as_bytes().ct_eq(tag.as_bytes()).unwrap_u8() != 1 {
        return None;
    }
    Some(format!(
        "{}-{}-{}-{}-{}",
        &user_hex[..8],
        &user_hex[8..12],
        &user_hex[12..16],
        &user_hex[16..20],
        &user_hex[20..]
    ))
}

/// `HEX(HMAC-SHA256(secret, "{timestamp}.{raw_body}"))`, compared in
/// constant time.
fn signed_by(secret: &str, timestamp: &str, body: &[u8], signature: &str) -> bool {
    let Ok(signature) = hex::decode(signature.trim()) else {
        return false;
    };
    let mut mac = mac(secret);
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&signature).is_ok()
}

/// Whether Groble sent this body within the window. While a secret is being
/// replaced Groble also signs with the previous one, so the secret this
/// server holds matches one of the two headers.
fn authentic(secret: &str, headers: &HeaderMap, body: &[u8], now_secs: u64) -> bool {
    let header = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let Some(timestamp) = header("x-groble-timestamp") else {
        return false;
    };
    let Ok(sent) = timestamp.parse::<u64>() else {
        return false;
    };
    if now_secs.abs_diff(sent) > SIGNATURE_WINDOW_SECS {
        return false;
    }
    ["x-groble-signature", "x-groble-signature-previous"]
        .into_iter()
        .filter_map(header)
        .any(|signature| signed_by(secret, timestamp, body, signature))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// What this server reads of an event. Unknown keys are ignored, as Groble
/// asks: it adds fields without notice.
#[derive(Debug, PartialEq)]
struct Event {
    key: String,
    id: Option<String>,
    kind: String,
    occurred_at: String,
    product_id: Option<String>,
    merchant_uid: Option<String>,
    seller_reference: Option<String>,
    round: Option<i32>,
    next_billing_date: Option<String>,
    cycle_months: i32,
    /// When the buyer's access ends: `serviceEndsAt` of a seller's
    /// cancellation, `termination.terminatedAt` of the end.
    ends_at: Option<String>,
    /// What is stored: the order and the subscription, nothing of the buyer.
    audit: Value,
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty() && text.len() <= 200)
        .map(str::to_owned)
}

fn instant(value: &Value) -> Option<String> {
    text(value).filter(|at| OffsetDateTime::parse(at, &Rfc3339).is_ok())
}

/// `YYYY-MM-DD` of a real day.
fn day(value: &Value) -> Option<String> {
    text(value).filter(|date| {
        date.len() == 10
            && OffsetDateTime::parse(&format!("{date}T00:00:00+09:00"), &Rfc3339).is_ok()
    })
}

impl Event {
    fn parse(body: &[u8], idempotency_key: Option<&str>) -> Option<Self> {
        let event: Value = serde_json::from_slice(body).ok()?;
        let object = &event["data"]["object"];
        let subscription = &object["subscription"];
        let id = text(&event["id"]);
        let key = idempotency_key
            .map(str::trim)
            .filter(|key| !key.is_empty() && key.len() <= 200)
            .map(str::to_owned)
            .or_else(|| id.clone())?;
        let kind = text(&event["type"])?;
        Some(Self {
            key,
            id,
            occurred_at: instant(&event["occurredAt"])?,
            product_id: text(&object["content"]["id"]).or_else(|| {
                // A string in Groble's reference; a number must not make a
                // paid event look like another product's.
                object["content"]["id"].as_i64().map(|id| id.to_string())
            }),
            merchant_uid: text(&object["merchantUid"]),
            seller_reference: text(&object["sellerReference"]),
            round: subscription["currentRound"]
                .as_i64()
                .and_then(|round| i32::try_from(round).ok())
                .filter(|round| *round > 0),
            next_billing_date: day(&subscription["nextBillingDate"]),
            cycle_months: subscription["billingCycleMonths"]
                .as_i64()
                .and_then(|months| i32::try_from(months).ok())
                .filter(|months| (1..=12).contains(months))
                .unwrap_or(1),
            ends_at: instant(&object["termination"]["terminatedAt"])
                .or_else(|| instant(&object["serviceEndsAt"])),
            audit: json!({
                "type": kind,
                "merchantUid": object["merchantUid"],
                "contentId": object["content"]["id"],
                "contentTitle": object["content"]["title"],
                "finalAmount": object["pricing"]["finalAmount"],
                "subscription": subscription,
                "termination": object["termination"],
                "refund": {
                    "amount": object["refund"]["amount"],
                    "partialRefund": object["refund"]["partialRefund"],
                    "cancelledBy": object["refund"]["cancelledBy"],
                    "refundedAt": object["refund"]["refundedAt"],
                },
                "cancelledBy": object["cancelledBy"],
                "cancellationSource": object["cancellationSource"],
            }),
            kind,
        })
    }
}

/// One row for each event. The idempotency key is a header, outside the
/// signature, so the event's own id (inside it) is checked as well.
const EVENT_SQL: &str = "insert into public.groble_webhook_events \
       (idempotency_key, event_id, event_type, occurred_at, merchant_uid, seller_reference, user_id, payload) \
     select $1::text, $2::text, $3::text, $4::timestamptz, $5::text, $6::text, $7::uuid, $8::jsonb \
      where not exists (select 1 from public.groble_webhook_events where event_id = $2::text) \
     on conflict (idempotency_key) do nothing";

/// A paid round, the first or a renewal. Events can arrive out of order, so
/// an older one never overwrites what a newer one said, and at the same
/// instant the cancellation or the end stands (they compare with `<=`).
/// A payment later than the end is a new subscription on the same payment
/// link, and starts Plus again.
const COMPLETED_SQL: &str = "insert into public.groble_subscriptions as s \
       (seller_reference, user_id, status, current_round, next_billing_date, access_until, last_merchant_uid, last_event_at) \
     select $1::text, $2::uuid, 'active', $3::int, d.next, \
            ((d.next + 1)::timestamp at time zone 'Asia/Seoul') + make_interval(days => $8::int), \
            $5::text, $6::timestamptz \
       from (select coalesce($4::date, (($6::timestamptz at time zone 'Asia/Seoul') + make_interval(months => $7::int))::date) as next) d \
     on conflict (seller_reference) do update set \
       status = 'active', current_round = excluded.current_round, next_billing_date = excluded.next_billing_date, \
       access_until = excluded.access_until, last_merchant_uid = excluded.last_merchant_uid, \
       last_event_at = excluded.last_event_at, updated_at = now() \
     where s.user_id = excluded.user_id and s.last_event_at < excluded.last_event_at";

const FAILED_SQL: &str = "update public.groble_subscriptions \
        set status = 'past_due', last_event_at = $2::timestamptz, updated_at = now() \
      where seller_reference = $1 and user_id = $3::uuid \
        and status in ('active', 'past_due') and last_event_at <= $2::timestamptz";

const CANCEL_REQUESTED_SQL: &str = "update public.groble_subscriptions \
        set status = 'cancel_requested', access_until = coalesce($4::timestamptz, access_until), \
            last_event_at = $2::timestamptz, updated_at = now() \
      where seller_reference = $1 and user_id = $3::uuid \
        and status <> 'terminated' and last_event_at <= $2::timestamptz";

const TERMINATED_SQL: &str = "insert into public.groble_subscriptions as s \
       (seller_reference, user_id, status, access_until, last_merchant_uid, last_event_at) \
     values ($1::text, $2::uuid, 'terminated', $3::timestamptz, $4::text, $5::timestamptz) \
     on conflict (seller_reference) do update set \
       status = 'terminated', access_until = least(s.access_until, excluded.access_until), \
       last_event_at = excluded.last_event_at, updated_at = now() \
     where s.user_id = excluded.user_id and s.last_event_at <= excluded.last_event_at";

/// Stores the event and applies it, in one transaction. The answer names
/// what happened, for Groble's delivery log.
async fn record(
    state: &AppState,
    event: Event,
    user_id: Option<String>,
) -> Result<&'static str, sqlx::Error> {
    state
        .db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    let user_id = match (user_id, &event.seller_reference) {
                        // A reference can outlive its account.
                        (Some(id), _) => {
                            sqlx::query_scalar::<_, String>(
                                "select id::text from public.profiles where id = $1::uuid",
                            )
                            .bind(id)
                            .fetch_optional(&mut *tx)
                            .await?
                        }
                        // Tagged with a secret this server no longer holds:
                        // the subscription it started remembers whose it is.
                        (None, Some(reference)) => {
                            sqlx::query_scalar::<_, String>(
                                "select user_id::text from public.groble_subscriptions \
                                  where seller_reference = $1",
                            )
                            .bind(reference)
                            .fetch_optional(&mut *tx)
                            .await?
                        }
                        (None, None) => None,
                    };
                    let stored = sqlx::query(EVENT_SQL)
                        .bind(&event.key)
                        .bind(&event.id)
                        .bind(&event.kind)
                        .bind(&event.occurred_at)
                        .bind(&event.merchant_uid)
                        .bind(&event.seller_reference)
                        .bind(&user_id)
                        .bind(event.audit.to_string())
                        .execute(&mut *tx)
                        .await?
                        .rows_affected();
                    if stored == 0 {
                        return Ok("duplicate");
                    }
                    let (Some(user_id), Some(reference)) = (user_id, &event.seller_reference)
                    else {
                        tracing::warn!(
                            kind = %event.kind,
                            merchant_uid = ?event.merchant_uid,
                            "groble event names no user of this site"
                        );
                        return Ok("unmatched");
                    };
                    let query = match event.kind.as_str() {
                        "subscription_payment.completed" => sqlx::query(COMPLETED_SQL)
                            .bind(reference)
                            .bind(&user_id)
                            .bind(event.round)
                            .bind(&event.next_billing_date)
                            .bind(&event.merchant_uid)
                            .bind(&event.occurred_at)
                            .bind(event.cycle_months)
                            .bind(GRACE_DAYS),
                        "subscription_payment.failed" => sqlx::query(FAILED_SQL)
                            .bind(reference)
                            .bind(&event.occurred_at)
                            .bind(&user_id),
                        "subscription.cancel_requested" => sqlx::query(CANCEL_REQUESTED_SQL)
                            .bind(reference)
                            .bind(&event.occurred_at)
                            .bind(&user_id)
                            .bind(&event.ends_at),
                        "subscription.terminated" => sqlx::query(TERMINATED_SQL)
                            .bind(reference)
                            .bind(&user_id)
                            .bind(event.ends_at.as_ref().unwrap_or(&event.occurred_at))
                            .bind(&event.merchant_uid)
                            .bind(&event.occurred_at),
                        // A refunded round does not end the subscription
                        // (Groble: `subscription.terminated` does).
                        _ => return Ok("recorded"),
                    };
                    let changed = query.execute(&mut *tx).await?.rows_affected();
                    if changed > 0 {
                        return Ok("applied");
                    }
                    // Ahead of the payment it belongs to: nothing is kept,
                    // and Groble sends it again after the 5xx.
                    let known: bool = sqlx::query_scalar(
                        "select exists(select 1 from public.groble_subscriptions \
                                        where seller_reference = $1)",
                    )
                    .bind(reference)
                    .fetch_one(&mut *tx)
                    .await?;
                    if known {
                        Ok("stale")
                    } else {
                        Err(sqlx::Error::RowNotFound)
                    }
                })
            },
        )
        .await
}

fn plain(status: StatusCode, body: &'static str) -> Response {
    (
        status,
        [
            (CONTENT_TYPE, "text/plain; charset=utf-8"),
            (CACHE_CONTROL, NO_STORE),
        ],
        body,
    )
        .into_response()
}

/// Groble retries 5xx and gives up on 4xx, so only a body this server could
/// never accept is answered 4xx.
async fn webhook(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let groble = &state.config.groble;
    let (Some(secret), Some(product_id)) = (&groble.webhook_secret, &groble.product_id) else {
        return plain(StatusCode::SERVICE_UNAVAILABLE, "not_configured");
    };
    if body.len() > MAX_BODY_BYTES || !authentic(secret.expose(), &headers, &body, now_secs()) {
        // Anyone can send an unsigned body, so nothing it says is logged.
        tracing::warn!(bytes = body.len(), "groble webhook refused: signature");
        return plain(StatusCode::UNAUTHORIZED, "invalid_signature");
    }
    let key = headers
        .get("x-groble-idempotency-key")
        .and_then(|value| value.to_str().ok());
    let Some(event) = Event::parse(&body, key) else {
        tracing::warn!(bytes = body.len(), "groble webhook refused: payload");
        return plain(StatusCode::BAD_REQUEST, "invalid_payload");
    };
    // The store sells other products; their events are not kept here.
    if event.product_id.as_deref() != Some(product_id.as_str()) {
        tracing::info!(
            kind = %event.kind,
            product_id = ?event.product_id,
            "groble event ignored: another product"
        );
        return plain(StatusCode::OK, "ignored");
    }
    let kind = event.kind.clone();
    let user_id = event
        .seller_reference
        .as_deref()
        .and_then(|reference| user_of_ref(state.config.better_auth_secret.expose(), reference));
    match record(&state, event, user_id).await {
        Ok(outcome) => {
            tracing::info!(%kind, outcome, "groble event handled");
            plain(StatusCode::OK, outcome)
        }
        Err(error) => {
            tracing::error!(%kind, %error, "groble event was not stored");
            plain(StatusCode::INTERNAL_SERVER_ERROR, "store_failed")
        }
    }
}

/// A user's Plus, while it lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Membership {
    /// `active`, `past_due` or `cancel_requested`.
    pub status: String,
    /// `YYYY-MM-DD`: the next charge, or the last day after a cancellation.
    pub next_billing_date: Option<String>,
}

const MEMBERSHIP_SQL: &str = "select status, to_char(case when status = 'cancel_requested' \
              then least(next_billing_date, (access_until at time zone 'Asia/Seoul')::date) \
              else next_billing_date end, 'YYYY-MM-DD') \
       from public.groble_subscriptions \
      where user_id = $1::uuid and status <> 'terminated' and access_until > now() \
      order by access_until desc limit 1";

/// The Plus of `user_id`, read as the server: no user reads the table.
pub async fn membership(
    state: &AppState,
    user_id: &str,
) -> Result<Option<Membership>, sqlx::Error> {
    let user_id = user_id.to_owned();
    let row: Option<(String, Option<String>)> = state
        .db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query_as(MEMBERSHIP_SQL)
                        .bind(user_id)
                        .fetch_optional(tx)
                        .await
                })
            },
        )
        .await?;
    Ok(row.map(|(status, next_billing_date)| Membership {
        status,
        next_billing_date,
    }))
}

/// The server's entitlement decision for an already authenticated user.
/// A failed lookup is not proof that the account is free or paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entitlement {
    Free,
    Plus,
    Unavailable,
}

impl Entitlement {
    /// The reservation returns only the server-checked plan that admitted it.
    /// Unknown values indicate a mismatched database contract.
    pub(crate) fn from_reservation(value: &str) -> Option<Self> {
        match value {
            "free" => Some(Self::Free),
            "plus" => Some(Self::Plus),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }

    /// An unavailable lookup never removes the watermark.
    pub(crate) fn watermark_required(self) -> bool {
        self != Self::Plus
    }
}

/// `Set-Cookie` for the hint `ui/page.js` reads, or its removal.
pub fn hint_cookie(state: &AppState, member: bool) -> HeaderValue {
    let secure = if state.config.use_secure_cookies {
        "; Secure"
    } else {
        ""
    };
    let (value, max_age) = if member {
        ("1", HINT_COOKIE_SECS)
    } else {
        ("", 0)
    };
    HeaderValue::from_str(&format!(
        "{HINT_COOKIE}={value}; Path=/; Max-Age={max_age}; SameSite=Lax{secure}"
    ))
    .expect("an ASCII cookie")
}

/// Brings the browser's hint in line with the Plus of `user_id` on a
/// response that goes out anyway (`get-session`, once a page). A visitor
/// without a session costs no query, and a failed one leaves the hint alone.
pub async fn refresh_hint(
    state: &AppState,
    cookies: Option<&str>,
    user_id: Option<&str>,
    response: &mut Response,
) {
    let hinted = cookies
        .and_then(|header| crate::auth::cookie_value(header, HINT_COOKIE))
        .is_some_and(|value| value == "1");
    let member = match user_id {
        Some(user_id) => match membership(state, user_id).await {
            Ok(member) => member.is_some(),
            Err(error) => {
                tracing::warn!(%error, "plus status could not be read");
                return;
            }
        },
        None => false,
    };
    // The current page needs the result even when the cookie did not change.
    response.headers_mut().insert(
        "x-memecatch-plan",
        HeaderValue::from_static(if member { "plus" } else { "free" }),
    );
    if member != hinted {
        response
            .headers_mut()
            .append(SET_COOKIE, hint_cookie(state, member));
    }
}

async fn status(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Ok(user) = resolve_session(&state, &headers).await else {
        return plain(StatusCode::SERVICE_UNAVAILABLE, "auth_unavailable");
    };
    let member = match &user {
        Some(user) => match membership(&state, &user.id).await {
            Ok(member) => member,
            Err(error) => {
                tracing::warn!(%error, "plus status could not be read");
                return plain(StatusCode::SERVICE_UNAVAILABLE, "plus_unavailable");
            }
        },
        None => None,
    };
    let body = match &member {
        Some(member) => json!({
            "plus": true,
            "status": member.status,
            "nextBillingDate": member.next_billing_date,
        }),
        None => json!({ "plus": false }),
    };
    let mut response = (
        StatusCode::OK,
        [
            (CONTENT_TYPE, "application/json"),
            (CACHE_CONTROL, NO_STORE),
        ],
        body.to_string(),
    )
        .into_response();
    response
        .headers_mut()
        .insert(SET_COOKIE, hint_cookie(&state, member.is_some()));
    response
}

fn see_other(location: &str) -> Response {
    let Ok(location) = HeaderValue::from_str(location) else {
        return plain(StatusCode::INTERNAL_SERVER_ERROR, "invalid_location");
    };
    let mut response = plain(StatusCode::SEE_OTHER, "");
    response.headers_mut().insert(LOCATION, location);
    response
}

/// Sends a signed-in user who has no Plus to the payment window, with the
/// reference that ties the payment to the account.
async fn checkout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(payment_url) = state.config.groble.checkout_url() else {
        return see_other("/plus");
    };
    let Ok(user) = resolve_session(&state, &headers).await else {
        return plain(StatusCode::SERVICE_UNAVAILABLE, "auth_unavailable");
    };
    let Some(user) = user else {
        return see_other(SIGN_IN_TO_CHECKOUT);
    };
    match membership(&state, &user.id).await {
        Ok(None) => {}
        Ok(Some(_)) => return see_other("/plus"),
        Err(error) => {
            tracing::warn!(%error, "plus status could not be read");
            return plain(StatusCode::SERVICE_UNAVAILABLE, "plus_unavailable");
        }
    }
    let secret = state.config.better_auth_secret.expose();
    let Some(reference) = checkout_ref(secret, &user.id, rand::random()) else {
        return plain(StatusCode::INTERNAL_SERVER_ERROR, "invalid_user");
    };
    let separator = if payment_url.contains('?') { '&' } else { '?' };
    see_other(&format!("{payment_url}{separator}ref={reference}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const USER: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

    #[test]
    fn entitlement_keeps_unavailable_distinct_and_the_watermark_fail_closed() {
        for (value, entitlement, marked) in [
            ("free", Entitlement::Free, true),
            ("plus", Entitlement::Plus, false),
            ("unavailable", Entitlement::Unavailable, true),
        ] {
            assert_eq!(Entitlement::from_reservation(value), Some(entitlement));
            assert_eq!(entitlement.watermark_required(), marked);
        }
        assert_eq!(Entitlement::from_reservation("unknown"), None);
    }

    #[test]
    fn a_reference_names_its_user_only_with_this_servers_tag() {
        let reference = checkout_ref("secret", USER, 7).expect("a reference");
        assert_eq!(reference.len(), 77);
        assert!(
            reference
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
        );
        assert_eq!(user_of_ref("secret", &reference).as_deref(), Some(USER));
        assert_eq!(user_of_ref("another secret", &reference), None);
        // Another user's id under the same tag.
        let forged = reference.replacen("0f8fad5b", "1f8fad5b", 1);
        assert_eq!(user_of_ref("secret", &forged), None);
        assert_eq!(user_of_ref("secret", "v1.x.y.z"), None);
        assert_eq!(user_of_ref("secret", ""), None);
        // Two checkouts of one user are two subscriptions.
        assert_ne!(checkout_ref("secret", USER, 8), Some(reference));
        assert_eq!(checkout_ref("secret", "not-a-uuid", 1), None);
    }

    fn headers(entries: &[(&'static str, &str)]) -> HeaderMap {
        entries
            .iter()
            .map(|(name, value)| {
                (
                    axum::http::HeaderName::from_static(name),
                    HeaderValue::from_str(value).unwrap(),
                )
            })
            .collect()
    }

    // printf '%s' '1767000000.{"id":"evt_1"}' | openssl dgst -sha256 -hmac whsec_test
    const SIGNATURE: &str = "e1752a3f459d2c2205f9139bcdd980f6487332eb945453ad0536e193ac558979";
    const BODY: &[u8] = br#"{"id":"evt_1"}"#;
    const SENT: u64 = 1_767_000_000;

    #[test]
    fn the_signature_is_of_the_timestamp_and_the_raw_body_within_five_minutes() {
        let signed = headers(&[
            ("x-groble-timestamp", "1767000000"),
            ("x-groble-signature", SIGNATURE),
        ]);
        assert!(authentic("whsec_test", &signed, BODY, SENT));
        assert!(authentic("whsec_test", &signed, BODY, SENT + 300));
        assert!(authentic("whsec_test", &signed, BODY, SENT - 300));
        assert!(!authentic("whsec_test", &signed, BODY, SENT + 301));
        assert!(!authentic("whsec_other", &signed, BODY, SENT));
        assert!(!authentic(
            "whsec_test",
            &signed,
            br#"{"id":"evt_2"}"#,
            SENT
        ));
        // The secret this server holds is the previous one during a rotation.
        let rotating = headers(&[
            ("x-groble-timestamp", "1767000000"),
            ("x-groble-signature", "00"),
            ("x-groble-signature-previous", SIGNATURE),
        ]);
        assert!(authentic("whsec_test", &rotating, BODY, SENT));
        let unsigned = headers(&[("x-groble-timestamp", "1767000000")]);
        assert!(!authentic("whsec_test", &unsigned, BODY, SENT));
        let undated = headers(&[("x-groble-signature", SIGNATURE)]);
        assert!(!authentic("whsec_test", &undated, BODY, SENT));
    }

    #[test]
    fn an_event_keeps_the_order_and_drops_the_buyer() {
        let body = r#"{"id":"evt_9","type":"subscription_payment.completed","version":"2026-04-30",
            "occurredAt":"2026-12-17T10:00:00+09:00","data":{"object":{"merchantUid":"m_1","sellerReference":"v1.a.b.c",
            "buyer":{"type":"GUEST","displayName":"홍길동","email":"a@b.c","phoneNumber":"01012345678"},
            "content":{"id":"abc123","title":"MemeCatch Plus","paymentType":"SUBSCRIPTION"},
            "pricing":{"currency":"KRW","finalAmount":3900},
            "subscription":{"billingReason":"INITIAL","currentRound":1,"nextBillingDate":"2027-01-17","status":"ACTIVE","billingCycleMonths":1},
            "futureField":{"x":1}}}}"#
            .as_bytes();
        let event = Event::parse(body, Some("idem_1")).expect("an event");
        assert_eq!(event.key, "idem_1");
        assert_eq!(event.kind, "subscription_payment.completed");
        assert_eq!(event.product_id.as_deref(), Some("abc123"));
        assert_eq!(event.round, Some(1));
        assert_eq!(event.next_billing_date.as_deref(), Some("2027-01-17"));
        assert_eq!(event.cycle_months, 1);
        let stored = event.audit.to_string();
        assert!(stored.contains("3900"));
        for private in ["홍길동", "a@b.c", "01012345678"] {
            assert!(!stored.contains(private), "{private}");
        }
        // Without the header the event's own id is the key.
        assert_eq!(Event::parse(body, None).expect("an event").key, "evt_9");
        // No time, no event; a day that does not exist is no day.
        assert_eq!(
            Event::parse(br#"{"id":"e","type":"t","data":{}}"#, None),
            None
        );
        assert_eq!(day(&json!("2027-02-31")), None);
        assert_eq!(Event::parse(b"not json", Some("k")), None);
    }
}
