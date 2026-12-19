//! MemeCatch Plus end to end (`routes/plus.rs`, `pages/plus.rs`): the
//! checkout's reference, Groble's signed events and what they grant.
//! Needs the test database: `export DATABASE_URL="$(scripts/test-db.sh up)"`.

mod common;

use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use common::session::{AUTH_TABLES, PLAIN, create_session, create_user, signed_cookie};
use common::{client, config, database_url, spawn_router};
use hmac::{Hmac, KeyInit, Mac};
use http_body_util::BodyExt;
use memecatch_server::db::{DbIdentity, IdentityOptions};
use memecatch_server::{AppState, build_app};
use sha2::Sha256;

const SECRET: &str = "whsec_test_only";
const PRODUCT: &str = "plusTest1";
const PAYMENT_URL: &str = "https://www.groble.im/payment/plusTest1";

struct Got {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Got {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|v| v.to_str().unwrap())
    }
}

async fn send(request: Request<Body>) -> Got {
    let (parts, body) = client().request(request).await.unwrap().into_parts();
    Got {
        status: parts.status,
        headers: parts.headers,
        body: String::from_utf8(body.collect().await.unwrap().to_bytes().to_vec()).unwrap(),
    }
}

/// The `mc_plus` line get-session sets for a browser that sent `cookie`.
async fn hint(app: SocketAddr, cookie: &str) -> Option<String> {
    let reply = get(app, "/api/auth/get-session", cookie).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply
        .headers
        .get_all("set-cookie")
        .iter()
        .map(|line| line.to_str().unwrap().to_owned())
        .find(|line| line.starts_with("mc_plus="))
}

async fn get(app: SocketAddr, path: &str, cookie: &str) -> Got {
    let request = Request::builder()
        .uri(format!("http://{app}{path}"))
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    send(request).await
}

/// One event as Groble posts it: signed over "{timestamp}.{body}".
async fn event(app: SocketAddr, secret: &str, key: &str, body: &str) -> Got {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .to_string();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{timestamp}.{body}").as_bytes());
    let request = Request::builder()
        .method("POST")
        .uri(format!("http://{app}/api/webhooks/groble"))
        .header("content-type", "application/json")
        .header("x-groble-timestamp", timestamp)
        .header(
            "x-groble-signature",
            hex::encode(mac.finalize().into_bytes()),
        )
        .header("x-groble-idempotency-key", key)
        .body(Body::from(body.to_owned()))
        .unwrap();
    send(request).await
}

fn payload(id: &str, kind: &str, at: &str, product: &str, reference: &str, rest: &str) -> String {
    format!(
        r#"{{"id":"{id}","type":"{kind}","version":"2026-04-30","occurredAt":"{at}","data":{{"object":{{
            "merchantUid":"m_{kind}","sellerReference":"{reference}",
            "buyer":{{"type":"GUEST","displayName":"구매자","email":"buyer@example.com","phoneNumber":"01000000000"}},
            "content":{{"id":"{product}","title":"MemeCatch Plus","type":"SERVICE","paymentType":"SUBSCRIPTION"}},
            "pricing":{{"currency":"KRW","finalAmount":3900}}{rest}}}}}}}"#
    )
}

fn plus_config(auth_secret: &str) -> memecatch_server::config::Config {
    config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", "https://memes.example"),
            ("NODE_ENV", "development"),
            ("BETTER_AUTH_SECRET", auth_secret),
            ("GROBLE_WEBHOOK_SECRET", SECRET),
            ("GROBLE_PLUS_PRODUCT_ID", PRODUCT),
            ("GROBLE_PLUS_PAYMENT_URL", PAYMENT_URL),
            ("GROBLE_PLUS_PRICE_KRW", "3900"),
        ],
    )
}

