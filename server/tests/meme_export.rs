//! `GET /memes/{key}/export` (route id `meme-export`) end to end: the quota
//! of the migrations (Free 30 / Plus 60 an hour), the meme and its
//! translation as the user reads them, and the drawn card (D2-10, PLAN.md).
//! Needs the test database: `export DATABASE_URL="$(scripts/test-db.sh up)"`.

mod common;

use std::net::SocketAddr;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::session::{AUTH_TABLES, PLAIN, create_session, create_user, signed_cookie};
use common::{client, config, database_url, spawn_router};
use http_body_util::BodyExt;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use memecatch_server::og::Renderer;
use memecatch_server::og::export_card::{ExportCard, Format, Template};
use memecatch_server::{AppState, build_app};

const SHORT_ID: &str = "d2exp001";

async fn as_service(db: &Db, sql: String) {
    let done: Result<(), sqlx::Error> = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                        .execute(tx)
                        .await
                        .map(|_| ())
                })
            },
        )
        .await;
    done.expect("service sql");
}

struct Got {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

impl Got {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|v| v.to_str().unwrap())
    }
}

async fn get(app: SocketAddr, path: &str, cookie: &str) -> Got {
    let request = Request::builder()
        .uri(format!("http://{app}{path}"))
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let (parts, body) = client().request(request).await.unwrap().into_parts();
    Got {
        status: parts.status,
        headers: parts.headers,
        body: body.collect().await.unwrap().to_bytes().to_vec(),
    }
}

#[tokio::test]
async fn a_signed_in_user_downloads_a_card_until_the_hourly_quota() {
    let state = AppState::new(config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", "https://memes.example"),
            ("NODE_ENV", "development"),
        ],
    ))
    .expect("app state");
    let db = state.db.clone();
    let pool = db.pool().clone();
    sqlx::raw_sql(sqlx::AssertSqlSafe(AUTH_TABLES))
        .execute(&pool)
        .await
        .expect("auth tables");
    let user = create_user(&pool).await;
    as_service(
        &db,
        format!(
            "delete from public.memes where short_id = '{SHORT_ID}';
             insert into public.memes (short_id, slug, title, summary, safety_level, lifecycle_status, moderation_status, updated_at)
             values ('{SHORT_ID}', 'd2-export', '어쩔티비', '상대의 말을 받아치는 유행어', 'red', 'rising', 'approved', '2026-11-01T00:00:00.123456Z');
             insert into public.meme_translations (meme_id, locale, localized_slug, title, summary, description, origin, status,
                                                   source_updated_at, provider, model, reviewed_at, reviewed_by)
             select id, 'ja', 'd2-export-ja', 'オッチョルTV', '言い返す流行語', '説明', '由来', 'reviewed',
                    updated_at, 'test', 'test', now(), '{}'
               from public.memes where short_id = '{SHORT_ID}';",
            user.id
        ),
    )
    .await;
    let token = create_session(&pool, &user, 3_600.0).await;
    let cookie = signed_cookie(PLAIN, &token, "test-only-auth-secret");
    let app = spawn_router(build_app(state)).await;
    let path = format!("/memes/{SHORT_ID}-d2-export/export");

    let card = get(app, &format!("{path}?template=bold&format=story"), &cookie).await;
    assert_eq!(
        card.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&card.body)
    );
    assert_eq!(card.header("content-type"), Some("image/png"));
    let disposition = format!(r#"attachment; filename="memecatch-{SHORT_ID}-bold-story.png""#);
    assert_eq!(
        card.header("content-disposition"),
        Some(disposition.as_str())
    );
    assert_eq!(card.header("cache-control"), Some("private, no-store"));
    assert_eq!(card.header("content-language"), Some("ko"));
    let reader = png::Decoder::new(std::io::Cursor::new(&card.body))
        .read_info()
        .expect("a png");
    assert_eq!((reader.info().width, reader.info().height), (1080, 1920));

    // The reviewed Japanese translation of this revision; none in Chinese.
    let ja = get(app, &format!("{path}?locale=ja"), &cookie).await;
    assert_eq!(ja.status, StatusCode::OK);
    assert_eq!(ja.header("content-language"), Some("ja"));
    let zh = get(app, &format!("{path}?locale=zh"), &cookie).await;
    assert_eq!(zh.status, StatusCode::NOT_FOUND);
    assert_eq!(zh.body, br#"{"error":"localized_translation_unavailable"}"#);
    let missing = get(app, "/memes/nosuchmeme/export", &cookie).await;
    assert_eq!(missing.body, br#"{"error":"not_found"}"#);

    // 30 an hour, every request above counted: four so far.
    for _ in 4..30 {
        assert_eq!(get(app, &path, &cookie).await.status, StatusCode::OK);
    }
    let limited = get(app, &path, &cookie).await;
    assert_eq!(limited.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(limited.body, br#"{"error":"rate_limited"}"#);

    as_service(
        &db,
        format!("delete from public.memes where short_id = '{SHORT_ID}';"),
    )
    .await;
}

const ENTITLEMENT_TITLE: &str = "Synthetic card title";
const ENTITLEMENT_SUMMARY: &str = "Synthetic fixture summary.";

// Only a user created by this test receives a disposable subscription row.
// The conflict predicate also prevents updating another user's row.
async fn set_fixture_membership(db: &Db, user_id: &str, status: &str, current: bool) {
    assert!(["active", "past_due", "cancel_requested", "terminated"].contains(&status));
    let reference = format!("synthetic-entitlement-{user_id}");
    let user_id = user_id.to_owned();
    let status = status.to_owned();
    let changed: Result<u64, sqlx::Error> = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query(
                        "insert into public.groble_subscriptions
                           (seller_reference, user_id, status, access_until, last_event_at)
                         values ($1, $2::uuid, $3, case when $4 then now() + interval '1 day'
                             else now() - interval '1 day' end, now())
                         on conflict (seller_reference) do update set status = excluded.status,
                             access_until = excluded.access_until, last_event_at = excluded.last_event_at
                         where groble_subscriptions.user_id = excluded.user_id",
                    )
                    .bind(reference)
                    .bind(user_id)
                    .bind(status)
                    .bind(current)
                    .execute(tx)
                    .await
                    .map(|result| result.rows_affected())
                })
            },
        )
        .await;
    assert_eq!(changed.expect("test subscription"), 1);
}

