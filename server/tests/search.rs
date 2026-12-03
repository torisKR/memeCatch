//! `POST /api/memes/semantic-search` over HTTP.
//!
//! Tests named `..._db_...` need the test database:
//! `export DATABASE_URL="$(scripts/test-db.sh up)"`.

mod common;

use std::net::SocketAddr;

use axum::http::StatusCode;
use common::{config, database_url, send, spawn_app};

const SITE_URL: &str = "https://memes.example";
const PATH: &str = "/api/memes/semantic-search";
const AI_PATH: &str = "/api/memes/ai-search";

async fn app(database_url: &str, extra: &[(&str, &str)]) -> SocketAddr {
    let env = [&[("NEXT_PUBLIC_SITE_URL", SITE_URL)][..], extra].concat();
    spawn_app(config(database_url, &env)).await
}

async fn ask(app: SocketAddr, body: &str) -> common::Reply {
    let headers = [("origin", SITE_URL), ("content-type", "application/json")];
    send(app, "POST", PATH, &headers, body.to_owned()).await
}

#[tokio::test]
async fn the_reason_follows_the_setting_db() {
    let db = database_url();
    let on = [("MEME_SEMANTIC_SEARCH_ENABLED", "true")];
    let enabled = app(&db, &on).await;
    let disabled = app(&db, &[]).await;
    let query = r#"{"query":"없는 검색어 zzqx"}"#;

    let model_unavailable = ask(enabled, query).await;
    let disabled = ask(disabled, query).await;
    let with_url = [
        ("MEME_SEMANTIC_SEARCH_ENABLED", "true"),
        ("MEME_EMBEDDING_URL", "http://127.0.0.1:9/v1/embeddings"),
    ];
    let with_url = ask(app(&db, &with_url).await, query).await;
    assert_eq!(with_url.status, StatusCode::OK, "{}", with_url.body);
    assert_eq!(with_url.body, model_unavailable.body);

    assert_eq!(model_unavailable.status, StatusCode::OK);
    assert_eq!(model_unavailable.header("cache-control"), Some("no-store"));
    assert_eq!(
        model_unavailable.body,
        r#"{"mode":"keyword","reason":"model_unavailable","items":[]}"#
    );
    assert_eq!(
        disabled.body,
        r#"{"mode":"keyword","reason":"disabled","items":[]}"#
    );
}

#[tokio::test]
async fn origin_and_body_are_checked() {
    let app = app(common::UNUSED_DATABASE_URL, &[]).await;

    let no_origin = send(app, "POST", PATH, &[], r#"{"query":"댄스"}"#).await;
    let short = ask(app, r#"{"query":" 밈 "}"#).await;

    assert_eq!(no_origin.status, StatusCode::FORBIDDEN);
    assert_eq!(no_origin.body, r#"{"error":"invalid_origin"}"#);
    assert_eq!(short.status, StatusCode::BAD_REQUEST);
    assert_eq!(short.body, r#"{"error":"invalid_query"}"#);
}

#[tokio::test]
async fn public_ai_search_requires_origin_flag_and_key() {
    let headers = [("origin", SITE_URL), ("content-type", "application/json")];
    let query = r#"{"query":"기억나는 밈"}"#;
    let flag = ("MEME_AI_SEARCH_ENABLED", "true");
    let key = ("OPENAI_API_KEY", "test-key");
    for env in [[flag].as_slice(), [key].as_slice()] {
        let app = app(common::UNUSED_DATABASE_URL, env).await;
        let response = send(app, "POST", AI_PATH, &headers, query).await;
        assert_eq!(response.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(response.header("cache-control"), Some("no-store"));
    }
    let app = app(common::UNUSED_DATABASE_URL, &[flag, key]).await;
    let response = send(app, "POST", AI_PATH, &[], query).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    let invalid = send(app, "POST", AI_PATH, &headers, r#"{"query":"밈"}"#).await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
}
