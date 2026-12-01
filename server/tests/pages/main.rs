//! The native pages of `src/pages` over HTTP: `/about`, `/memes/{key}` and
//! their assets.
//!
//! Tests named `..._db_...` need the test database:
//! `export DATABASE_URL="$(scripts/test-db.sh up)"`. They insert memes whose
//! slug starts with `axum-page-` and delete them again before asserting.

#[path = "../common/mod.rs"]
mod common;

use std::net::SocketAddr;

use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use common::{UNUSED_DATABASE_URL, client, config, database_url, spawn_app};
use http_body_util::BodyExt;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use tokio::sync::{Mutex, MutexGuard};

const SITE_URL: &str = "https://memes.example";
/// Every row these tests insert has a slug with this prefix.
const SLUG_PREFIX: &str = "axum-page-";
const RICH: &str = "pt000001";
const THIN: &str = "pt000002";
const WITH_MEDIA: &str = "pt000003";
const NEXT_VARY: &str =
    "rsc, next-router-state-tree, next-router-prefetch, next-router-segment-prefetch";

/// Tests that read or write `memes` take this lock: cargo runs the tests of
/// one binary in parallel, and the count on `/about` depends on every row.
static MEMES_TABLE: Mutex<()> = Mutex::const_new(());

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(name)
            .map(|value| value.to_str().expect("ascii header"))
    }
}

async fn get(app: SocketAddr, path: &str, headers: &[(&str, &str)]) -> Reply {
    let mut request = Request::builder().uri(format!("http://{app}{path}"));
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = client()
        .request(request.body(Body::empty()).unwrap())
        .await
        .expect("response");
    let (parts, body) = response.into_parts();
    let body = body.collect().await.expect("body").to_bytes();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: String::from_utf8(body.to_vec()).expect("utf-8 body"),
    }
}

async fn app(database_url: &str, extra: &[(&str, &str)]) -> SocketAddr {
    let base = [
        ("NEXT_PUBLIC_SITE_URL", SITE_URL),
        ("RELEASE_SHA", "abc123"),
        // As production sets them (deploy/build.env).
        ("NEXT_PUBLIC_COMMUNITY_ENABLED", "false"),
        ("NEXT_PUBLIC_SUBMISSIONS_OPEN", "true"),
    ];
    // `extra` first: the first value found for a name wins.
    spawn_app(config(database_url, &[extra, &base[..]].concat())).await
}

/// The test memes in `memes`. Holds the table lock.
struct TestMemes {
    db: Db,
    _lock: MutexGuard<'static, ()>,
}

async fn run_sql(db: &Db, statements: Vec<String>) {
    let result: Result<(), sqlx::Error> = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    for statement in statements {
                        sqlx::raw_sql(sqlx::AssertSqlSafe(statement))
                            .execute(&mut *tx)
                            .await?;
                    }
                    Ok(())
                })
            },
        )
        .await;
    result.expect("test sql");
}

impl TestMemes {
    async fn lock() -> Self {
        let lock = MEMES_TABLE.lock().await;
        let db = Db::connect_lazy(&database_url(), 1).expect("database url");
        let memes = Self { db, _lock: lock };
        memes.delete().await;
        memes
    }

    async fn delete(&self) {
        run_sql(
            &self.db,
            vec![format!(
                "delete from memes where slug like '{SLUG_PREFIX}%'"
            )],
        )
        .await;
    }

    /// Deletes what the test inserted. Call it before the assertions, so that
    /// a failing one leaves nothing behind.
    async fn remove(self) {
        self.delete().await;
    }

