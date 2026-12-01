//! L2 routes exercised through the normal router against the disposable PostgreSQL schema.
mod common;

use std::net::SocketAddr;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use axum::{Json, Router, body::Body, extract::Request, http::StatusCode};
use common::session::{PLAIN, create_session, create_user, signed_cookie};
use common::{Reply, config, database_url, get, send, spawn_app, spawn_router};
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};

const SITE: &str = "https://memes.example";
const SECRET: &str = "test-only-l2-secret";
const BEARER: &str = "Bearer test-only-l2-secret";
const AUDIT: &str = "/api/ops/content-audit";
const SEED: &str = include_str!("fixtures/renewal_l2_seed.sql");
static DB: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn test_db() -> Db {
    Db::connect_lazy(&database_url(), 3).expect("disposable database")
}

async fn exec(sql: &str) {
    let sql = sql.to_owned();
    test_db()
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::raw_sql(AssertSqlSafe(sql))
                        .execute(tx)
                        .await
                        .map(|_| ())
                })
            },
        )
        .await
        .expect("seed and update L2 fixtures");
}

async fn scalar(sql: &str) -> String {
    let sql = sql.to_owned();
    test_db()
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move { sqlx::query_scalar(AssertSqlSafe(sql)).fetch_one(tx).await })
            },
        )
        .await
        .expect("read fixture state")
}

async fn cleanup() {
    exec("delete from public.memes where slug like 'renewal-l2-%';").await;
}

async fn seed() {
    let db = test_db();
    let reviewer = create_user(db.pool()).await;
    exec(&SEED.replace("__REVIEWER__", &reviewer.id)).await;
}

async fn app(extra: &[(&str, &str)]) -> SocketAddr {
    let mut env = vec![
        ("NEXT_PUBLIC_SITE_URL", SITE),
        ("NODE_ENV", "development"),
        ("CRON_SECRET", SECRET),
    ];
    env.extend_from_slice(extra);
    spawn_app(config(&database_url(), &env)).await
}

fn body(reply: &Reply) -> Value {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    serde_json::from_str(&reply.body).expect("JSON response")
}

fn entry<'a>(xml: &'a str, path: &str) -> Option<&'a str> {
    xml.split("<url>")
        .skip(1)
        .find(|entry| entry.contains(&format!("<loc>{SITE}{path}</loc>")))
}

#[tokio::test]
async fn lists_and_sitemap_show_only_publishable() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;

    for path in ["/sitemap.xml", "/memes", "/explore?sort=recent", "/"] {
        let reply = get(app, path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        for n in [1, 2, 3, 4, 5, 6, 7, 8, 12, 13, 14, 17] {
            assert!(
                !reply.body.contains(&format!("/memes/l2gate{n:02}-")),
                "{path} exposed l2gate{n:02}"
            );
        }
        if path == "/" {
            // Home recommendations exclude red and take at most two of one
            // category in a row (AC-L3-02): the seed's phrases share one.
            assert!(
                !reply.body.contains("/memes/l2gate09-"),
                "/ exposed red l2gate09"
            );
            assert!(
                [10, 11, 18]
                    .iter()
                    .any(|n| reply.body.contains(&format!("/memes/l2gate{n:02}-"))),
                "/ shows no publishable l2gate meme"
            );
            continue;
        }
        for n in [9, 10, 11, 18] {
            // The directory, explore and sitemap can list red when the
            // underlying document qualifies.
            assert!(
                reply.body.contains(&format!("/memes/l2gate{n:02}-")),
                "{path} missing l2gate{n:02}"
            );
        }
    }

    let requested: Vec<_> = (1..=18)
        .map(|n| format!("a2000000-0000-4000-8000-{n:012}"))
        .collect();
    let reply = send(
        app,
        "POST",
        "/api/explore/previews",
        &[("origin", SITE), ("content-type", "application/json")],
        json!({ "ids": requested }).to_string(),
    )
    .await;
    let mut ids: Vec<_> = body(&reply)["previews"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [9, 10, 11, 18].map(|n| format!("a2000000-0000-4000-8000-{n:012}"))
    );
    cleanup().await;
}