async fn expected_card(watermark: bool) -> Vec<u8> {
    Renderer::default()
        .export(ExportCard {
            title: ENTITLEMENT_TITLE.to_owned(),
            summary: ENTITLEMENT_SUMMARY.to_owned(),
            safety: "yellow".to_owned(),
            locale: "ko".to_owned(),
            template: Template::Classic,
            format: Format::Card,
            watermark,
        })
        .await
        .expect("render permit")
        .expect("synthetic card")
}

fn assert_card(got: Got, expected: &[u8]) {
    use sha2::{Digest, Sha256};

    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.header("content-type"), Some("image/png"));
    assert_eq!(got.header("cache-control"), Some("private, no-store"));
    assert_eq!(got.header("vary"), Some("Cookie"));
    // Compare the exact output without dumping an image into failing logs.
    assert_eq!(Sha256::digest(&got.body), Sha256::digest(expected));
}

#[tokio::test]
async fn the_server_renders_the_current_accounts_watermark_through_expiry_and_grace() {
    let state = AppState::new(config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", "https://memes.example"),
            ("NODE_ENV", "development"),
        ],
    ))
    .expect("app state");
    let db = state.db.clone();
    let pool = db.pool().clone();
    sqlx::raw_sql(sqlx::AssertSqlSafe(AUTH_TABLES))
        .execute(&pool)
        .await
        .expect("auth tables");

    let user = create_user(&pool).await;
    let other = create_user(&pool).await;
    let token = create_session(&pool, &user, 3_600.0).await;
    let other_token = create_session(&pool, &other, 3_600.0).await;
    let cookie = signed_cookie(PLAIN, &token, "test-only-auth-secret");
    let other_cookie = signed_cookie(PLAIN, &other_token, "test-only-auth-secret");

    let slug = format!("axum-entitlement-fixture-{}", user.id);
    let short_id: String = db
        .with_identity(&DbIdentity::service_role(), IdentityOptions::default(), {
            let slug = slug.clone();
            |tx| {
                Box::pin(async move {
                    sqlx::query_scalar(
                        "insert into public.memes
                           (slug, title, summary, description, origin, safety_level, moderation_status)
                         values ($1, $2, $3, 'Synthetic fixture.', 'Synthetic fixture.',
                             'yellow', 'approved') returning short_id",
                    )
                    .bind(slug)
                    .bind(ENTITLEMENT_TITLE)
                    .bind(ENTITLEMENT_SUMMARY)
                    .fetch_one(tx)
                    .await
                })
            }
        })
        .await
        .expect("disposable meme fixture");

    let app = spawn_router(build_app(state)).await;
    let path = format!("/memes/{short_id}-{slug}/export");
    let marked = expected_card(true).await;
    let plain = expected_card(false).await;
    assert!(marked != plain);

    // No subscription is a Free export for the authenticated account.
    assert_card(get(app, &path, &cookie).await, &marked);
    let hd_path = format!("{path}?quality=hd");
    assert_eq!(
        get(app, &hd_path, "").await.status,
        StatusCode::UNAUTHORIZED
    );
    let denied = get(app, &hd_path, &cookie).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert_eq!(denied.body, br#"{"error":"plus_required"}"#);
    let invalid = get(app, &format!("{path}?quality=custom"), &cookie).await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
    assert_eq!(invalid.body, br#"{"error":"invalid_quality"}"#);
    for status in ["active", "past_due", "cancel_requested"] {
        set_fixture_membership(&db, &user.id, status, true).await;
        assert_card(get(app, &path, &cookie).await, &plain);
    }

    // HD is rendered from the same vector card, not an upscaled PNG.
    for (format, width, height) in [(Format::Card, 1600, 840), (Format::Story, 1440, 2560)] {
        let hd = get(app, &format!("{hd_path}&format={}", format.name()), &cookie).await;
        let disposition = format!(
            r#"attachment; filename="memecatch-{short_id}-classic-{}-hd.png""#,
            format.name()
        );
        assert_eq!(hd.header("content-disposition"), Some(disposition.as_str()));
        let expected = Renderer::default()
            .export_hd(ExportCard {
                title: ENTITLEMENT_TITLE.to_owned(),
                summary: ENTITLEMENT_SUMMARY.to_owned(),
                safety: "yellow".to_owned(),
                locale: "ko".to_owned(),
                template: Template::Classic,
                format,
                watermark: false,
            })
            .await
            .expect("HD permit")
            .expect("HD synthetic card");
        {
            let reader = png::Decoder::new(std::io::Cursor::new(&hd.body))
                .read_info()
                .expect("HD png");
            assert_eq!((reader.info().width, reader.info().height), (width, height));
        }
        assert_card(hd, &expected);
    }

    // The other authenticated account never gets this account's benefit.
    assert_card(get(app, &path, &other_cookie).await, &marked);
    assert_eq!(
        get(app, &hd_path, &other_cookie).await.status,
        StatusCode::FORBIDDEN
    );

    set_fixture_membership(&db, &user.id, "cancel_requested", false).await;
    assert_card(get(app, &path, &cookie).await, &marked);
    assert_eq!(
        get(app, &hd_path, &cookie).await.status,
        StatusCode::FORBIDDEN
    );
    set_fixture_membership(&db, &user.id, "terminated", true).await;
    assert_card(get(app, &path, &cookie).await, &marked);
    assert_eq!(
        get(app, &hd_path, &cookie).await.status,
        StatusCode::FORBIDDEN
    );

    let removed: Result<(), sqlx::Error> = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query("delete from public.memes where slug = $1")
                        .bind(slug)
                        .execute(tx)
                        .await
                        .map(|_| ())
                })
            },
        )
        .await;
    removed.expect("remove disposable meme fixture");
}