    /// Three memes: one that passes the index gate (400 characters of
    /// description, an origin, two examples, two sources), one that is
    /// limited and thin, and one like the first with a video attached.
    async fn insert(&self) {
        let description = "가".repeat(400);
        let origin = "2022년 가을 한 커뮤니티의 게시글에서 처음 쓰였고, 이후 여러 대화방으로 퍼지면서 지금의 뜻으로 굳어졌습니다.";
        let examples = r#"[{"situation": "회의", "text": "예문 하나"}, {"situation": "단톡", "text": "예문 둘"}]"#;
        let rich = |short_id: &str, slug: &str| {
            format!(
                "insert into memes (short_id, slug, title, summary, description, origin, usage_examples,
                                    category, origin_year, safety_level, moderation_status, published_at, updated_at)
                 values ('{short_id}', '{SLUG_PREFIX}{slug}', '테스트 <밈>', '요약 & 설명', '{description}', '{origin}',
                         '{examples}'::jsonb, 'phrase', 2022, 'green', 'approved',
                         '2026-01-05T03:04:05.678Z', '2026-02-10T11:12:13.456Z')"
            )
        };
        let sources = |short_id: &str| {
            format!(
                "insert into meme_sources (meme_id, platform, source_url, title)
                 select id, '기사', url, '출처 제목' from memes,
                        unnest(array['https://news.example.org/a', 'https://namu.wiki/w/x']) as url
                  where short_id = '{short_id}'"
            )
        };
        run_sql(
            &self.db,
            vec![
                rich(RICH, "rich 밈"),
                sources(RICH),
                format!(
                    "insert into memes (short_id, slug, title, summary, description, category, moderation_status)
                     values ('{THIN}', '{SLUG_PREFIX}thin', '얇은 밈', '짧은 요약', '짧은 뜻.', 'image', 'limited')"
                ),
                rich(WITH_MEDIA, "media"),
                sources(WITH_MEDIA),
                format!(
                    "insert into meme_contents (meme_id, type, platform, content_id, url, is_representative, availability)
                     select id, 'video', 'youtube', 'dQw4w9WgXcQ', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ', true, 'live'
                       from memes where short_id = '{WITH_MEDIA}'"
                ),
            ],
        )
        .await;
    }
}

/// The number in "오늘까지 N건의 밈을 기록하고 있습니다."
fn recorded_count(body: &str) -> u32 {
    let (_, rest) = body
        .split_once("1990년대부터오늘까지 ")
        .expect("the recorded sentence");
    let (count, _) = rest.split_once("건의 밈을").expect("a count");
    count.replace(',', "").parse().expect("a number")
}

/// D2 (PLAN.md B2-10): the platform filter of `/explore` leaves out a meme
/// whose only content on that platform is dead. It compared `availability`
/// with the one-element list `{"(dead,region_blocked)"}`, so it kept it.
#[tokio::test]
async fn explore_db_platform_filter_leaves_out_dead_contents() {
    const DEAD: &str = "pt000004";
    let memes = TestMemes::lock().await;
    memes.insert().await;
    run_sql(
        &memes.db,
        vec![
            format!(
                "insert into memes (short_id, slug, title, summary, description, origin, usage_examples,
                                    category, origin_year, safety_level, moderation_status, published_at, updated_at)
                 select '{DEAD}', '{SLUG_PREFIX}dead', title, summary, description, origin, usage_examples,
                        category, origin_year, safety_level, moderation_status, published_at, updated_at
                   from memes where short_id = '{WITH_MEDIA}'"
            ),
            format!(
                "insert into meme_sources (meme_id, platform, source_url, title)
                 select d.id, s.platform, s.source_url, s.title from memes d, meme_sources s join memes m on m.id = s.meme_id
                  where d.short_id = '{DEAD}' and m.short_id = '{WITH_MEDIA}'"
            ),
            format!(
                "insert into meme_contents (meme_id, type, platform, content_id, url, is_representative, availability)
                 select id, 'video', 'youtube', 'deadVideo01', 'https://www.youtube.com/watch?v=deadVideo01', true, 'dead'
                   from memes where short_id = '{DEAD}'"
            ),
        ],
    )
    .await;
    let app = app(&database_url(), &[]).await;
    let all = get(app, "/explore", &[]).await;
    let youtube = get(app, "/explore?platform=youtube", &[]).await;
    memes.remove().await;

    assert_eq!(all.status, StatusCode::OK, "{}", all.body);
    assert!(all.body.contains(WITH_MEDIA), "the live still is listed");
    assert!(
        !all.body.contains(DEAD),
        "a dead still does not get a browse card"
    );
    assert_eq!(youtube.status, StatusCode::OK, "{}", youtube.body);
    assert!(youtube.body.contains(WITH_MEDIA), "the live video is kept");
    assert!(!youtube.body.contains(DEAD), "the dead video is left out");
}