#[tokio::test]
async fn sitemap_excludes_closed_pages_and_page_n() {
    let app = app(&[]).await;
    let reply = get(app, "/sitemap.xml").await;
    assert_eq!(reply.status, StatusCode::OK);
    for denied in [
        "/news",
        "/community",
        "/rankings",
        "/quiz",
        "/studio",
        "/meme-cards",
        "/global",
        "/memes?page=2",
        "/collections/classic",
        "/collections/2000s",
        "/collections/2010s",
        "/collections/2020s",
        "/collections/phrase",
        "/collections/latest",
    ] {
        assert!(entry(&reply.body, denied).is_none(), "{denied}");
    }
    assert!(entry(&reply.body, "/memes").is_some());
    assert!(entry(&reply.body, "/originals").is_some());
}

#[tokio::test]
async fn sitemap_lastmod_rule() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;
    let xml = get(app, "/sitemap.xml").await.body;
    for (n, date) in [(9, "2026-02-12"), (10, "2026-02-01"), (11, "2026-02-01")] {
        let path = format!("/memes/l2gate{n:02}-renewal-l2-{n}");
        let found = entry(&xml, &path).unwrap_or_else(|| panic!("missing {path}"));
        assert!(
            found.contains(&format!("<lastmod>{date}T00:00:00.000Z</lastmod>")),
            "{found}"
        );
    }
    assert!(
        !entry(&xml, "/en/memes/l2gate18-renewal-l2-18-en")
            .unwrap()
            .contains("<lastmod>")
    );
    cleanup().await;
}

