//! English pages and interactive search preserve the requested language when
//! a disposable loopback database refuses connections.
mod common;

use axum::http::StatusCode;
use common::{closed_addr, config, get, spawn_app};

#[tokio::test]
async fn english_unavailable_pages_do_not_fall_back_to_korean() {
    let dead_database = format!(
        "postgresql://memecatch:unused@{}/memecatch",
        closed_addr().await
    );
    let app = spawn_app(config(
        &dead_database,
        &[("NEXT_PUBLIC_SITE_URL", "http://127.0.0.1:3001")],
    ))
    .await;

    let (search, detail, merged, suggestions, fragment, explore) = tokio::join!(
        get(app, "/en/search?q=meaning"),
        get(app, "/en/memes/abcdefgh-example"),
        // Known repository merge alias; a failed winner read is not a 404.
        get(app, "/en/memes/cssqxwmb-old"),
        get(app, "/_axum/en/search/suggestions?q=meaning"),
        get(app, "/_axum/en/search/body?q=meaning"),
        get(app, "/en/explore?category=challenge&sort=recent&page=2"),
    );
    assert_eq!(search.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(detail.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(merged.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(merged.header("location").is_none());
    for (reply, wording) in [
        (&search, "Search temporarily unavailable"),
        (&detail, "Meme temporarily unavailable"),
        (&merged, "Meme temporarily unavailable"),
    ] {
        assert_eq!(reply.header("content-language"), Some("en"));
        assert!(reply.header("cache-control").unwrap().contains("no-store"));
        assert!(reply.body.contains(wording));
        assert!(reply.body.contains("noindex"));
        assert!(!reply.body.contains("밈을 잡다가 놓쳤어요"));
    }
    assert_eq!(explore.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(explore.header("content-language"), Some("en"));
    assert!(
        explore
            .header("cache-control")
            .unwrap()
            .contains("no-store")
    );
    assert!(explore.body.contains("noindex, follow"));
    assert!(explore.body.contains("We couldn’t load the archive"));
    assert!(explore.body.contains(">Translated memes</h2>"));
    assert!(explore.body.contains(r#"role="alert""#));
    assert!(explore.body.contains(">Try again</a>"));
    assert!(
        explore
            .body
            .contains(r#"href="/en/explore?category=challenge&amp;sort=recent&amp;page=2""#)
    );
    assert!(!explore.body.contains("0 translated memes"));
    assert!(
        !explore
            .body
            .contains("data-localized-explore-original-action")
    );
    assert!(!explore.body.contains(r#"rel="next""#));
    assert!(!explore.body.contains(r#"rel="prev""#));
    for reply in [&suggestions, &fragment] {
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(reply.header("cache-control"), Some("no-store"));
        assert!(reply.body.is_empty());
    }
}