#[tokio::test]
async fn about_db_counts_the_memes_that_pass_the_index_gate() {
    let memes = TestMemes::lock().await;
    // A new app each time: the count is cached for the life of one.
    let before = get(app(&database_url(), &[]).await, "/about", &[]).await;
    memes.insert().await;
    let after = get(app(&database_url(), &[]).await, "/about", &[]).await;
    memes.remove().await;

    assert_eq!(after.status, StatusCode::OK);
    assert_eq!(
        after.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(after.header("content-language"), Some("ko"));
    assert_eq!(
        after.header("cache-control"),
        Some("private, no-cache, no-store, max-age=0, must-revalidate")
    );
    assert_eq!(after.header("vary"), Some(NEXT_VARY));
    assert_eq!(after.header("x-memecatch-release-sha"), Some("abc123"));
    assert!(after.header("content-security-policy").is_some());
    // Two rich memes were added and one thin one: the thin one is not counted.
    assert_eq!(
        recorded_count(&after.body),
        recorded_count(&before.body) + 2
    );
    assert!(after.body.contains("<title>소개 | 밈캐치</title>"));
    assert!(
        after
            .body
            .contains(r#"<link rel="canonical" href="https://memes.example/about">"#)
    );
    assert!(
        after
            .body
            .contains(r#"<meta property="og:image" content="https://memes.example/og/ko">"#)
    );
    assert!(!after.body.contains(r#"name="robots""#));
}

#[tokio::test]
async fn meme_db_document_is_indexed_only_when_it_passes_the_index_gate() {
    let memes = TestMemes::lock().await;
    memes.insert().await;
    let app = app(&database_url(), &[]).await;
    let rich = get(app, "/memes/pt000001-axum-page-rich%20%EB%B0%88", &[]).await;
    let thin = get(app, "/memes/pt000002-axum-page-thin", &[]).await;
    memes.remove().await;

    assert_eq!(rich.status, StatusCode::OK);
    let canonical = "https://memes.example/memes/pt000001-axum-page-rich%20%EB%B0%88";
    assert!(
        rich.body
            .contains(&format!(r#"<link rel="canonical" href="{canonical}">"#))
    );
    assert!(rich.body.contains(&format!(
        r#"<link rel="alternate" hreflang="x-default" href="{canonical}">"#
    )));
    assert!(
        !rich.body.contains(r#"name="robots""#),
        "an indexable document has no robots meta"
    );
    // Text from the database is escaped in markup and in structured data.
    assert!(
        rich.body
            .contains("<title>테스트 &lt;밈&gt; 뜻·유래, 지금 써도 될까? | 밈캐치</title>")
    );
    // In structured data `<` is a JSON escape, so no value can close the script.
    assert!(
        rich.body.contains(
            &r#""@type":"WebPage","name":"테스트 <밈>","description":"요약 & 설명""#
                .replace('<', "\\u003c")
        )
    );
    assert!(
        rich.body
            .contains(r#""dateModified":"2026-02-10T11:12:13.456+00:00""#)
    );
    assert!(
        rich.body
            .contains(r#""citation":["https://news.example.org/a","https://namu.wiki/w/x"]"#)
    );
    assert!(rich.body.contains(r#""@type":"BreadcrumbList""#));
    // The share card is versioned by the row's clock, in milliseconds.
    assert!(rich.body.contains(&format!(
        r#"<meta property="og:image" content="{canonical}/opengraph-image-k2cx9c?v=1770721933456">"#
    )));
    assert!(rich.body.contains(r#"<h1 class="meme-detail-title-title"#));
    assert!(!rich.body.contains("아직 정리 중인 문서예요"));

    assert_eq!(thin.status, StatusCode::OK);
    assert!(
        thin.body
            .contains(r#"<meta name="robots" content="noindex, follow">"#)
    );
    assert!(
        !thin.body.contains(r#""@type":"WebPage""#),
        "a thin document is not a finished entry"
    );
    assert!(thin.body.contains(r#""@type":"BreadcrumbList""#));
    assert!(thin.body.contains("아직 정리 중인 문서예요"));
    assert!(thin.body.contains("출처 확인 중 · 정보가 바뀔 수 있어요."));
}

#[tokio::test]
async fn meme_db_dictionary_quote_renders_without_adding_content_depth() {
    const PATH: &str = "/memes/pt000002-axum-page-thin";
    const TITLE: &str = "사전에서 확인한 뜻";
    const LINK: &str = "https://opendict.korean.go.kr/dictionary/view?sense_no=910000001";
    const FLAG: &str = "MEME_OPENDICT_CITATIONS_ENABLED";
    let memes = TestMemes::lock().await;
    memes.insert().await;
    // Editorial score meets the gate but the 242 prose characters fall short.
    run_sql(
        &memes.db,
        vec![
            format!(
                "update memes set moderation_status = 'approved',
                        description = repeat('가', 200), origin = repeat('나', 40),
                        usage_examples = '[{{\"situation\":\"때\",\"text\":\"말\"}}]'::jsonb
                  where short_id = '{THIN}'"
            ),
            format!(
                "insert into meme_sources (meme_id, platform, source_url, title)
                 select id, '기사', url, '테스트 출처' from memes,
                        unnest(array['https://news.example.org/a', 'https://news.example.org/b']) as url
                  where short_id = '{THIN}'"
            ),
        ],
    )
    .await;
    let enabled = app(&database_url(), &[(FLAG, "true")]).await;
    let without_row = get(enabled, PATH, &[]).await;

    // Synthetic quotation. Long enough to move the prose count if it leaks
    // into the gate, with no statement borrowed from a real dictionary.
    let definition = format!("합성 <뜻풀이>. {}", "가상의 정의가 이어집니다. ".repeat(30));
    run_sql(
        &memes.db,
        vec![format!(
            "insert into public.meme_opendict_citations
                 (meme_id, search_term, headword, target_code, sense_no, definition,
                  part_of_speech, dictionary_url, category, fetched_at, license)
             select id, '합성 어휘', '합성 어휘', 910000001, 1, '{definition}',
                    '명사', '{LINK}', '일반어', now(), 'CC BY-SA 2.0 KR'
             from memes where short_id = '{THIN}'"
        )],
    )
    .await;
    let with_row = get(enabled, PATH, &[]).await;
    let disabled = app(&database_url(), &[(FLAG, "false")]).await;
    let flag_off = get(disabled, PATH, &[]).await;
    let sitemap = get(enabled, "/sitemap.xml", &[]).await;
    memes.remove().await;

    for page in [&without_row, &with_row, &flag_off] {
        assert_eq!(page.status, StatusCode::OK);
        assert!(
            page.body
                .contains(r#"<meta name="robots" content="noindex, follow">"#)
        );
        assert!(page.body.contains("아직 정리 중인 문서예요"));
        assert!(!page.body.contains(r#""@type":"WebPage""#));
        assert!(!page.body.contains(r#""citation":"#));
    }
    assert!(!without_row.body.contains(TITLE));
    assert!(!flag_off.body.contains(TITLE));
    assert!(with_row.body.contains(TITLE));
    assert!(
        with_row
            .body
            .contains(&format!(r#"<blockquote cite="{LINK}""#))
    );
    assert!(with_row.body.contains("합성 &lt;뜻풀이&gt;. "));
    assert!(with_row.body.contains("출처: 국립국어원 우리말샘 · "));
    assert!(
        with_row
            .body
            .contains("https://creativecommons.org/licenses/by-sa/2.0/kr/")
    );
    assert!(with_row.body.contains("사전 원문"));
    assert_eq!(sitemap.status, StatusCode::OK);
    assert!(!sitemap.body.contains(PATH));

    // With only the citation section removed, the rest of the page is
    // identical, including original prose and the index/ads metadata.
    let section_start = with_row
        .body
        .find(r#"<section aria-labelledby="meme-opendict-title""#)
        .unwrap();
    let section_end = section_start
        + with_row.body[section_start..].find("</section>").unwrap()
        + "</section>".len();
    let mut without_citation = with_row.body;
    without_citation.replace_range(section_start..section_end, "");
    assert_eq!(without_citation, flag_off.body);
}

#[tokio::test]
async fn meme_db_other_keys_redirect_once_and_a_missing_meme_is_a_404() {
    let memes = TestMemes::lock().await;
    memes.insert().await;
    let app = app(&database_url(), &[]).await;
    let bare = get(app, "/memes/pt000001?ref=x", &[]).await;
    let lowercase = get(app, "/memes/pt000001-axum-page-rich%20%eb%b0%88", &[]).await;
    let missing = get(app, "/memes/zzzzzzzz-nothing", &[]).await;
    let head = client()
        .request(
            Request::builder()
                .method("HEAD")
                .uri(format!("http://{app}/memes/zzzzzzzz-nothing"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("response");
    memes.remove().await;

    let canonical = "/memes/pt000001-axum-page-rich%20%EB%B0%88";
    assert_eq!(bare.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        bare.header("location"),
        Some(format!("{canonical}?ref=x").as_str())
    );
    assert_eq!(
        bare.header("refresh"),
        Some(format!("0;url={canonical}?ref=x").as_str())
    );
    assert_eq!(bare.header("content-language"), Some("ko"));
    // As from proxy.ts: the site headers, but no Vary and no Content-Type.
    assert_eq!(bare.header("x-memecatch-release-sha"), Some("abc123"));
    assert_eq!(bare.header("vary"), None);
    assert_eq!(bare.header("content-type"), None);
    assert_eq!(lowercase.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(lowercase.header("location"), Some(canonical));

    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert!(
        missing
            .body
            .contains("<title>이 밈은 아직 없어요 | 밈캐치</title>")
    );
    assert!(
        missing
            .body
            .contains(r#"<meta name="robots" content="noindex, follow">"#)
    );
    assert!(!missing.body.contains(r#"rel="canonical""#));
    assert!(missing.body.contains("이 밈은... 아직 없네요"));
    assert_eq!(head.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn media_and_editorial_memes_are_native() {
    let memes = TestMemes::lock().await;
    memes.insert().await;
    let native = app(&database_url(), &[]).await;
    let with_media = get(native, "/memes/pt000003-axum-page-media", &[]).await;
    // An editorial meme renders without a row; an alias of one does not.
    let curated = get(native, "/memes/jkm2022k", &[]).await;
    let alias = get(native, "/memes/cssqxwmb", &[]).await;
    // With the community on, the reaction bar and the comments are drawn.
    let community = app(
        &database_url(),
        &[("NEXT_PUBLIC_COMMUNITY_ENABLED", "true")],
    )
    .await;
    let community_on = get(community, "/memes/pt000003-axum-page-media", &[]).await;
    memes.remove().await;

    assert_eq!(with_media.status, StatusCode::OK);
    assert!(with_media.body.contains(r#"aria-label="대표 콘텐츠""#));
    assert_eq!(curated.status, StatusCode::OK);
    assert!(curated.body.contains("중요한 건 꺾이지 않는 마음 (중꺾마)"));
    assert!(curated.body.contains(
        r#"<link rel="canonical" href="https://memes.example/memes/jkm2022k-jung-kkuk-ma">"#
    ));
    assert_eq!(alias.status, StatusCode::NOT_FOUND);
    assert_eq!(community_on.status, StatusCode::OK);
    // The heading's label follows its icon (`kit::lead`).
    assert!(
        community_on
            .body
            .contains(r#"<h2 id="reaction-bar-title" class="text-lg font-bold">"#)
    );
    assert!(community_on.body.contains("이 밈, 어땠어요?</span></h2>"));
    assert!(
        community_on
            .body
            .contains(r#"<section aria-label="댓글" class="space-y-4" data-comments="#)
    );
    assert!(!community_on.body.contains("댓글은 곧 열려요"));
    assert!(!with_media.body.contains("reaction-bar-title"));
    // No "coming soon" block while the community is closed.
    assert!(!with_media.body.contains("댓글은 곧 열려요"));
}

/// `NEXT_PUBLIC_SUBMISSIONS_OPEN=false`, as the server image now gets it from
/// deploy/build.env: the endpoint answers what the action answers (before it
/// reads the body or the session), and the meme document stays native with
/// the contribution form hidden, as `MemeContribute` hides it, even with the
/// contribution route switched off.
#[tokio::test]
async fn closed_submissions_close_the_endpoint_and_hide_the_form() {
    let memes = TestMemes::lock().await;
    memes.insert().await;
    let closed = [("NEXT_PUBLIC_SUBMISSIONS_OPEN", "false")];
    let open_app = app(&database_url(), &[]).await;
    let closed_app = app(&database_url(), &closed).await;

    let open_page = get(open_app, "/memes/pt000003-axum-page-media", &[]).await;
    assert_eq!(open_page.status, StatusCode::OK);
    assert!(open_page.body.contains("data-contribute"));
    for app in [closed_app] {
        let page = get(app, "/memes/pt000003-axum-page-media", &[]).await;
        assert_eq!(page.status, StatusCode::OK);
        assert!(page.body.contains(r#"aria-label="대표 콘텐츠""#));
        assert!(!page.body.contains("data-contribute"));
        assert!(!page.body.contains("이 문서에 출처·예문 보태기"));
    }

    let request = Request::builder()
        .method("POST")
        .uri(format!("http://{closed_app}/api/memes/contribution"))
        .header("origin", SITE_URL)
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"memeId":"a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11","kind":"example","situation":"a","text":"b"}"#,
        ))
        .unwrap();
    let response = client().request(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(
        body,
        serde_json::json!({
            "ok": false,
            "error": "closed",
            "message": "지금은 제보를 잠시 받지 않고 있어요."
        })
    );
    // `submitMemeWithAttachment` answers the same before it reads the form.
    let request = Request::builder()
        .method("POST")
        .uri(format!("http://{closed_app}/api/submit"))
        .header("origin", SITE_URL)
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":"우당탕"}"#))
        .unwrap();
    let response = client().request(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(
        body["formError"],
        "지금은 제보를 받지 않아요. 조금만 기다려 주세요"
    );
    assert_eq!(body["status"], "error");
    memes.remove().await;
}

#[tokio::test]
async fn about_renders_without_the_catalog_and_links_assets_that_never_change() {
    // No database: the page says so in its copy instead of failing.
    let app = app(UNUSED_DATABASE_URL, &[("NEXT_PUBLIC_GA_ID", "G-TEST")]).await;

    let about = get(app, "/about", &[("sec-fetch-mode", "navigate")]).await;
    assert_eq!(about.status, StatusCode::OK);
    assert!(
        about
            .body
            .contains("1990년대부터오늘까지 공개된 한국 밈을 기록하고 있습니다.")
    );
    assert!(
        about
            .body
            .contains(r#"<script async src="https://www.googletagmanager.com/gtag/js?id=G-TEST">"#)
    );

    let asset = |marker: &str| {
        let (_, rest) = about.body.split_once(marker).expect("an asset link");
        rest.split_once('"').expect("a closing quote").0.to_owned()
    };
    let css = get(app, &asset(r#"rel="stylesheet" href=""#), &[]).await;
    let js = get(app, &asset(r#"<script defer src=""#), &[]).await;

    for (reply, content_type) in [
        (&css, "text/css; charset=utf-8"),
        (&js, "text/javascript; charset=utf-8"),
    ] {
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.header("content-type"), Some(content_type));
        assert_eq!(
            reply.header("cache-control"),
            Some("public, max-age=31536000, immutable")
        );
    }
    assert!(css.body.contains(".max-w-site"));
    // A name from another build is not ours to answer.
}

/// `PLAN.md` C3-1: the discovery index (every indexable id) narrows a scan of
/// the catalog. As `m.id = any(...)` that is a linear search of the id list
/// for each row a scan filters, and Postgres's generic plan of the prepared
/// statement casts the list again on each: 0.8 to 2.4 s per meme page at
/// production size. `id_in` is a semi-join: the same rows in the same order,
/// with no such filter in any plan.
#[tokio::test]
async fn an_id_list_narrows_a_scan_with_a_semi_join_not_a_filter_per_row() {
    const ROWS: usize = 2_000;
    let memes = TestMemes::lock().await;
    run_sql(
        &memes.db,
        vec![format!(
            "insert into memes (short_id, slug, title, category, moderation_status, trend_score)
             select 'pq' || lpad(g::text, 6, '0'), '{SLUG_PREFIX}scan-' || g, '밈 ' || g,
                    (array['phrase', 'image'])[1 + g % 2]::meme_category, 'approved', g % 97
               from generate_series(1, {ROWS}) g"
        )],
    )
    .await;
    let id_in = memecatch_server::pages::meme_card::id_in("string_to_array($1, ',')::uuid[]");
    let read = |condition: String| {
        let db = memes.db.clone();
        async move {
            db.with_identity(&DbIdentity::anon(), IdentityOptions::default(), |tx| {
                Box::pin(async move {
                    sqlx::raw_sql("set local plan_cache_mode = force_generic_plan")
                        .execute(&mut *tx)
                        .await?;
                    let ids: String = sqlx::query_scalar(
                        "select string_agg(id::text, ',') from memes where slug like 'axum-page-scan-%'",
                    )
                    .fetch_one(&mut *tx)
                    .await?;
                    let sql = format!(
                        "select m.id::text from public.memes m where {condition} \
                         and m.category::text = $2 order by m.trend_score desc, m.id desc limit 240"
                    );
                    let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.clone()))
                        .bind(&ids)
                        .bind("phrase")
                        .fetch_all(&mut *tx)
                        .await?;
                    // The plan of the prepared statement, as a pooled
                    // connection runs it once Postgres goes generic.
                    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("prepare c3_scan(text, text) as {sql}")))
                        .execute(&mut *tx)
                        .await?;
                    let plan: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                        "explain execute c3_scan('{ids}', 'phrase')"
                    )))
                    .fetch_all(&mut *tx)
                    .await?;
                    sqlx::raw_sql("deallocate c3_scan").execute(&mut *tx).await?;
                    let plan = plan.join("\n");
                    Ok::<_, sqlx::Error>((rows, plan))
                })
            })
            .await
            .expect("read")
        }
    };
    let (before, before_plan) =
        read("m.id = any(string_to_array($1, ',')::uuid[])".to_owned()).await;
    let (after, plan) = read(id_in).await;
    memes.remove().await;

    assert_eq!(before.len(), 240);
    assert_eq!(after, before, "the same rows in the same order");
    assert!(before_plan.contains("(id = ANY ("), "{before_plan}");
    assert!(
        !plan.contains("(id = ANY ("),
        "no linear search of the id list per row: {plan}"
    );
}