#[tokio::test]
async fn localized_gate() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;
    let xml = get(app, "/sitemap.xml").await.body;
    let original = "/memes/l2gate09-renewal-l2-9";
    let translation = "/en/memes/l2gate09-renewal-l2-9-en";
    let ko = entry(&xml, original).expect("Korean URL");
    let en = entry(&xml, translation).expect("250 UTF-16 English URL");
    for section in [ko, en] {
        assert!(section.contains(&format!(r#"hreflang="ko" href="{SITE}{original}""#)));
        assert!(section.contains(&format!(r#"hreflang="en" href="{SITE}{translation}""#)));
        assert!(section.contains(&format!(r#"hreflang="x-default" href="{SITE}{original}""#)));
    }
    assert!(
        entry(&xml, "/en/memes/l2gate10-renewal-l2-10-en").is_none(),
        "249 UTF-16"
    );
    assert!(
        entry(&xml, "/en/memes/l2gate12-renewal-l2-12-en").is_none(),
        "Korean original private"
    );
    cleanup().await;
}

#[tokio::test]
async fn content_audit_requires_secret_and_is_read_only() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;
    let hash = "select md5(concat(
      (select jsonb_agg(to_jsonb(m) order by m.id) from public.memes m),
      (select jsonb_agg(to_jsonb(s) order by s.id) from public.meme_sources s),
      (select jsonb_agg(to_jsonb(c) order by c.id) from public.meme_contents c),
      (select jsonb_agg(to_jsonb(t) order by t.meme_id, t.locale) from public.meme_translations t)))";
    let before = scalar(hash).await;
    assert_eq!(get(app, AUDIT).await.status, StatusCode::UNAUTHORIZED);
    let reply = send(
        app,
        "GET",
        AUDIT,
        &[("authorization", BEARER)],
        Body::empty(),
    )
    .await;
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    let data = body(&reply);
    assert_eq!(
        data["public_total"],
        data["memes"].as_array().unwrap().len()
    );
    for (id, action) in [
        ("l2gate01", "B1"),
        ("l2gate02", "B1"),
        ("l2gate03", "B1"),
        ("l2gate04", "B2"),
        ("l2gate05", "B2"),
        ("l2gate06", "H"),
        ("l2gate07", "B3"),
        ("l2gate08", "B4"),
        ("l2gate09", "keep"),
        ("l2gate10", "keep"),
        ("cssqxwmb", "B5"),
        ("38fj4jdb", "B4"),
        ("l2gate17", "B2"),
    ] {
        let found = data["memes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["short_id"] == id)
            .unwrap();
        assert_eq!(found["action"], action, "{found}");
    }
    assert_eq!(scalar(hash).await, before);
    cleanup().await;
}

async fn set_operator(pool: &PgPool) -> String {
    let user = create_user(pool).await;
    let id = user.id.clone();
    test_db()
        .with_identity(
            &DbIdentity::service_role(),
            IdentityOptions::default(),
            |tx| {
                Box::pin(async move {
                    sqlx::query("update public.profiles set role = 'operator' where id = $1::uuid")
                        .bind(id)
                        .execute(tx)
                        .await
                })
            },
        )
        .await
        .expect("operator fixture");
    let token = create_session(pool, &user, 3600.0).await;
    signed_cookie(PLAIN, &token, "test-only-auth-secret")
}

async fn transition(app: SocketAddr, cookie: &str, n: i32, to: &str) -> Value {
    body(
        &send(
            app,
            "POST",
            "/_axum/admin/meme-transition",
            &[
                ("origin", SITE),
                ("content-type", "application/json"),
                ("cookie", cookie),
            ],
            json!({ "memeId": format!("a2000000-0000-4000-8000-{n:012}"), "to": to }).to_string(),
        )
        .await,
    )
}

#[tokio::test]
async fn publish_guard_rejects_unpublishable() {
    let _db = DB.lock().await;
    seed().await;
    let cookie = set_operator(test_db().pool()).await;
    let guarded = app(&[]).await;
    for target in ["approved", "limited"] {
        let refused = transition(guarded, &cookie, 13, target).await;
        assert_eq!(refused["ok"], false, "{refused}");
        assert!(
            refused["error"]
                .as_str()
                .unwrap()
                .contains("공개 조건 미달: 영상 없음"),
            "{refused}"
        );
    }
    let allowed = transition(guarded, &cookie, 14, "approved").await;
    assert_eq!(allowed["ok"], true, "{allowed}");
    assert!(
        allowed["data"]["warning"]
            .as_str()
            .unwrap()
            .contains("l2gate10")
    );
    let bypass = app(&[("PUBLISH_GUARD", "off")]).await;
    assert_eq!(
        transition(bypass, &cookie, 13, "approved").await["ok"],
        true
    );
    cleanup().await;
}

#[tokio::test]
async fn dead_link_sweep_demotes_last_video_only() {
    let _db = DB.lock().await;
    seed().await;
    exec("
        update public.memes set moderation_status = 'rights_checking' where short_id = 'l2gate06';
        insert into public.meme_contents (meme_id, platform, type, availability, content_id)
        select id, 'YouTube', 'embed', 'live', content_id from public.memes
          join (values ('l2gate06','l2gone00006'), ('l2gate10','l2gone00001'), ('l2gate10','l2gone00002')) as v(key, content_id)
            on short_id = v.key;
        update public.memes set moderation_status = 'approved', house_rights_attested_at = now() where short_id = 'l2gate06';
        delete from public.meme_contents where meme_id = 'a2000000-0000-4000-8000-000000000010' and is_representative;
        insert into public.meme_contents (meme_id, platform, type, availability, content_id)
        select 'a2000000-0000-4000-8000-000000000011', 'YouTube', 'embed', 'live', 'l2fill' || lpad(n::text, 5, '0')
        from generate_series(1,450) n;
    ").await;

    let stage = Arc::new(AtomicUsize::new(1));
    let controls = stage.clone();
    let provider = spawn_router(Router::new().fallback(move |request: Request| {
        let controls = controls.clone();
        async move {
            assert_eq!(request.uri().path(), "/www.googleapis.com/youtube/v3/videos");
            let stage = controls.load(Ordering::SeqCst);
            let ids = url::form_urlencoded::parse(request.uri().query().unwrap_or("").as_bytes())
                .find(|(key, _)| key == "id").unwrap().1;
            let items = ids.split(',').filter(|id| {
                !matches!(*id, "l2gone00001" | "l2gone00006")
                    && (stage < 2 || *id != "l2gone00002")
                    && (stage < 3 || !id.starts_with("l2mass"))
            }).map(|id| json!({ "id": id, "status": { "privacyStatus": "public", "embeddable": true } }))
                .collect::<Vec<_>>();
            Json(json!({"items": items}))
        }
    })).await;
    let origin = format!("http://{provider}");
    let app = app(&[
        ("YOUTUBE_API_KEY", "fixture"),
        ("AXUM_TEST_OEMBED_ORIGIN", &origin),
    ])
    .await;
    let sweep = || {
        send(
            app,
            "GET",
            "/api/cron/dead-link-sweep",
            &[("authorization", BEARER)],
            Body::empty(),
        )
    };

    assert_eq!(body(&sweep().await)["demoted"], json!([]));
    stage.store(2, Ordering::SeqCst);
    assert_eq!(body(&sweep().await)["demoted"], json!(["l2gate10"]));
    assert_eq!(
        scalar("select moderation_status::text from public.memes where short_id = 'l2gate06'")
            .await,
        "approved"
    );
    assert_eq!(
        scalar(
            "select availability::text from public.meme_contents where content_id = 'l2gone00006'"
        )
        .await,
        "live"
    );

    exec("
        insert into public.memes (id, short_id, title, slug, moderation_status)
        select ('a2010000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
          'l2swp' || lpad(n::text, 3, '0'), 'Sweep guard ' || n, 'renewal-l2-sweep-' || n, 'approved'
        from generate_series(1,21) n;
        insert into public.meme_contents (meme_id, platform, type, availability, content_id)
        select id, 'YouTube', 'embed', 'live', 'l2mass' || lpad(right(short_id,3), 5, '0')
        from public.memes where slug like 'renewal-l2-sweep-%';
    ").await;
    stage.store(3, Ordering::SeqCst);
    assert_eq!(body(&sweep().await)["demoted"], json!([]));
    assert_eq!(scalar("select count(*)::text from public.memes where slug like 'renewal-l2-sweep-%' and moderation_status = 'approved'").await, "21");
    assert_eq!(scalar("select count(*)::text from public.meme_contents where content_id like 'l2mass%' and availability = 'dead'").await, "21");
    assert_eq!(scalar("select (detail ? 'demoted')::text from public.job_runs where job_name = 'dead_link_sweep' order by started_at desc limit 1").await, "true");
    cleanup().await;
}

#[tokio::test]
async fn robots_advertising_crawlers_can_fetch_public_pages() {
    let app = app(&[]).await;
    let reply = get(app, "/robots.txt").await;
    assert_eq!(reply.status, StatusCode::OK);
    let fallback = reply
        .body
        .split("\n\n")
        .find(|group| group.contains("User-Agent: *"))
        .unwrap();
    assert!(fallback.lines().any(|line| line == "Allow: /"));
    for bot in ["mediapartners-google", "google-display-ads-bot"] {
        assert!(
            !reply
                .body
                .to_ascii_lowercase()
                .contains(&format!("user-agent: {bot}"))
        );
    }
    for disallow in fallback
        .lines()
        .filter_map(|line| line.strip_prefix("Disallow: "))
    {
        for public in ["/", "/memes/gvsfixture", "/en/memes/gvsfixture", "/weekly"] {
            assert!(!public.starts_with(disallow), "{disallow} blocks {public}");
        }
    }
}