#[tokio::test]
async fn only_a_signed_event_of_the_plus_product_starts_and_ends_plus() {
    let state = AppState::new(plus_config("test-only-auth-secret")).expect("app state");
    let db = state.db.clone();
    let pool = db.pool().clone();
    sqlx::raw_sql(sqlx::AssertSqlSafe(AUTH_TABLES))
        .execute(&pool)
        .await
        .expect("auth tables");
    let user = create_user(&pool).await;
    let other = create_user(&pool).await;
    let token = create_session(&pool, &user, 3_600.0).await;
    let cookie = signed_cookie(PLAIN, &token, "test-only-auth-secret");
    let app = spawn_router(build_app(state)).await;
    // The test database keeps its rows: every run has keys and ids of its own.
    let key = |name: &str| format!("{name}-{}", user.id);
    let plus = |app: SocketAddr| {
        let cookie = cookie.clone();
        async move { get(app, "/api/plus/status", &cookie).await.body }
    };

    // The checkout: sign in first (which leads back here), then Groble's
    // window with this user's reference.
    let signed_out = get(app, "/api/plus/checkout", "").await;
    assert_eq!(signed_out.status, StatusCode::SEE_OTHER);
    assert_eq!(
        signed_out.header("location"),
        Some("/login?next=%2Fapi%2Fplus%2Fcheckout")
    );
    let checkout = get(app, "/api/plus/checkout", &cookie).await;
    assert_eq!(checkout.status, StatusCode::SEE_OTHER);
    let location = checkout.header("location").expect("a location").to_owned();
    let reference = location
        .strip_prefix(&format!("{PAYMENT_URL}?ref="))
        .unwrap_or_else(|| panic!("{location}"))
        .to_owned();
    assert!(
        reference.starts_with("v1.") && reference.len() == 77,
        "{reference}"
    );

    let free = get(app, "/api/plus/status", &cookie).await;
    assert_eq!(free.body, r#"{"plus":false}"#);
    assert_eq!(free.header("cache-control"), Some("private, no-store"));
    let offer = get(app, "/plus", &cookie).await;
    assert_eq!(offer.status, StatusCode::OK);
    assert!(
        offer.body.contains("월 3,900원") && offer.body.contains(r#"href="/api/plus/checkout""#)
    );
    assert_eq!(offer.header("cache-control"), Some("private, no-store"));

    let round = |n: u8, next: &str| {
        format!(
            r#","subscription":{{"billingReason":"{}","currentRound":{n},"nextBillingDate":"{next}","status":"ACTIVE","billingCycleMonths":1}}"#,
            if n == 1 { "INITIAL" } else { "RENEWAL" }
        )
    };
    let completed = "subscription_payment.completed";
    let paid = payload(
        &key("evt-paid"),
        completed,
        "2026-12-17T10:00:00+09:00",
        PRODUCT,
        &reference,
        &round(1, "2099-01-17"),
    );

    // Not Groble's signature, another product, a reference nobody signed.
    let forged = event(app, "whsec_guess", &key("k-forged"), &paid).await;
    assert_eq!(forged.status, StatusCode::UNAUTHORIZED);
    let elsewhere = payload(
        &key("evt-else"),
        completed,
        "2026-12-17T10:00:00+09:00",
        "anotherProduct",
        &reference,
        &round(1, "2099-01-17"),
    );
    assert_eq!(
        event(app, SECRET, &key("k-else"), &elsewhere).await.body,
        "ignored"
    );
    let stolen = format!("v1.{}.{}", other.id.replace('-', ""), &reference[36..]);
    let misdirected = payload(
        &key("evt-stolen"),
        completed,
        "2026-12-17T10:00:00+09:00",
        PRODUCT,
        &stolen,
        &round(1, "2099-01-17"),
    );
    assert_eq!(
        event(app, SECRET, &key("k-stolen"), &misdirected)
            .await
            .body,
        "unmatched"
    );
    assert_eq!(plus(app).await, r#"{"plus":false}"#);

    // get-session leaves a browser without Plus alone.
    assert_eq!(hint(app, &cookie).await, None);
    assert_eq!(
        get(app, "/api/auth/get-session", &cookie)
            .await
            .header("x-memecatch-plan"),
        Some("free")
    );

    // A cancellation that overtakes its payment is not kept: Groble sends it again.
    let leaving = payload(
        &key("evt-cancel"),
        "subscription.cancel_requested",
        "2026-12-20T10:00:00+09:00",
        PRODUCT,
        &reference,
        r#","subscription":{"status":"CANCELLED","currentRound":2,"nextBillingDate":"2099-02-17"}"#,
    );
    let early = event(app, SECRET, &key("k-cancel"), &leaving).await;
    assert_eq!(early.status, StatusCode::INTERNAL_SERVER_ERROR);

    // The payment, once however often it is sent and whatever key it is sent with.
    let applied = event(app, SECRET, &key("k-paid"), &paid).await;
    assert_eq!(
        (applied.status, applied.body.as_str()),
        (StatusCode::OK, "applied")
    );
    assert_eq!(
        event(app, SECRET, &key("k-paid"), &paid).await.body,
        "duplicate"
    );
    assert_eq!(
        event(app, SECRET, &key("k-replay"), &paid).await.body,
        "duplicate"
    );
    let member = get(app, "/api/plus/status", &cookie).await;
    assert_eq!(
        member.body,
        r#"{"nextBillingDate":"2099-01-17","plus":true,"status":"active"}"#
    );
    assert!(
        member
            .header("set-cookie")
            .unwrap()
            .starts_with("mc_plus=1; Path=/; Max-Age=604800")
    );
    let mine = get(app, "/plus?paid=1", &cookie).await;
    assert!(
        mine.body.contains("Plus 이용 중") && !mine.body.contains(r#"href="/api/plus/checkout""#)
    );
    // Every page asks get-session: the hint comes with it, once.
    let set = hint(app, &cookie).await.expect("a hint");
    assert!(
        set.starts_with("mc_plus=1; Path=/; Max-Age=604800"),
        "{set}"
    );
    let hinted = format!("{cookie}; mc_plus=1");
    assert_eq!(hint(app, &hinted).await, None);
    assert_eq!(
        get(app, "/api/auth/get-session", &cookie)
            .await
            .header("x-memecatch-plan"),
        Some("plus")
    );
    // A member is not sent to pay again.
    assert_eq!(
        get(app, "/api/plus/checkout", &cookie)
            .await
            .header("location"),
        Some("/plus")
    );
    // Nothing of the buyer is stored.
    let buyer = user.id.clone();
    let stored: String = db
        .with_identity(&DbIdentity::service_role(), IdentityOptions::default(), |tx| {
            Box::pin(async move {
                sqlx::query_scalar(
                    "select string_agg(payload::text, ' ') from public.groble_webhook_events where user_id = $1::uuid",
                )
                .bind(buyer)
                .fetch_one(tx)
                .await
            })
        })
        .await
        .expect("stored events");
    assert!(
        stored.contains("3900")
            && !stored.contains("buyer@example.com")
            && !stored.contains("01000000000")
    );

    // A renewal after BETTER_AUTH_SECRET changed: the reference's tag no
    // longer verifies, and the subscription it started still names the user.
    let rotated = spawn_router(build_app(
        AppState::new(plus_config("another-auth-secret")).expect("app state"),
    ))
    .await;
    let renewed = payload(
        &key("evt-renewed"),
        completed,
        "2026-12-18T10:00:00+09:00",
        PRODUCT,
        &reference,
        &round(2, "2099-02-17"),
    );
    assert_eq!(
        event(rotated, SECRET, &key("k-renewed"), &renewed)
            .await
            .body,
        "applied"
    );
    assert_eq!(
        plus(app).await,
        r#"{"nextBillingDate":"2099-02-17","plus":true,"status":"active"}"#
    );
    // There, a reference without a subscription still names nobody.
    let unknown = payload(
        &key("evt-unknown"),
        completed,
        "2026-12-18T10:00:00+09:00",
        PRODUCT,
        &stolen,
        &round(1, "2099-01-17"),
    );
    assert_eq!(
        event(rotated, SECRET, &key("k-unknown"), &unknown)
            .await
            .body,
        "unmatched"
    );

    // The buyer cancels: Plus lasts until Groble says the subscription ended.
    assert_eq!(
        event(app, SECRET, &key("k-cancel"), &leaving).await.body,
        "applied"
    );
    assert!(plus(app).await.contains(r#""status":"cancel_requested""#));
    // An older payment that arrives late changes nothing.
    let late = payload(
        &key("evt-late"),
        completed,
        "2026-12-16T10:00:00+09:00",
        PRODUCT,
        &reference,
        &round(1, "2099-01-16"),
    );
    assert_eq!(
        event(app, SECRET, &key("k-late"), &late).await.body,
        "stale"
    );
    assert!(plus(app).await.contains(r#""status":"cancel_requested""#));

    let ended = payload(
        &key("evt-end"),
        "subscription.terminated",
        "2026-12-21T00:00:00+09:00",
        PRODUCT,
        &reference,
        r#","subscription":{"status":"CANCELLED","currentRound":2},"termination":{"reason":"PERIOD_END","terminatedAt":"2026-12-21T00:00:00+09:00"}"#,
    );
    assert_eq!(
        event(app, SECRET, &key("k-end"), &ended).await.body,
        "applied"
    );
    // A payment of the same instant does not undo the end.
    let tie = payload(
        &key("evt-tie"),
        completed,
        "2026-12-21T00:00:00+09:00",
        PRODUCT,
        &reference,
        &round(3, "2099-03-17"),
    );
    assert_eq!(event(app, SECRET, &key("k-tie"), &tie).await.body, "stale");
    let after = get(app, "/api/plus/status", &cookie).await;
    assert_eq!(after.body, r#"{"plus":false}"#);
    assert!(
        after
            .header("set-cookie")
            .unwrap()
            .starts_with("mc_plus=; Path=/; Max-Age=0")
    );
    // The hint goes with Plus, and with the session.
    let removed = hint(app, &hinted).await.expect("a removal");
    assert!(
        removed.starts_with("mc_plus=; Path=/; Max-Age=0"),
        "{removed}"
    );
    let signed_out = hint(app, "mc_plus=1").await.expect("a removal");
    assert!(
        signed_out.starts_with("mc_plus=; Path=/; Max-Age=0"),
        "{signed_out}"
    );
}

#[tokio::test]
async fn without_the_secret_the_webhook_asks_groble_to_retry_and_nothing_is_sold() {
    let state = AppState::new(config(
        common::UNUSED_DATABASE_URL,
        &[
            ("NEXT_PUBLIC_SITE_URL", "https://memes.example"),
            ("NODE_ENV", "development"),
            // Not Groble's address: the checkout would redirect anywhere.
            ("GROBLE_PLUS_PAYMENT_URL", "https://evil.example/pay"),
            ("GROBLE_PLUS_PRODUCT_ID", PRODUCT),
            ("GROBLE_PLUS_PRICE_KRW", "3900"),
        ],
    ))
    .expect("app state");
    assert_eq!(state.config.groble.payment_url, None);
    let app = spawn_router(build_app(state)).await;
    let reply = event(app, SECRET, "k-none", "{}").await;
    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    let checkout = get(app, "/api/plus/checkout", "").await;
    assert_eq!(checkout.header("location"), Some("/plus"));
    let page = get(app, "/plus", "").await;
    assert!(page.body.contains("곧 시작합니다") && !page.body.contains("/api/plus/checkout"));
}
