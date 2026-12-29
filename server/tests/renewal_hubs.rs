//! L3 of the renewal (docs/adsense/renewal-2026-12/03-tasks.md): the home,
//! 「이번 주 밈」, the category hubs, the timeline, the closed pages and the
//! navigation, over HTTP.
//!
//! Needs the test database: `export DATABASE_URL="$(scripts/test-db.sh up)"`.
//! The tests insert one public meme whose short id is an item of the
//! weekly issue under test (slug `axum-hub-…`), with a reviewed English translation,
//! and delete it again before asserting.

mod common;

use std::net::SocketAddr;

use axum::http::StatusCode;
use common::session::{AUTH_TABLES, create_user};
use common::{Reply, config, database_url, get, spawn_app};
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use memecatch_server::pages::weekly;
use tokio::sync::{Mutex, MutexGuard};

const SITE_URL: &str = "https://memes.example";
const PREFIX: &str = "axum-hub-";
/// The second item of `data/editorial/weekly/2026-w49.json`.
const ITEM: &str = "qzn5gs9f";
const ISSUE: &str = include_str!("../../data/editorial/weekly/2026-w49.json");
/// Words a hub must never say (02-plan §6.9, 03-tasks L3).
const EMPTY_COPY: [&str; 8] = [
    "아직 없어요",
    "곧 열려요",
    "집계 중",
    "자동으로 모았어요",
    "가져오고 있어요",
    "0일 연속",
    "○○",
    "표본 적음",
];
/// Pages the renewal closed: kept, `noindex`, linked from nowhere.
const CLOSED: [&str; 5] = ["/community", "/rankings", "/news", "/quiz", "/studio"];

static TABLE: Mutex<()> = Mutex::const_new(());

async fn app() -> SocketAddr {
    spawn_app(config(
        &database_url(),
        &[
            ("NEXT_PUBLIC_SITE_URL", SITE_URL),
            ("RELEASE_SHA", "abc123"),
            ("NEXT_PUBLIC_COMMUNITY_ENABLED", "false"),
        ],
    ))
    .await
}

async fn run(db: &Db, sql: String) {
    let result: Result<(), sqlx::Error> = db
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                        .execute(&mut *tx)
                        .await?;
                    Ok(())
                })
            },
        )
        .await;
    result.expect("test sql");
}

/// The seeded meme, removed again by `remove`. Holds the table lock.
struct Seed {
    db: Db,
    _lock: MutexGuard<'static, ()>,
}

impl Seed {
    async fn plant() -> Self {
        Self::for_item(ITEM).await
    }

    async fn for_item(item: &str) -> Self {
        assert!(item.len() == 8 && item.bytes().all(|b| b.is_ascii_alphanumeric()));
        let lock = TABLE.lock().await;
        let db = Db::connect_lazy(&database_url(), 2).expect("database url");
        sqlx::raw_sql(sqlx::AssertSqlSafe(AUTH_TABLES))
            .execute(db.pool())
            .await
            .expect("auth tables");
        let user = create_user(db.pool()).await;
        let description = "가".repeat(400);
        let origin = "2026년 11월 음악 방송의 무대 직전 장면에서 나온 말로, 이후 여러 공식 계정이 받아 쓰면서 퍼졌습니다.";
        let examples = r#"[{"situation": "단톡", "text": "예문 하나"}, {"situation": "댓글", "text": "예문 둘"}]"#;
        run(
            &db,
            format!(
                "delete from memes where slug like '{PREFIX}%';
                 insert into memes (short_id, slug, title, summary, description, origin, usage_examples,
                                    category, origin_year, safety_level, moderation_status, published_at, updated_at)
                 values ('{item}', '{PREFIX}louder', '허브 테스트 밈', '무대 앞 한마디', '{description}', '{origin}',
                         '{examples}'::jsonb, 'phrase', 2026, 'green', 'approved',
                         '2026-11-20T03:04:05.678Z', '2026-11-21T11:12:13.456Z');
                 insert into meme_sources (meme_id, platform, source_url, title)
                 select id, '기사', url, '출처 제목' from memes,
                        unnest(array['https://news.example.org/a', 'https://news.example.net/b']) as url
                  where short_id = '{item}';
                 -- A YouTube scene: the publication rule (02 §4.2 V) lists nothing without one.
                 insert into meme_contents (meme_id, type, platform, content_id, url, availability, moderation_status)
                 select id, 'video', 'YouTube', 'hubTest0001', 'https://www.youtube.com/watch?v=hubTest0001',
                        'unchecked', 'approved'
                   from memes where short_id = '{item}';
                 insert into meme_market_profiles (meme_id, market_code, language_tag, role, local_title,
                                                   review_state, reviewed_at, reviewed_by)
                 select id, 'KR', 'ko', 'origin', title, 'reviewed', now(), '{user}'
                   from memes where short_id = '{item}';
                 insert into meme_translations (meme_id, locale, localized_slug, title, summary, description, origin,
                                                status, source_updated_at, provider, model, reviewed_at, reviewed_by)
                 select id, 'en', 'louder-test', 'Louder test', 'A word before the stage',
                        repeat('An English description of the meme. ', 12), 'It came from a music show in November 2026.',
                        'reviewed', updated_at, 'test', 'test', now(), '{user}'
                   from memes where short_id = '{item}';",
                user = user.id
            ),
        )
        .await;
        Self { db, _lock: lock }
    }