// The SQL function itself serializes attempts; exercise it without spending
// render CPU on dozens of cards. No plan or quota comes from the caller.
async fn reserve_for_fixture(db: &Db, user_id: &str, hd: bool) -> Result<String, sqlx::Error> {
    let identity = DbIdentity::authenticated(user_id.to_owned());
    db.with_identity(&identity, IdentityOptions::default(), |tx| {
        Box::pin(async move {
            sqlx::query_scalar("select public.reserve_meme_export_for_quality($1)")
                .bind(hd)
                .fetch_one(tx)
                .await
        })
    })
    .await
}

async fn reserve_legacy_for_fixture(db: &Db, user_id: &str) -> Result<String, sqlx::Error> {
    db.with_identity(
        &DbIdentity::authenticated(user_id.to_owned()),
        IdentityOptions::default(),
        |tx| {
            Box::pin(async move {
                sqlx::query("select public.reserve_meme_export()")
                    .execute(tx)
                    .await
                    .map(|_| "legacy".to_owned())
            })
        },
    )
    .await
}

fn assert_reservation_denied(reserved: Result<String, sqlx::Error>, code: &str) {
    let failure = reserved.expect_err("reservation denied");
    assert_eq!(
        failure
            .as_database_error()
            .and_then(|e| e.code())
            .as_deref(),
        Some(code)
    );
}

