//! Lane L1 (03-tasks.md "L1 — 밈 상세", 02 §6.2): the meme document and its
//! translations over HTTP, against `tests/fixtures/renewal_l1_seed.sql`.
//!
//! Needs the test database: `export DATABASE_URL="$(scripts/test-db.sh up)"`.
//! The seed's rows have slugs and tag names that start with `renewal-l1-`;
//! each test plants them and deletes them again before asserting.

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::LazyLock;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::get as route_get;
use common::{Reply, config, database_url, spawn_app, spawn_router};
use memecatch_server::AppState;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use memecatch_server::pages::meme_detail::{self, edition, merge::Merges};
use tokio::sync::{Mutex, MutexGuard};

const SITE_URL: &str = "https://memes.example";
const REVIEWER: &str = include_str!("fixtures/r1_reviewer.sql");
const SEED: &str = include_str!("fixtures/renewal_l1_seed.sql");
const CLEAN: &str = "delete from public.memes where slug like 'renewal-l1-%';
                     delete from public.media_sources where external_id = 'rl1ads00001';
                     delete from public.tags where name like 'renewal-l1-%';";

const MAIN: &str = "/memes/rl1main1-renewal-l1-main";
const DUP: &str = "/memes/rl1dup01-renewal-l1-dup";
const EARLY: &str = "/memes/rl1early-renewal-l1-early";
const ART: &str = "/memes/rl1art01-renewal-l1-art";
const ART_PRIVATE: &str = "/memes/rl1art02-renewal-l1-art-private";
const SOLO: &str = "/memes/rl1solo1-renewal-l1-solo";
const RED: &str = "/memes/rl1red01-renewal-l1-red";

/// The tests of this binary share the seed's rows.
static SEEDED: Mutex<()> = Mutex::const_new(());

struct Seed {
    db: Db,
    _lock: MutexGuard<'static, ()>,
}

async fn as_service_role(db: &Db, sql: String) {
    let result: Result<(), sqlx::Error> = db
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
    result.expect("test sql");
}

impl Seed {
    async fn plant() -> Self {
        let lock = SEEDED.lock().await;
        let db = Db::connect_lazy(&database_url(), 1).expect("database url");
        // Only the login role may write auth.users.
        sqlx::raw_sql(REVIEWER)
            .execute(db.pool())
            .await
            .expect("insert the reviewer");
        as_service_role(&db, format!("{CLEAN}\n{SEED}")).await;
        Self { db, _lock: lock }
    }

    /// Three real uses more for every meme but `rl1solo1`: what the indexing
    /// rule asks for.
    async fn with_records(self) -> Self {
        as_service_role(
            &self.db,
            "update public.memes set usage_examples = usage_examples || (
               select jsonb_agg(jsonb_build_object('situation', '기사', 'text', title || ' 쓰임 ' || n,
                        'place', '테스트 신문', 'reuse_note', '무대의 인사말을 경기장 환영 문구로 바꿨다.', 'source_url', 'https://news.example.org/' || short_id || '/' || n,
                        'observed_on', '2026-05-0' || n))
                 from generate_series(1, 3) n)
              where slug like 'renewal-l1-%' and short_id <> 'rl1solo1';
             update public.meme_translations t set status = 'reviewed', source_updated_at = m.updated_at
               from public.memes m where m.id = t.meme_id and m.short_id = 'rl1main1'"
                .to_owned(),
        )
        .await;
        self
    }

    /// Call before the assertions, so that a failing one leaves nothing behind.
    async fn remove(self) {
        as_service_role(&self.db, CLEAN.to_owned()).await;
    }
}

async fn app(extra: &[(&str, &str)]) -> SocketAddr {
    let base = [
        ("NEXT_PUBLIC_SITE_URL", SITE_URL),
        ("RELEASE_SHA", "abc123"),
        ("NEXT_PUBLIC_COMMUNITY_ENABLED", "false"),
        ("NEXT_PUBLIC_SUBMISSIONS_OPEN", "true"),
    ];
    spawn_app(config(&database_url(), &[extra, &base[..]].concat())).await
}

