//! `POST /api/submit` (route id `submit-meme`) end to end against the
//! migrations: `reserve_submission_attempt` (restored by D1) and
//! `submit_meme_v2` store the submission (PLAN.md D2-11), and an attachment
//! outside the user's own upload keys is refused (D2-8). Needs the test
//! database: `export DATABASE_URL="$(scripts/test-db.sh up)"`.

mod common;

use axum::body::Body;
use axum::http::StatusCode;
use common::session::{AUTH_TABLES, PLAIN, create_session, create_user, signed_cookie};
use common::{config, database_url, send, spawn_router};
use memecatch_server::db::{DbIdentity, IdentityOptions};
use memecatch_server::{AppState, build_app};
use serde_json::{Value, json};

const ORIGIN: &str = "https://memes.example";

#[tokio::test]
async fn a_signed_in_submission_is_stored_and_a_foreign_attachment_is_refused() {
    let state = AppState::new(config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", ORIGIN),
            ("NODE_ENV", "development"),
            ("NEXT_PUBLIC_SUBMISSIONS_OPEN", "true"),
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
    let token = create_session(&pool, &user, 3_600.0).await;
    let cookie = signed_cookie(PLAIN, &token, "test-only-auth-secret");
    let app = spawn_router(build_app(state)).await;
    let post = |body: Value| {
        let cookie = cookie.clone();
        async move {
            let reply = send(
                app,
                "POST",
                "/api/submit",
                &[
                    ("content-type", "application/json"),
                    ("origin", ORIGIN),
                    ("cookie", &cookie),
                ],
                Body::from(body.to_string()),
            )
            .await;
            assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
            serde_json::from_str::<Value>(&reply.body).expect("json")
        }
    };
    let attachment = format!(
        "meme-uploads/{}/0f8fad5b-d9cb-469f-a165-70867728950e.png",
        user.id
    );

    let stored = post(json!({
        "name": " 제보 시험 밈 ",
        "seenAt": "단톡방",
        "sourceUrl": "https://news.example.org/a",
        "description": "처음 본 곳과 뜻",
        "guessReason": "",
        "tags": "시험, 제보, 시험",
        "attachmentPath": attachment,
    }))
    .await;
    assert_eq!(stored["status"], "success", "{stored}");
    let id = stored["submissionId"].as_str().expect("an id").to_owned();
    let row: Result<(String, String, Vec<String>, Option<String>), sqlx::Error> = db
        .with_identity(&DbIdentity::service_role(), IdentityOptions::default(), {
            let id = id.clone();
            |tx| {
                Box::pin(async move {
                    sqlx::query_as(
                        "select submitter_id::text, name, tags, attachment_path
                           from public.meme_submissions where id = $1::uuid",
                    )
                    .bind(id)
                    .fetch_one(tx)
                    .await
                })
            }
        })
        .await;
    let (submitter, name, tags, path) = row.expect("the stored submission");
    assert_eq!(submitter, user.id);
    assert_eq!(name, "제보 시험 밈");
    assert_eq!(tags, ["시험", "제보"]);
    assert_eq!(path.as_deref(), Some(attachment.as_str()));

    // Another user's file through `..`: refused before anything is stored.
    let foreign = post(json!({
        "name": "남의 파일",
        "attachmentPath": format!(
            "meme-uploads/{}/../9b2e0c1d-0000-4000-8000-000000000000/0f8fad5b-d9cb-469f-a165-70867728950e.png",
            user.id
        ),
    }))
    .await;
    assert_eq!(foreign["status"], "error", "{foreign}");
    assert!(
        foreign["fieldErrors"]["attachment"].is_string(),
        "{foreign}"
    );
}

#[tokio::test]
async fn a_public_source_contribution_returns_only_the_submitters_pending_receipt() {
    let state = AppState::new(config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", ORIGIN),
            ("NODE_ENV", "development"),
            ("NEXT_PUBLIC_SUBMISSIONS_OPEN", "true"),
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
    let token = create_session(&pool, &user, 3_600.0).await;
    let cookie = signed_cookie(PLAIN, &token, "test-only-auth-secret");
    let slug = format!("synthetic-english-contribution-{}", user.id);
    let meme_id: String = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query_scalar(
                        "insert into public.memes
                            (title, slug, summary, description, origin, moderation_status)
                         values ('Synthetic UGC', $1, 'Fixture only', 'Fixture only',
                            'Fixture only', 'approved') returning id::text",
                    )
                    .bind(slug)
                    .fetch_one(tx)
                    .await
                })
            },
        )
        .await
        .expect("disposable public meme fixture");
    let app = spawn_router(build_app(state)).await;
    let post = |body: Value, authenticated: bool| {
        let cookie = cookie.clone();
        async move {
            let mut headers = vec![("content-type", "application/json"), ("origin", ORIGIN)];
            if authenticated {
                headers.push(("cookie", cookie.as_str()));
            }
            let reply = send(
                app,
                "POST",
                "/api/memes/contribution",
                &headers,
                Body::from(body.to_string()),
            )
            .await;
            assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
            let body = serde_json::from_str::<Value>(&reply.body).expect("json");
            if body["ok"] == true {
                assert_eq!(reply.header("cache-control"), Some("no-store"));
            }
            body
        }
    };
    let source = "https://news.example.org/EnglishContext?article=AbC#section";
    let input = json!({
        "memeId": meme_id,
        "kind": "source",
        "sourceUrl": source,
        "note": "English context, for review",
        "creditPublic": false,
    });

    let anonymous = post(input.clone(), false).await;
    assert_eq!(anonymous["error"], "login_required");
    assert!(anonymous.get("contributionId").is_none());

    let accepted = post(input.clone(), true).await;
    assert_eq!(accepted["ok"], true);
    assert_eq!(accepted["status"], "pending");
    let id = accepted["contributionId"]
        .as_str()
        .expect("a private receipt")
        .to_owned();
    let row: (String, String, String, String, String) = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query_as(
                        "select contributor_id::text, meme_id::text, kind, status::text, source_url
                          from public.meme_contributions where id = $1::uuid",
                    )
                    .bind(id)
                    .fetch_one(tx)
                    .await
                })
            },
        )
        .await
        .expect("pending contribution");
    assert_eq!(row.0, user.id);
    assert_eq!(row.1, meme_id);
    assert_eq!(row.2, "source");
    assert_eq!(row.3, "pending");
    assert_eq!(row.4, source);

    let duplicate = post(input, true).await;
    assert_eq!(duplicate["error"], "duplicate");
    assert!(duplicate.get("contributionId").is_none());
    let invalid = post(
        json!({
            "memeId": meme_id,
            "kind": "source",
            "sourceUrl": "https://news.example.org/a?access_token=demo-invalid",
        }),
        true,
    )
    .await;
    assert_eq!(invalid["error"], "invalid");
    assert!(invalid.get("contributionId").is_none());

    // Exactly one pending row exists; no source was applied/publicized.
    let counts: (i64, i64) = db
        .with_identity(&DbIdentity::service_role(), IdentityOptions::default(), {
            let meme_id = meme_id.clone();
            |tx| {
                Box::pin(async move {
                    sqlx::query_as(
                        "select (select count(*) from public.meme_contributions where meme_id = $1::uuid),
                                (select count(*) from public.meme_sources where meme_id = $1::uuid)",
                    )
                    .bind(meme_id)
                    .fetch_one(tx)
                    .await
                })
            }
        })
        .await
        .expect("contribution/source counts");
    assert_eq!(counts, (1, 0));

    db.with_identity(
        &DbIdentity::service_role(),
        IdentityOptions::default(),
        |tx| {
            Box::pin(async move {
                sqlx::query("delete from public.memes where id = $1::uuid")
                    .bind(meme_id)
                    .execute(tx)
                    .await
                    .map(|_| ())
            })
        },
    )
    .await
    .expect("remove disposable meme fixture");
}