#[tokio::test]
async fn the_same_hourly_ledger_limits_legacy_standard_and_hd_attempts() {
    let state = AppState::new(config(&database_url(), &[])).expect("app state");
    let db = state.db.clone();
    let pool = db.pool().clone();
    sqlx::raw_sql(sqlx::AssertSqlSafe(AUTH_TABLES))
        .execute(&pool)
        .await
        .expect("auth tables");
    let free = create_user(&pool).await;
    let plus = create_user(&pool).await;

    // HD denied without charging a Free attempt.
    assert_reservation_denied(reserve_for_fixture(&db, &free.id, true).await, "P0403");
    // An existing rolling-deploy server and the new endpoint share the ledger.
    assert_eq!(
        reserve_legacy_for_fixture(&db, &free.id).await.unwrap(),
        "legacy"
    );
    for _ in 1..28 {
        assert_eq!(
            reserve_for_fixture(&db, &free.id, false).await.unwrap(),
            "free"
        );
    }
    // Two old and two new requests compete for the last two Free attempts.
    let mixed = (0..4).map(|i| {
        let db = &db;
        let id = &free.id;
        async move {
            if i % 2 == 0 {
                reserve_legacy_for_fixture(db, id).await
            } else {
                reserve_for_fixture(db, id, false).await
            }
        }
    });
    let (mut accepted, mut refused) = (0, 0);
    for result in futures_util::future::join_all(mixed).await {
        match result {
            Ok(value) => {
                assert!(["legacy", "free"].contains(&value.as_str()));
                accepted += 1;
            }
            Err(failure) => {
                assert_reservation_denied(Err(failure), "P0429");
                refused += 1;
            }
        }
    }
    assert_eq!((accepted, refused), (2, 2));
    assert_reservation_denied(reserve_for_fixture(&db, &free.id, false).await, "P0429");
    assert_reservation_denied(reserve_legacy_for_fixture(&db, &free.id).await, "P0429");

    // Valid payment grace is Plus; a mix of HD and standard counts together.
    set_fixture_membership(&db, &plus.id, "past_due", true).await;
    for i in 0..58 {
        assert_eq!(
            reserve_for_fixture(&db, &plus.id, i % 2 == 0)
                .await
                .unwrap(),
            "plus"
        );
    }
    let attempts = (0..4).map(|i| reserve_for_fixture(&db, &plus.id, i % 2 == 0));
    let results = futures_util::future::join_all(attempts).await;
    let (mut accepted, mut refused) = (0, 0);
    for result in results {
        match result {
            Ok(value) => {
                assert_eq!(value, "plus");
                accepted += 1;
            }
            Err(failure) => {
                assert_reservation_denied(Err(failure), "P0429");
                refused += 1;
            }
        }
    }
    assert_eq!((accepted, refused), (2, 2));
    set_fixture_membership(&db, &plus.id, "terminated", true).await;
    assert_reservation_denied(reserve_for_fixture(&db, &plus.id, true).await, "P0403");
    assert_reservation_denied(reserve_for_fixture(&db, &plus.id, false).await, "P0429");
}
