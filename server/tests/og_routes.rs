//! `/og/{locale}`, `/opengraph-image` and `/og/quiz/{token}` (routes/og.rs):
//! status and headers. The pixels are tests/og_cards.rs's.

mod common;

use std::net::SocketAddr;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{UNUSED_DATABASE_URL, client, config, database_url, spawn_app};
use http_body_util::BodyExt;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use memecatch_server::og::default_card::AR_PNG;
use memecatch_server::og::share_card::{Locale, ShareCard};
use memecatch_server::og::{Renderer, ShareImage};

const QUIZ: &str = "/og/quiz/a005aaaaaaa1aaaaaaa2aaaaaaa3";

struct Answer {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|v| v.to_str().unwrap())
    }
}

async fn request(app: SocketAddr, method: &str, path: &str, host: Option<&str>) -> Answer {
    let mut builder = Request::builder()
        .method(method)
        .uri(format!("http://{app}{path}"));
    if let Some(host) = host {
        builder = builder.header("host", host);
    }
    let response = client()
        .request(builder.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    Answer {
        status: parts.status,
        headers: parts.headers,
        body: body.collect().await.unwrap().to_bytes().to_vec(),
    }
}

async fn app(extra: &[(&str, &str)]) -> SocketAddr {
    spawn_app(config(UNUSED_DATABASE_URL, extra)).await
}

#[tokio::test]
async fn the_default_cards_are_answered_with_their_headers() {
    let app = app(&[]).await;
    for (locale, language) in [
        ("ko", "ko"),
        ("en", "en"),
        ("ja", "ja"),
        ("zh", "zh-Hans"),
        ("zh-tw", "zh-Hant"),
        ("ar", "ar"),
    ] {
        let answer = request(app, "GET", &format!("/og/{locale}"), None).await;
        assert_eq!(answer.status, StatusCode::OK, "{locale}");
        assert_eq!(answer.header("content-type"), Some("image/png"));
        assert_eq!(
            answer.header("cache-control"),
            Some("public, max-age=86400")
        );
        assert_eq!(answer.header("x-nextjs-cache"), Some("HIT"));
        assert_eq!(
            answer.header("content-language"),
            Some(language),
            "{locale}"
        );
        assert_eq!(&answer.body[..8], b"\x89PNG\r\n\x1a\n", "{locale}");
        let head = request(app, "HEAD", &format!("/og/{locale}"), None).await;
        assert_eq!(head.status, StatusCode::OK, "{locale}");
        for header in [
            "content-type",
            "content-language",
            "cache-control",
            "x-nextjs-cache",
        ] {
            assert_eq!(
                head.header(header),
                answer.header(header),
                "{locale}: {header}"
            );
        }
        assert!(head.body.is_empty(), "{locale}");
    }
    let ar = request(app, "GET", "/og/ar?v=2", None).await;
    assert_eq!(ar.body, AR_PNG);

    let ko = request(app, "GET", "/og/ko", None).await;
    let again = request(app, "GET", "/og/ko?v=1", None).await;
    assert_eq!(ko.body, again.body, "drawn once, a query changes nothing");
    let missing = request(app, "GET", "/og/invalid", None).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(
        missing.header("content-type"),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(missing.header("content-language"), Some("ko"));
    assert_eq!(missing.header("cache-control"), None);
    assert_eq!(missing.body, b"Not found");

    let root = request(app, "GET", "/opengraph-image?abc", None).await;
    assert_eq!(root.status, StatusCode::OK);
    assert_eq!(
        root.header("cache-control"),
        Some("public, max-age=0, must-revalidate")
    );
    assert_eq!(root.header("x-nextjs-cache"), Some("HIT"));
    assert_eq!(root.header("content-language"), Some("ko"));
    assert_eq!(root.body, ko.body, "the root card is the Korean card");
}

#[tokio::test]
async fn the_quiz_card_and_its_404() {
    let app = app(&[]).await;
    let card = request(app, "GET", QUIZ, None).await;
    assert_eq!(card.status, StatusCode::OK);
    assert_eq!(card.header("content-type"), Some("image/png"));
    assert_eq!(
        card.header("cache-control"),
        Some("public, max-age=86400, s-maxage=604800")
    );
    assert_eq!(card.header("x-nextjs-cache"), None);
    assert_eq!(card.header("content-language"), Some("ko"));

    for bad in [
        "/og/quiz/a005",
        "/og/quiz/a008aaaaaaa1aaaaaaa2aaaaaaa3",
        "/og/quiz/x",
    ] {
        let missing = request(app, "GET", bad, None).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND, "{bad}");
        assert_eq!(missing.body, b"Not found");
        assert_eq!(
            missing.header("content-type"),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(missing.header("cache-control"), None);
    }
}

/// The share cards with a database that cannot be read: the Korean card
/// serves the site default when no reviewed photo is available, as do translations.
#[tokio::test]
async fn a_share_card_without_a_reviewed_photo_serves_the_site_default() {
    let app = app(&[]).await;
    let curated = request(
        app,
        "GET",
        "/memes/jkm2022k-jung-kkuk-ma/opengraph-image-k2cx9c",
        None,
    )
    .await;
    assert_eq!(curated.status, StatusCode::OK);
    assert_eq!(curated.header("content-type"), Some("image/png"));
    // A missing photo can be temporary, so this route's fallback is not cached.
    assert_eq!(curated.header("cache-control"), Some("no-store"));
    assert_eq!(curated.header("content-language"), Some("ko"));
    let unknown = request(app, "GET", "/memes/zzzzzzzz/opengraph-image-k2cx9c", None).await;
    assert_eq!(
        unknown.header("cache-control"),
        Some("public, max-age=0, must-revalidate")
    );
    assert_eq!(unknown.body, curated.body);
    let translated = request(app, "GET", "/zh-tw/memes/r10og01/opengraph-image", None).await;
    assert_eq!(translated.status, StatusCode::OK);
    assert_eq!(translated.header("cache-control"), Some("no-store"));
    assert_eq!(translated.header("content-language"), Some("zh-Hant"));
    let default = request(app, "GET", "/og/zh-tw", None).await;
    assert_eq!(translated.body, default.body);
}

/// Synthetic detail-eligible records with embed-only permission, not photo reuse.
/// All source URLs are fixtures and no external media is loaded.
const OG_TEXT_SEED: &str = "
delete from public.memes where slug like 'test-og-text-only-%';
delete from public.media_sources where external_id = 'ogtxtvid001' and canonical_url = 'https://www.youtube.com/watch?v=ogtxtvid001';
insert into public.memes (short_id, slug, title, summary, description, origin, category, moderation_status, published_at)
select short_id, 'test-og-text-only-' || short_id, '테스트밈', '짧은 설명입니다.',
       repeat('설명 ', 160), repeat('유래 ', 24), 'phrase', status::public.moderation_status,
       '2026-01-01T00:00:00Z'
from (values ('ogtxt001', 'approved'), ('ogtxt002', 'pending'),
             ('ogtxt003', 'approved'), ('ogtxt004', 'approved'), ('ogtxt005', 'approved'),
             ('ogtxt006', 'approved'), ('ogtxt007', 'approved'),
             ('ogtxt008', 'approved'), ('ogtxt009', 'approved'),
             ('ogtxt010', 'approved'), ('ogtxt011', 'approved')) v(short_id, status);
insert into public.media_sources
  (platform, external_id, canonical_url, public_status, embeddable, license_code)
values ('youtube', 'ogtxtvid001', 'https://www.youtube.com/watch?v=ogtxtvid001', 'public', true, 'youtube');
insert into public.meme_media (meme_id, source_id, source_role, rights_basis, review_state, reviewed_at)
select m.id, s.id, 'original', 'official_embed', 'approved', now()
from public.memes m cross join public.media_sources s
where m.short_id in ('ogtxt001', 'ogtxt003', 'ogtxt004', 'ogtxt005', 'ogtxt007', 'ogtxt008', 'ogtxt009', 'ogtxt010', 'ogtxt011')
  and s.external_id = 'ogtxtvid001';
insert into public.meme_sources (meme_id, platform, source_url, title)
select m.id, 'Web', p.url || m.short_id, 'Synthetic evidence'
from public.memes m cross join (values ('https://news.example.org/og/'), ('https://notes.example.net/og/')) p(url)
where m.short_id in ('ogtxt001', 'ogtxt003', 'ogtxt004', 'ogtxt005', 'ogtxt007', 'ogtxt008', 'ogtxt009', 'ogtxt010', 'ogtxt011');
insert into public.meme_contents (meme_id, type, platform, content_id, url, is_representative, availability, moderation_status)
select id, 'video', 'youtube', 'ogtxtvid001', 'https://www.youtube.com/watch?v=ogtxtvid001', true, 'live', 'approved'
from public.memes where short_id in ('ogtxt001', 'ogtxt003', 'ogtxt004', 'ogtxt005', 'ogtxt007', 'ogtxt008', 'ogtxt009', 'ogtxt010', 'ogtxt011');
insert into public.meme_translations
  (meme_id, locale, localized_slug, title, summary, description, origin, status,
   source_updated_at, provider, model, reviewed_at, reviewed_by)
select m.id, 'en', 'test-og-text-only-' || m.short_id, v.title, v.summary,
       case when m.short_id = 'ogtxt007' then 'Short'
            when m.short_id = 'ogtxt009' then repeat('Synthetic description. ', 20) || '원문'
            else repeat('Synthetic description. ', 20) end,
       case when m.short_id = 'ogtxt007' then 'Brief'
            when m.short_id = 'ogtxt010' then repeat('Synthetic origin. ', 5) || '원문'
            else repeat('Synthetic origin. ', 5) end, 'reviewed',
       case when m.short_id = 'ogtxt003' then m.updated_at - interval '1 day' else m.updated_at end,
       'test', 'test', now(), 'a1000000-0000-4000-8000-00000000ffff'
from public.memes m
join (values ('ogtxt001', 'Test meme', 'A short explanation.'),
             ('ogtxt003', 'Stale test meme', 'A short explanation.'),
             ('ogtxt004', 'Mixed test meme (원문)', 'A short explanation.'),
             ('ogtxt005', 'Test meme', 'A short explanation. 원문'),
             ('ogtxt006', 'Nonpublishable test meme', 'A short explanation.'),
             ('ogtxt007', 'Thin test meme', 'A short explanation.'),
             ('ogtxt008', 'Test meme\u{0658}', 'A short explanation.'),
             ('ogtxt009', 'Test meme', 'A short explanation.'),
             ('ogtxt010', 'Test meme', 'A short explanation.'),
             ('ogtxt011', 'Test meme (테스트밈)', 'A short explanation.')) v(short_id, title, summary)
on m.short_id = v.short_id;
";
const OG_TEXT_CLEAN: &str = "
delete from public.memes where slug like 'test-og-text-only-%';
delete from public.media_sources where external_id = 'ogtxtvid001' and canonical_url = 'https://www.youtube.com/watch?v=ogtxtvid001';
";

async fn og_text_sql(db: &Db, sql: &'static str) {
    db.with_identity(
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
    .await
    .expect("synthetic test SQL");
}

#[tokio::test]
async fn eligible_embed_only_rows_draw_text_without_fetching_photos_and_other_rows_stay_generic() {
    // database_url() refuses anything other than the local test database.
    let db_url = database_url();
    let db = Db::connect_lazy(&db_url, 1).expect("test database");
    sqlx::raw_sql(include_str!("fixtures/r1_reviewer.sql"))
        .execute(db.pool())
        .await
        .expect("test reviewer");
    og_text_sql(&db, OG_TEXT_SEED).await;
    let photo_hits = Arc::new(AtomicUsize::new(0));
    let hits = photo_hits.clone();
    let stub = common::spawn_router(Router::new().fallback(move || {
        let hits = hits.clone();
        async move {
            hits.fetch_add(1, Ordering::SeqCst);
            StatusCode::NOT_FOUND
        }
    }))
    .await;
    let origin = format!("http://{stub}");
    let app = spawn_app(config(&db_url, &[("AXUM_TEST_OG_ORIGIN", &origin)])).await;
    let en_default = request(app, "GET", "/og/en", None).await;
    let ko_default = request(app, "GET", "/og/ko", None).await;
    let english = request(app, "GET", "/en/memes/ogtxt001/opengraph-image", None).await;
    let korean = request(app, "GET", "/memes/ogtxt001/opengraph-image-k2cx9c", None).await;
    let head = request(app, "HEAD", "/en/memes/ogtxt001/opengraph-image", None).await;
    let detail = request(
        app,
        "GET",
        "/memes/ogtxt001-test-og-text-only-ogtxt001",
        None,
    )
    .await;
    let unapproved = request(app, "GET", "/memes/ogtxt002/opengraph-image-k2cx9c", None).await;
    let unapproved_en = request(app, "GET", "/en/memes/ogtxt002/opengraph-image", None).await;
    let stale = request(app, "GET", "/en/memes/ogtxt003/opengraph-image", None).await;
    let mixed_title = request(app, "GET", "/en/memes/ogtxt004/opengraph-image", None).await;
    let mixed_summary = request(app, "GET", "/en/memes/ogtxt005/opengraph-image", None).await;
    let nonpublishable = request(app, "GET", "/memes/ogtxt006/opengraph-image-k2cx9c", None).await;
    let nonpublishable_en = request(app, "GET", "/en/memes/ogtxt006/opengraph-image", None).await;
    let thin_en = request(app, "GET", "/en/memes/ogtxt007/opengraph-image", None).await;
    let foreign_mark = request(app, "GET", "/en/memes/ogtxt008/opengraph-image", None).await;
    let mixed_description = request(app, "GET", "/en/memes/ogtxt009/opengraph-image", None).await;
    let mixed_origin = request(app, "GET", "/en/memes/ogtxt010/opengraph-image", None).await;
    let duplicate_suffix = request(app, "GET", "/en/memes/ogtxt011/opengraph-image", None).await;
    let mut review_pages = Vec::new();
    for id in ["ogtxt008", "ogtxt009", "ogtxt010", "ogtxt011"] {
        review_pages.push(
            request(
                app,
                "GET",
                &format!("/en/memes/{id}-test-og-text-only-{id}"),
                None,
            )
            .await,
        );
    }
    og_text_sql(&db, OG_TEXT_CLEAN).await;

    assert_eq!(
        photo_hits.load(Ordering::SeqCst),
        0,
        "no remote image fetch"
    );
    assert_eq!(detail.status, StatusCode::OK);
    assert!(String::from_utf8_lossy(&detail.body).contains("data-detail-order=\"scene\""));
    for (answer, locale, default, title, summary) in [
        (
            &english,
            Locale::En,
            &en_default,
            "Test meme",
            "A short explanation.",
        ),
        (
            &korean,
            Locale::Ko,
            &ko_default,
            "테스트밈",
            "짧은 설명입니다.",
        ),
    ] {
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.header("content-type"), Some("image/png"));
        assert_eq!(answer.header("content-language"), Some(locale.code()));
        assert_eq!(answer.header("cache-control"), Some("no-store"));
        let decoded = image::load_from_memory(&answer.body).expect("valid generated PNG");
        assert_eq!((decoded.width(), decoded.height()), (1200, 630));
        assert_ne!(answer.body, default.body);
        let expected = Renderer::default()
            .share(
                ShareCard {
                    locale,
                    title: title.to_owned(),
                    summary: Some(summary.to_owned()),
                    year: None,
                    category: Some("phrase".to_owned()),
                },
                None,
            )
            .await;
        let ShareImage::Image {
            body,
            content_type,
            photo,
        } = expected
        else {
            panic!("fixture should draw a text-only brand card");
        };
        assert_eq!(content_type, "image/png");
        assert!(!photo);
        assert_eq!(answer.body, body);
    }
    assert_ne!(english.body, korean.body);
    assert_eq!(head.status, StatusCode::OK);
    assert_eq!(head.header("content-type"), english.header("content-type"));
    assert_eq!(
        head.header("content-language"),
        english.header("content-language")
    );
    assert_eq!(head.header("cache-control"), Some("no-store"));
    assert!(head.body.is_empty());
    assert_eq!(nonpublishable.status, StatusCode::OK);
    assert_eq!(nonpublishable.body, ko_default.body);
    assert_eq!(unapproved.status, StatusCode::OK);
    assert_eq!(unapproved.body, ko_default.body);
    assert_eq!(
        unapproved.header("cache-control"),
        Some("public, max-age=0, must-revalidate")
    );
    for answer in [
        &mixed_title,
        &mixed_summary,
        &foreign_mark,
        &mixed_description,
        &mixed_origin,
        &duplicate_suffix,
    ] {
        assert_eq!(answer.header("cache-control"), Some("no-store"));
    }
    // All four are public, sufficiently deep reviewed rows, not missing
    // records. The first three have core wording awaiting English review;
    // the final one is clean on the page after suffix removal but intentionally
    // keeps the conservative generic image.
    for page in &review_pages[..3] {
        assert_eq!(page.status, StatusCode::OK);
        let html = String::from_utf8_lossy(&page.body);
        assert!(html.contains(">English wording under review</span>"));
        assert!(html.contains(r#"<meta name="robots" content="noindex, follow">"#));
    }
    assert_eq!(review_pages[3].status, StatusCode::OK);
    let suffix_page = String::from_utf8_lossy(&review_pages[3].body);
    assert!(suffix_page.contains(">Test meme</h1>"));
    assert!(!suffix_page.contains(">English wording under review</span>"));
    for answer in [
        unapproved_en,
        stale,
        mixed_title,
        mixed_summary,
        nonpublishable_en,
        thin_en,
        foreign_mark,
        mixed_description,
        mixed_origin,
        duplicate_suffix,
    ] {
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.header("content-language"), Some("en"));
        assert_eq!(answer.body, en_default.body);
    }
}

/// The export route before its quota: the locale, then the session.
#[tokio::test]
async fn the_export_route_answers_its_refusals() {
    let app = app(&[]).await;
    let bad = request(app, "GET", "/memes/r10og01/export?locale=xx", None).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad.body, br#"{"error":"invalid_locale"}"#);
    assert_eq!(bad.header("cache-control"), Some("private, no-store"));
    assert_eq!(bad.header("x-content-type-options"), Some("nosniff"));
    let signed_out = request(app, "GET", "/memes/r10og01/export?locale=ja", None).await;
    assert_eq!(signed_out.status, StatusCode::UNAUTHORIZED);
    assert_eq!(signed_out.body, br#"{"error":"signed_out"}"#);
    assert_eq!(signed_out.header("content-language"), Some("ja"));
}
