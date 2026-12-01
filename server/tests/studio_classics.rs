//! `GET /studio/classics` (고전짤 만들기) and `GET /studio` over HTTP, with no
//! database: the paintings come from the compiled-in manifest.

mod common;

use axum::http::StatusCode;
use common::{UNUSED_DATABASE_URL, config, send, spawn_app};

const SITE_URL: &str = "https://memes.example";
const NOINDEX: &str = r#"<meta name="robots" content="noindex, follow">"#;

#[tokio::test]
async fn classics_page_lists_every_painting_with_its_credit_and_stays_out_of_search() {
    let app = spawn_app(config(
        UNUSED_DATABASE_URL,
        &[("NEXT_PUBLIC_SITE_URL", SITE_URL)],
    ))
    .await;

    let page = send(app, "GET", "/studio/classics", &[], "").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(
        page.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    // Until the studio is listed (pages::studio::LISTED), search engines skip it.
    assert!(page.body.contains(NOINDEX));
    assert!(
        page.body
            .contains(r#"<link rel="canonical" href="https://memes.example/studio/classics">"#)
    );
    assert!(page.body.contains("<h1"), "a title");
    assert_eq!(page.body.matches(r#"name="work""#).count(), 20);
    // The credit the PNG prints, for the painting chosen first.
    assert!(
        page.body
            .contains("김홍도 〈씨름〉 · 조선 18세기 후반 · 국립중앙박물관 소장")
    );
    assert!(
        page.body
            .contains("출처: 공유마당(한국데이터베이스산업진흥원) UCI G905-13216448")
    );
    assert!(
        page.body
            .contains("CC BY 4.0 · 원작에 자막을 더함 · catchmeme.com")
    );
    // The studio bundle runs the maker.
    assert!(
        page.body.contains(r#"src="/_axum/studio."#),
        "the studio script"
    );
    // No loading copy in the server's HTML: the status is empty until the script speaks.
    assert!(
        page.body
            .contains(r#"data-classics-status class="min-h-5 text-sm text-muted"></p>"#)
    );

    let studio = send(app, "GET", "/studio", &[], "").await;
    assert_eq!(studio.status, StatusCode::OK);
    assert!(studio.body.contains(NOINDEX));
    assert!(studio.body.contains(r#"href="/studio/classics""#));
}
