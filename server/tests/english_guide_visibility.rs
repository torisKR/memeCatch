//! The English guides have a deliberate language link and English missing
//! guide recovery. Neither route requires a running database.
mod common;

use axum::http::StatusCode;
use common::{closed_addr, config, get, spawn_app};

#[tokio::test]
async fn english_guide_navigation_and_not_found_stay_in_english() {
    let db = format!(
        "postgresql://memecatch:unused@{}/memecatch",
        closed_addr().await
    );
    let app = spawn_app(config(
        &db,
        &[("NEXT_PUBLIC_SITE_URL", "http://127.0.0.1:3001")],
    ))
    .await;

    let list = get(app, "/en/guides").await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.header("content-language"), Some("en"));
    assert!(
        list.body
            .contains(r#"<a href="/guides" hreflang="ko">Korean-language guides</a>"#)
    );
    assert!(!list.body.contains(">한국어 가이드<"));

    let missing = get(app, "/en/guides/not-a-real-guide-fixture").await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.header("content-language"), Some("en"));
    assert!(
        missing
            .header("cache-control")
            .unwrap()
            .contains("no-store")
    );
    assert!(missing.header("location").is_none());
    assert!(missing.body.contains(">English guide not found</h1>"));
    assert!(missing.body.contains("noindex, follow"));
    assert!(missing.body.contains(r#"href="/en/guides""#));
    assert!(
        missing
            .body
            .contains(r#"<a href="/guides" hreflang="ko">Korean-language guides</a>"#)
    );
    assert!(!missing.body.contains("이 밈은... 아직 없네요"));
}