    async fn remove(self) {
        run(
            &self.db,
            format!("delete from memes where slug like '{PREFIX}%'"),
        )
        .await;
    }
}

/// `body` without the elements that start with `open` and end with `close`.
fn without(body: &str, open: &str, close: &str) -> String {
    let mut kept = String::new();
    let mut rest = body;
    while let Some(start) = rest.find(open) {
        kept.push_str(&rest[..start]);
        rest = rest[start..]
            .find(close)
            .map_or("", |end| &rest[start + end + close.len()..]);
    }
    kept.push_str(rest);
    kept
}

/// The text a reader sees: no scripts, templates or tags.
fn visible_text(body: &str) -> String {
    let body = without(body, "<script", "</script>");
    let body = without(&body, "<template", "</template>");
    let mut plain = String::new();
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                plain.push(' ');
            }
            _ if !in_tag => plain.push(c),
            _ => {}
        }
    }
    plain
}

/// The longest run of Hangul syllables, counting through the spaces of a
/// sentence.
fn longest_korean_run(text: &str) -> usize {
    let (mut longest, mut run) = (0, 0);
    for c in text.chars() {
        if ('가'..='힣').contains(&c) {
            run += 1;
            longest = longest.max(run);
        } else if c != ' ' {
            run = 0;
        }
    }
    longest
}