async fn get(app: SocketAddr, path: &str) -> Reply {
    common::get(app, path).await
}

/// The `<main>` element of a page.
fn main_of(body: &str) -> &str {
    let start = body.find("<main").expect("a main element");
    let end = body[start..].find("</main>").expect("main closes") + start;
    &body[start..end]
}

/// Removes every `<{tag} …>…</{tag}>` block.
fn without(html: &str, tag: &str) -> String {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut out = String::new();
    let mut rest = html;
    while let Some(start) = rest.find(&open) {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find(&close)
            .map_or("", |end| &rest[start + end + close.len()..]);
    }
    out.push_str(rest);
    out
}

/// The text a reader sees in `<main>`: no scripts, no templates, no tags.
fn visible_text(body: &str) -> String {
    let html = without(&without(main_of(body), "script"), "template");
    let mut text = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push('\n');
            }
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

/// The sentences of a text and how often each one appears.
fn sentence_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for sentence in text.split(['.', '?', '!', '。', '\n']) {
        let sentence = sentence.trim();
        if sentence.chars().count() >= 8 {
            *counts.entry(sentence.to_owned()).or_insert(0) += 1;
        }
    }
    counts
}

/// The `data-detail-order` values of a page, in page order.
fn block_order(body: &str) -> Vec<&str> {
    main_of(body)
        .split(r#"data-detail-order=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[tokio::test]
async fn no_sentence_repeats_three_times() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let main = get(app, MAIN).await;
    let dup = get(app, DUP).await;
    seed.remove().await;

    for page in [&main, &dup] {
        assert_eq!(page.status, StatusCode::OK);
        let counts = sentence_counts(&visible_text(&page.body));
        let worst = counts.iter().max_by_key(|(_, count)| **count);
        assert!(
            worst.is_none_or(|(_, count)| *count <= 2),
            "repeated: {worst:?}"
        );
    }
    // The caution and the usage note are each said once.
    let text = visible_text(&main.body);
    assert_eq!(text.matches("불평으로 들릴 수 있으니").count(), 1);
    assert_eq!(text.matches("피곤함을 가볍게 알릴 때").count(), 1);
}

#[tokio::test]
async fn removed_template_phrases_are_absent() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let pages = [
        get(app, MAIN).await,
        get(app, DUP).await,
        get(app, EARLY).await,
    ];
    seed.remove().await;

    for page in &pages {
        assert_eq!(page.status, StatusCode::OK);
        for phrase in [
            "메신저 시뮬레이션",
            "추천 활용 예시",
            "모범 용례",
            "트렌드 수명 분석",
            "실전 사용 제안",
            "이 판정의 근거",
            "어디서 써도 될까요",
            "로그인하면 밈캐치를 200%",
            "서지 확인 중",
            "근거 출처 준비 중",
            "이어서 읽을 밈",
            "이 문서가 참고한 자료",
            "아직 정리 중인 문서예요",
        ] {
            assert!(!page.body.contains(phrase), "{phrase}");
        }
    }
}