fn links_to(body: &str, path: &str) -> bool {
    body.contains(&format!(r#"href="{path}""#)) || body.contains(&format!(r#"href="{path}/"#))
}

/// The page's own content: its `<main>`, without the frame around it.
fn main_of(body: &str) -> &str {
    let start = body.find("<main").expect("a main element");
    let end = body.rfind("</main>").expect("its end");
    &body[start..end]
}

/// A phrase card drawn as an image: the art `/api/media/meme-card-art/…`.
const TEXT_CARD: &str = "/api/media/meme-card-art/";

fn noindex(reply: &Reply) -> bool {
    reply
        .body
        .contains(r#"<meta name="robots" content="noindex, follow">"#)
}

#[tokio::test]
async fn hubs_db_have_no_empty_or_loading_copy() {
    let seed = Seed::plant().await;
    let app = app().await;
    let mut replies = Vec::new();
    for path in [
        "/",
        "/ko",
        "/weekly",
        "/weekly/2026-w49",
        "/slang",
        "/collections",
        "/collections/challenge",
        "/collections/song",
        "/collections/image",
        "/timeline",
        "/ja",
        "/zh",
        "/zh-tw",
    ] {
        replies.push((path, get(app, path).await));
    }
    seed.remove().await;

    for (path, reply) in replies {
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        let text = visible_text(&reply.body);
        for empty in EMPTY_COPY {
            assert!(!text.contains(empty), "{path} says {empty}");
        }
        // AC-L3-04 and 04 S-3: a hub or the home draws no phrase card.
        let hub = ["/weekly", "/slang", "/collections", "/timeline"]
            .iter()
            .any(|prefix| path.starts_with(prefix))
            || matches!(path, "/" | "/ko");
        if hub {
            assert!(
                !main_of(&reply.body).contains(TEXT_CARD),
                "{path} has no text card"
            );
        }
    }
}

#[tokio::test]
async fn weekly_db_issue_lists_only_public_items_with_their_sources() {
    let issue: serde_json::Value = serde_json::from_str(ISSUE).expect("issue json");
    let item = issue["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["short_id"] == ITEM)
        .expect("the seeded item is in the issue");
    let why_now = item["why_now"].as_str().expect("why_now");
    let seed = Seed::plant().await;
    let app = app().await;
    let page = get(app, "/weekly/2026-w49").await;
    let series = get(app, "/weekly").await;
    let missing = get(app, "/weekly/2099-w01").await;
    seed.remove().await;

    assert_eq!(page.status, StatusCode::OK);
    // The other items name memes this database does not have: left out.
    assert_eq!(main_of(&page.body).matches("<article").count(), 1);
    assert!(page.body.contains("허브 테스트 밈"));
    assert!(page.body.contains(why_now));
    assert!(page.body.contains("newsis.com"));
    assert!(page.body.contains(r#"href="/about#editor""#), "byline");
    assert!(
        page.body
            .contains(r#"<link rel="canonical" href="https://memes.example/weekly/2026-w49""#)
    );
    assert_eq!(series.status, StatusCode::OK);
    assert!(series.body.contains(r#"href="/weekly/2026-w49""#));
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn home_db_links_the_newest_published_issue_to_its_public_item() {
    // The archive check above has a fixed citation. The home moves to the
    // next issue on its Seoul publication date and deliberately skips empty ones.
    let latest = weekly::issues()[0];
    let seed = Seed::for_item(&latest.items[0].short_id).await;
    let home = get(app().await, "/ko").await;
    seed.remove().await;
    assert_eq!(home.status, StatusCode::OK);
    let weekly = main_of(&home.body)
        .split_once(r#"id="home-weekly""#)
        .expect("latest public picks")
        .1
        .split_once("</section>")
        .expect("end of picks")
        .0;
    assert!(weekly.contains("허브 테스트 밈"));
    assert!(weekly.contains(&format!(r#"href="{}#item-1""#, latest.path())));
    assert!(!weekly.contains("/api/media/meme-card-art/"));
}

#[tokio::test]
async fn retired_routes_db_redirect_once() {
    let app = app().await;
    for (from, to) in [
        ("/news", "/weekly"),
        ("/collections/latest", "/weekly"),
        ("/collections/classic", "/timeline#y1990s"),
        ("/collections/2000s", "/timeline#y2000s"),
        ("/collections/2010s", "/timeline#y2010s"),
        ("/collections/2020s", "/timeline#y2020s"),
        ("/collections/phrase", "/slang"),
    ] {
        let moved = get(app, from).await;
        assert_eq!(moved.status, StatusCode::MOVED_PERMANENTLY, "{from}");
        assert_eq!(moved.header("location"), Some(to), "{from}");
        let target = to.split('#').next().expect("a path");
        assert_eq!(
            get(app, target).await.status,
            StatusCode::OK,
            "{to} is a page, not another redirect"
        );
    }
}

#[tokio::test]
async fn closed_pages_db_are_noindex_and_unlinked() {
    let app = app().await;
    for path in [
        "/rankings",
        "/community",
        "/quiz",
        "/meme-cards",
        "/en/meme-cards",
        "/global",
        "/collections/streamer",
        "/explore?sort=recent",
    ] {
        let reply = get(app, path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert!(noindex(&reply), "{path} is noindex");
    }
    for path in [
        "/explore",
        "/slang",
        "/timeline",
        "/weekly",
        "/collections/challenge",
    ] {
        assert!(!noindex(&get(app, path).await), "{path} stays indexable");
    }
    for path in ["/", "/ko", "/about", "/slang"] {
        let reply = get(app, path).await;
        for closed in CLOSED {
            assert!(!links_to(&reply.body, closed), "{path} links {closed}");
        }
        let tabs = reply
            .body
            .split("data-site-bottom-nav")
            .nth(1)
            .and_then(|nav| nav.split("</nav>").next())
            .expect("the bottom tabs");
        assert_eq!(tabs.matches("<li").count(), 4, "{path}");
    }
    let about = get(app, "/about").await;
    assert_eq!(
        about.body.matches("<option ").count(),
        19,
        "the language menu is unchanged"
    );
}

#[tokio::test]
async fn edition_home_db_links_resolve_and_say_nothing_in_korean() {
    let seed = Seed::plant().await;
    let app = app().await;
    let mut checked = 0;
    let mut failures = Vec::new();
    for code in ["en", "ja", "zh", "zh-tw"] {
        let home = get(app, &memecatch_server::pages::home::localized(code, "/")).await;
        assert_eq!(home.status, StatusCode::OK, "/{code}");
        let run = longest_korean_run(&visible_text(&home.body));
        if run >= 10 {
            failures.push(format!("/{code} has a Korean run of {run}"));
        }
        let prefix = format!(r#"href="/{code}/memes/"#);
        for part in home.body.split(&prefix).skip(1) {
            let path = format!(
                "/{code}/memes/{}",
                part.split('"').next().unwrap_or_default()
            );
            let reply = get(app, &path).await;
            checked += 1;
            if reply.status != StatusCode::OK {
                failures.push(format!("{path}: {}", reply.status));
            }
        }
    }
    seed.remove().await;

    assert!(failures.is_empty(), "{failures:?}");
    assert!(
        checked >= 1,
        "the seeded English translation is linked from /"
    );
}

#[tokio::test]
async fn timeline_and_slang_db_are_light() {
    let seed = Seed::plant().await;
    let app = app().await;
    let timeline = get(app, "/timeline").await;
    let slang = get(app, "/slang").await;
    seed.remove().await;

    for (path, reply) in [("/timeline", &timeline), ("/slang", &slang)] {
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert!(
            reply.body.len() < 300 * 1024,
            "{path} is {} bytes",
            reply.body.len()
        );
        assert!(
            !main_of(&reply.body).contains("<img"),
            "{path} draws no cards"
        );
    }
    for key in ["y1990s", "y2000s", "y2010s", "y2020s"] {
        assert!(timeline.body.contains(&format!(r#"id="{key}""#)), "{key}");
    }
    assert!(slang.body.contains("허브 테스트 밈"));
    assert!(slang.body.contains(r#"id="y2020s""#));
    assert!(slang.body.contains(r#"id="hub-phrase-source-1""#));
}