#[tokio::test]
async fn blocks_render_only_with_data() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let main = get(app, MAIN).await;
    let dup = get(app, DUP).await;
    seed.remove().await;

    // 02 §6.2 order; slots D1 and D2 are empty while ads are off.
    assert_eq!(
        block_order(&main.body),
        [
            "scene",
            "meaning",
            "origin",
            "usage",
            "caution",
            "contexts",
            "sources",
            "editorial",
            "related"
        ]
    );
    // Two levels among the four contexts: four chips. One level: none.
    assert_eq!(
        main_of(&main.body).matches("data-context-signal=").count(),
        4
    );
    assert_eq!(
        main_of(&dup.body).matches("data-context-signal=").count(),
        0
    );
    // The signal says what it rests on, and a use that was seen has its link.
    assert!(main.body.contains("관련 자료 1건"));
    assert!(main.body.contains("공개 기록 1건"));
    assert!(
        main.body
            .contains(r#"href="https://news.example.org/usage-1""#)
    );
    assert!(dup.body.contains("뜻·유래로 판단"));
    assert!(!dup.body.contains("data-usage-records"));
    // An origin that only repeats the meaning is not drawn.
    assert!(main.body.contains(r#"id="meme-origin""#));
    assert!(!dup.body.contains(r#"id="meme-origin""#));
    // Two memes share two tags with rl1main1; one shares them with rl1dup01.
    assert!(main.body.contains(r#"id="related-memes""#));
    assert!(main.body.contains("/memes/rl1rel01-renewal-l1-rel-one"));
    assert!(main.body.contains("/memes/rl1rel02-renewal-l1-rel-two"));
    assert!(!dup.body.contains(r#"id="related-memes""#));
    // No work mapping yet (works.json is T3's): no work block.
    assert!(!main.body.contains(r#"data-detail-order="work""#));
    // The scene names its caption, its channel and the original.
    assert!(
        main.body
            .contains("출연자가 버스 정류장에서 혼잣말하는 장면")
    );
    assert!(main.body.contains("테스트 공식 채널"));
    assert!(main.body.contains("원본에서 보기"));
    // The breadcrumb goes through the category's hub.
    assert!(main.body.contains(r#"<a href="/slang""#));
    // One list of sources, named by publisher or domain, never "Web".
    let sources = main_of(&main.body)
        .split(r#"id="meme-sources""#)
        .nth(1)
        .expect("sources")
        .split("</section>")
        .next()
        .unwrap();
    assert!(sources.contains("테스트 신문"));
    assert!(!sources.contains(">Web<"));
    // The editorial block: byline, first publication, content review.
    assert!(main.body.contains(r#"href="/about#editor""#));
    assert!(main.body.contains("처음 공개 <time"));
    assert!(main.body.contains("내용 검토 <time"));
}

/// Three cited headlines without a reading stay public but out of the index.
#[tokio::test]
async fn records_require_three_sources_and_an_interpreted_reuse() {
    let seed = Seed::plant().await;
    let before = app(&[]).await;
    let (missing, plain_home) = (get(before, "/records").await, get(before, "/ko").await);
    let used = |day: &str| {
        format!(
            r#"{{"situation": "기사 제목", "text": "이른밈 한마디", "place": "테스트 신문", "reuse_note": "첫 인사를 행사명으로 바꿨다.",
                "source_url": "https://news.example.org/{day}", "observed_on": "{day}"}}"#
        )
    };
    let records = ["2021-03-04", "2023-05-06", "2026-07-08"]
        .map(used)
        .join(",");
    as_service_role(
        &seed.db,
        format!(
            "update public.memes set usage_examples = '[{records}]'::jsonb, usage_note = '세 기록 모두 인사로 쓰였다.'
              where short_id = 'rl1early'"
        ),
    )
    .await;
    as_service_role(
        &seed.db,
        format!(
            "update public.memes set usage_examples = (
                select jsonb_agg(e - 'reuse_note') from jsonb_array_elements('[{records}]'::jsonb) e
             ) where short_id = 'rl1solo1'"
        ),
    )
    .await;
    let after = app(&[]).await;
    let held = get(after, SOLO).await;
    let list = get(after, "/records").await;
    let home = get(after, "/ko").await;
    let sitemap = get(after, "/sitemap.xml").await;
    let detail = get(after, EARLY).await;
    seed.remove().await;

    assert_eq!(held.status, StatusCode::OK);
    assert!(held.body.contains("관련 자료 3건"));
    assert!(held.body.contains("noindex, follow"));
    assert!(!held.body.contains("usage-reading"));
    assert!(
        !sitemap
            .body
            .contains(&format!("<loc>{SITE_URL}{SOLO}</loc>"))
    );
    assert!(!main_of(&list.body).contains(SOLO));
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert!(!plain_home.body.contains(r#"href="/records""#));
    assert_eq!(list.status, StatusCode::OK);
    let main = main_of(&list.body);
    assert_eq!(main.matches("data-recorded-meme").count(), 1);
    assert!(main.contains(&format!(r#"href="{EARLY}#meme-usage""#)));
    for text in [
        "기록 3건",
        "2021.03 – 2026.07",
        "상황과 예문은 밈캐치가 지었어요",
    ] {
        assert!(main.contains(text), "{text}");
    }
    // The reading is on the meme's page, not on the list.
    assert!(!main.contains("첫 인사를 행사명으로 바꿨다."));
    assert!(main_of(&detail.body).contains("첫 인사를 행사명으로 바꿨다."));
    assert!(home.body.contains(r#"href="/records""#));
    assert!(detail.body.contains(r#"href="/records""#));
    assert!(
        sitemap
            .body
            .contains(&format!("<loc>{SITE_URL}/records</loc>"))
    );
}

#[tokio::test]
async fn related_has_no_trend_fallback() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let main = get(app, MAIN).await;
    let dup = get(app, DUP).await;
    seed.remove().await;

    // rl1popul is public, of the same category and the most popular, but
    // related to nothing: it is never put in to fill the "관련 밈" row.
    assert_eq!(main.status, StatusCode::OK);
    assert!(main.body.contains(r#"id="related-memes""#));
    assert!(!main.body.contains("rl1popul"));
    assert!(!main.body.contains(r#"id="category-memes""#));
    // A document with no related meme lists its category instead, and says so.
    assert_eq!(dup.status, StatusCode::OK);
    assert!(!dup.body.contains(r#"id="related-memes""#));
    assert!(dup.body.contains(r#"id="category-memes""#));
    assert!(dup.body.contains("/memes/rl1main1-"));
    assert!(!dup.body.contains("/memes/rl1red01-"));
}

#[tokio::test]
async fn date_modified_follows_content_reviewed_at() {
    let seed = Seed::plant().await.with_records().await;
    let app = app(&[]).await;
    let main = get(app, MAIN).await;
    let dup = get(app, DUP).await;
    let early = get(app, EARLY).await;
    // Only `updated_at` changes: the document does not.
    as_service_role(
        &seed.db,
        "update public.memes set updated_at = updated_at + interval '3 days' \
          where short_id = 'rl1dup01'"
            .to_owned(),
    )
    .await;
    let dup_touched = get(app, DUP).await;
    seed.remove().await;

    assert!(
        main.body
            .contains(r#""datePublished":"2026-07-10T00:00:00+00:00""#)
    );
    assert!(
        main.body
            .contains(r#""dateModified":"2026-11-25T16:00:00+00:00""#)
    );
    for page in [&dup, &early] {
        assert!(page.body.contains(r#""@type":"WebPage""#));
        assert!(!page.body.contains("dateModified"));
        assert!(!page.body.contains("내용 검토"));
    }
    assert_eq!(dup.body, dup_touched.body);
}

/// The merge list of `merged_loser_redirects_301_once`.
static MERGES: LazyLock<Merges> = LazyLock::new(|| {
    Merges::parse(
        r#"{"version":1,"decided_at":"2026-12-02","keep_both":[],
            "merges":[{"loser":"rl1loser","winner":"rl1main1","reason":"같은 대상"}]}"#,
    )
    .expect("fixture merge list")
});

#[tokio::test]
async fn merged_loser_redirects_301_once() {
    let seed = Seed::plant().await;
    let state = AppState::new(config(
        &database_url(),
        &[("NEXT_PUBLIC_SITE_URL", SITE_URL)],
    ))
    .expect("app state");
    let mut router = Router::new().route(
        "/memes/{key}",
        route_get(
            |State(state): State<AppState>, request: Request| async move {
                meme_detail::page_with(state, request, &MERGES).await
            },
        ),
    );
    for path in edition::paths() {
        router = router.route(
            &path,
            route_get(
                |State(state): State<AppState>, request: Request| async move {
                    edition::page_with(state, request, &MERGES).await
                },
            ),
        );
    }
    let app = spawn_router(router.with_state(state)).await;
    let korean = get(app, "/memes/rl1loser-renewal-l1-loser?ref=x").await;
    let english = get(app, "/en/memes/rl1loser").await;
    let japanese = get(app, "/ja/memes/rl1loser-old").await;
    let winner = get(app, MAIN).await;
    let english_winner = get(app, "/en/memes/rl1main1-test-meme").await;
    seed.remove().await;

    assert_eq!(korean.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(korean.header("location"), Some(&*format!("{MAIN}?ref=x")));
    // The winner's translation passes the edition gate in English, not in
    // Japanese (249 characters): the Japanese loser goes to the Korean winner.
    assert_eq!(english.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        english.header("location"),
        Some("/en/memes/rl1main1-test-meme")
    );
    assert_eq!(japanese.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(japanese.header("location"), Some(MAIN));
    // Each target answers at once: one redirect, no chain.
    assert_eq!(winner.status, StatusCode::OK);
    assert_eq!(english_winner.status, StatusCode::OK);
}

#[tokio::test]
async fn retired_term_goes_to_its_exact_public_guide_section() {
    let app = app(&[]).await;
    let old = get(app, "/memes/tkcznr2m-old?ref=share&n=1").await;
    assert_eq!(old.status, StatusCode::FOUND);
    assert_eq!(
        old.header("location"),
        Some("/guides/names-inside-communities?ref=share&n=1#guide-part-1")
    );
    let guide = get(app, "/guides/names-inside-communities?ref=share&n=1").await;
    assert_eq!(guide.status, StatusCode::OK);
    assert!(guide.body.contains("id=\"guide-part-1\""));
    assert!(guide.body.contains("탈덕과 휴덕"));
    assert!(guide.body.contains("밈캐치 예문과 풀이"));
    assert!(!guide.body.contains("tkcznr2m"));
    assert_eq!(
        get(app, "/memes/n0tthere").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn former_search_results_have_their_own_explanation_or_an_exact_synonym() {
    let app = app(&[]).await;
    for (term, guide, section, text, source) in [
        (
            "zgtzp2n9",
            "game-chat-boundaries",
            1,
            "리니지에서 ‘쟁’",
            "https://game.donga.com/101040/",
        ),
        (
            "qrmxn8u4",
            "game-chat-boundaries",
            2,
            "리니지 현피",
            "https://www.etnews.com/201205030309",
        ),
        (
            "xcbzdeau",
            "remixing-a-caption",
            6,
            "이게 물로 보이니",
            "https://www.mk.co.kr/news/all/2329885",
        ),
    ] {
        let old = get(app, &format!("/memes/{term}-old?ref=keep")).await;
        assert_eq!(old.status, StatusCode::FOUND);
        let anchor = format!("guide-part-{section}");
        assert_eq!(
            old.header("location"),
            Some(&*format!("/guides/{guide}?ref=keep#{anchor}"))
        );
        let page = get(app, &format!("/guides/{guide}")).await;
        assert_eq!(page.status, StatusCode::OK);
        let (_, part) = main_of(&page.body)
            .split_once(&format!("id=\"{anchor}\""))
            .unwrap();
        let (part, _) = part.split_once("</section>").unwrap();
        assert!(part.contains(text) && part.contains(source) && part.contains("<details>"));
        assert!(!page.body.contains(term));
    }
    assert_eq!(
        meme_detail::merge::merges().winner("8srtgp2b"),
        Some("nxt5edxz")
    );
}

#[tokio::test]
async fn guide_terms_have_a_real_result_on_the_page_and_while_typing() {
    let app = app(&[]).await;
    for (query, expected) in [
        ("리니지 현피 뜻", "game-chat-boundaries#guide-part-2"),
        ("쟁", "game-chat-boundaries#guide-part-1"),
        ("쟁중", "game-chat-boundaries#guide-part-1"),
        ("넌 내가 물로 보이니?", "remixing-a-caption#guide-part-6"),
        ("2% 부족할 때", "remixing-a-caption#guide-part-6"),
        ("메린이", "names-inside-communities#guide-part-2"),
        ("노베이스", "speaking-about-people#guide-part-4"),
    ] {
        let query = url::form_urlencoded::byte_serialize(query.as_bytes()).collect::<String>();
        for prefix in ["/search", "/_axum/search/body"] {
            let page = get(app, &format!("{prefix}?q={query}")).await;
            assert_eq!(page.status, StatusCode::OK);
            assert!(page.body.contains("data-guide-answer"));
            assert!(page.body.contains(&format!("/guides/{expected}")));
            assert!(!page.body.contains("아직 미포착"));
            assert!(!page.body.contains("data-ads="));
        }
    }
}

#[tokio::test]
async fn public_detail_never_shows_card_art() {
    let seed = Seed::plant().await.with_records().await;
    let app = app(&[]).await;
    let public = get(app, ART).await;
    let private = get(app, ART_PRIVATE).await;
    seed.remove().await;

    assert_eq!(public.status, StatusCode::OK);
    assert!(!public.body.contains(r#"name="robots""#));
    assert!(public.body.contains(r#"aria-labelledby="meme-scene""#));
    assert!(!main_of(&public.body).contains("/api/media/meme-card-art/"));
    // A document that is not public keeps the branch that draws the card.
    assert!(
        private
            .body
            .contains(r#"<meta name="robots" content="noindex, follow">"#)
    );
    assert!(main_of(&private.body).contains("/api/media/meme-card-art/"));
}

#[tokio::test]
async fn original_scene_is_a_still_until_played() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let main = get(app, MAIN).await;
    seed.remove().await;

    let main = main_of(&main.body);
    assert!(!main.contains("<iframe"), "no player before a press");
    assert!(main.contains(r#"data-youtube="M7lc1UVf-VE""#));
    assert!(main.contains(r#"data-play-short-id="rl1main1""#));
    assert!(main.contains("https://i.ytimg.com/vi/M7lc1UVf-VE/maxresdefault.jpg"));
    assert!(main.contains(r#"aria-label="테스트밈 장면 재생""#));
    assert!(main.contains("aspect-video"));
}

const UNCONFIRMED: [&str; 7] = [
    "Ratings by context haven't been confirmed yet.",
    "場面別の判定はまだ確認前です。",
    "各场景的判定尚未经过确认。",
    "各情境的判定尚未經過確認。",
    "No reviewed local variant is connected yet.",
    "確認済みの現地バリエーションはまだありません。",
    "目前还没有经过审核的本地变体关联。",
];

#[tokio::test]
async fn edition_has_no_unconfirmed_or_korean_labels() {
    let seed = Seed::plant().await;
    let app = app(&[]).await;
    let pages = [
        get(app, "/en/memes/rl1main1-test-meme").await,
        get(app, "/ja/memes/rl1main1-tesuto-mimu").await,
        get(app, "/zh/memes/rl1main1-ceshi-miyin").await,
        get(app, "/zh-tw/memes/rl1main1-ceshi-miyin-tw").await,
    ];
    seed.remove().await;

    for page in &pages {
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        for phrase in UNCONFIRMED {
            assert!(!page.body.contains(phrase), "{phrase}");
        }
        assert!(!page.body.contains("나무위키"));
    }
    assert!(pages[0].body.contains("Namu Wiki"));
    assert!(pages[1].body.contains("ナムウィキ"));
    assert!(pages[2].body.contains("纳木维基"));
    assert!(pages[3].body.contains("納木維基"));
}

#[tokio::test]
async fn edition_noindex_below_localized_gate() {
    let seed = Seed::plant().await.with_records().await;
    let app = app(&[]).await;
    let korean = get(app, MAIN).await;
    let japanese = get(app, "/ja/memes/rl1main1-tesuto-mimu").await;
    let chinese = get(app, "/zh/memes/rl1main1-ceshi-miyin").await;
    seed.remove().await;

    // 249 characters of Japanese prose: served, not indexed.
    assert_eq!(japanese.status, StatusCode::OK);
    assert!(
        japanese
            .body
            .contains(r#"<meta name="robots" content="noindex, follow">"#)
    );
    assert!(!japanese.body.contains(r#""@type":"WebPage""#));
    // 250 characters of Chinese prose: indexed.
    assert_eq!(chinese.status, StatusCode::OK);
    assert!(!chinese.body.contains(r#"name="robots""#));
    // hreflang pairs only the translations that pass; x-default is Korean.
    assert!(korean.body.contains(r#"hreflang="en""#));
    assert!(korean.body.contains(r#"hreflang="zh-Hans""#));
    assert!(korean.body.contains(r#"hreflang="zh-Hant""#));
    assert!(!korean.body.contains(r#"hreflang="ja""#));
    assert!(korean.body.contains(&format!(
        r#"<link rel="alternate" hreflang="x-default" href="{SITE_URL}{MAIN}">"#
    )));
    assert!(!chinese.body.contains(r#"hreflang="ja""#));
}

#[tokio::test]
async fn ad_slots_follow_eligibility() {
    let seed = Seed::plant().await.with_records().await;
    let app = app(&[
        ("ADS_LOADER", "on"),
        ("ADS_SLOTS", "on"),
        ("ADSENSE_SLOT_INARTICLE", "1111111111"),
        ("ADSENSE_SLOT_DISPLAY", "2222222222"),
        ("NEXT_PUBLIC_ADSENSE_CLIENT", "ca-pub-5744832247312120"),
        ("ADSENSE_AUTO_ADS_ENABLED", "true"),
        ("NODE_ENV", "production"),
    ])
    .await;
    let main = get(app, MAIN).await;
    let red = get(app, RED).await;
    let private = get(app, ART_PRIVATE).await;
    let unrecorded = get(app, SOLO).await;
    let list = get(app, "/memes").await;
    let sitemap = get(app, "/sitemap.xml").await;
    // Use a private fixture id so a test never grants rights to a real video.
    as_service_role(&seed.db, r#"
      update public.meme_contents set content_id='rl1ads00001', url='https://www.youtube.com/watch?v=rl1ads00001'
       where meme_id=(select id from public.memes where short_id='rl1main1') and content_id='M7lc1UVf-VE';
      with s as (
       insert into public.media_sources (platform, external_id, canonical_url, embeddable, made_for_kids, public_status, last_checked_at)
       values ('youtube','rl1ads00001','https://www.youtube.com/watch?v=rl1ads00001',true,false,'public',now())
       returning id
      )
      insert into public.meme_media (meme_id, source_id, rights_basis, review_state, reviewed_at)
      select m.id, s.id, 'creator_permission', 'approved', now() from s, public.memes m where m.short_id='rl1main1';
    "#.to_owned()).await;
    let cleared = get(app, MAIN).await;
    as_service_role(
        &seed.db,
        "update public.media_sources set made_for_kids=true where external_id='rl1ads00001';"
            .to_owned(),
    )
    .await;
    let children = get(app, MAIN).await;
    seed.remove().await;

    // Without three real uses a document is read on the site, not indexed.
    let noindex = r#"<meta name="robots" content="noindex, follow""#;
    let listed = |path: &str| {
        sitemap
            .body
            .contains(&format!("<loc>{SITE_URL}{path}</loc>"))
    };
    assert_eq!(unrecorded.status, StatusCode::OK);
    assert!(unrecorded.body.contains(noindex) && !listed(SOLO));
    assert!(list.body.contains(SOLO));
    assert!(!main.body.contains(noindex) && listed(MAIN));

    // This video has no document-specific permission record. Its article
    // stays indexed and playable, but even explicit slot flags must not
    // send an ad request. Explicit approval opens the gate until a safety change.
    assert!(main.body.contains("M7lc1UVf-VE"));
    for page in [&main, &red, &private, &unrecorded, &children] {
        assert!(!page.body.contains("data-ads="));
        assert!(!page.body.contains("adsbygoogle"));
    }
    assert!(cleared.body.contains("data-ads="));
    assert!((1..=2).contains(&main_of(&cleared.body).matches("adsbygoogle").count()));
    assert!(children.body.contains("rl1ads00001"));
}
/// A reviewed text edition keeps the existing canonical path and source
/// controls. A withdrawn citation must retire the feature on all surfaces.
#[tokio::test]
async fn editorial_edition_requires_its_live_source_and_never_renders_a_player() {
    let seed = Seed::plant().await;
    let path = "/memes/m9qmrhxz-renewal-l1-early";
    as_service_role(&seed.db, r#"
      update public.memes set short_id='m9qmrhxz', title='대장금 홍시',
             published_at='2025-02-01', content_reviewed_at='2026-10-01',
             usage_examples='[
               {"situation":"답례로 보낸 귤 상자에 다른 것이 들었느냐는 의혹 제기를 비판함","text":"쓰임 하나","source_url":"https://news.tf.co.kr/read/ptoday/1737942.htm","observed_on":"2018-11-12"},
               {"situation":"억울한 추궁의 예로 들며 은행권을 향한 독과점 비판에 반박함","text":"쓰임 둘","source_url":"https://www.ajunews.com/view/20240216085722252","observed_on":"2024-02-19"},
               {"situation":"세 번째 인용","text":"쓰임 셋","source_url":"https://news.example.org/third","observed_on":"2023-01-15"}
             ]'::jsonb
       where short_id='rl1early';
      insert into public.meme_sources(meme_id,platform,source_url,title)
      select id,'Web','https://www.khan.co.kr/article/200511231537301','음식 기사'
        from public.memes where slug='renewal-l1-early';
    "#.into()).await;
    let current = app(&[]).await;
    let detail = get(current, path).await;
    let home = get(current, "/ko").await;
    let results = get(current, "/search?q=%ED%99%8D%EC%8B%9C").await;
    let map = get(current, "/sitemap.xml").await;
    as_service_role(&seed.db, "update public.meme_sources set hidden_from_public=true
        where meme_id=(select id from public.memes where slug='renewal-l1-early') and source_url='https://www.khan.co.kr/article/200511231537301';".into()).await;
    let changed = app(&[]).await;
    let fallback = get(changed, path).await;
    let changed_home = get(changed, "/ko").await;
    seed.remove().await;

    assert_eq!(detail.status, StatusCode::OK);
    assert!(
        detail
            .body
            .contains(&format!(r#"rel="canonical" href="{SITE_URL}{path}""#))
    );
    let main = main_of(&detail.body);
    for part in [
        r#"data-essay="m9qmrhxz""#,
        "data-essay-compare",
        "id=\"meme-sources\"",
        "id=\"meme-usage\"",
        "data-save-meme",
        "data-share=",
        "https://www.ajunews.com/view/20240216085722252",
    ] {
        assert!(main.contains(part), "expected {part}");
    }
    for blocked in [
        "data-ad-placement",
        "data-ads=",
        "<iframe",
        "data-detail-order=\"scene\"",
        "data-embed=",
        "<video",
    ] {
        assert!(!detail.body.contains(blocked), "unexpected {blocked}");
    }
    for page in [&home, &results] {
        assert!(page.body.contains(&format!(r#"href="{path}""#)));
        assert!(page.body.contains("장금이는 맛을 말했는데"));
    }
    assert!(map.body.contains(&format!("<loc>{SITE_URL}{path}</loc>")));
    assert_eq!(fallback.status, StatusCode::OK);
    assert!(!fallback.body.contains("data-essay="));
    assert!(!changed_home.body.contains("장금이는 맛을 말했는데"));
}
