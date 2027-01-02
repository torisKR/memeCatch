//! L2 routes exercised through the normal router against the disposable PostgreSQL schema.
mod common;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::{collections::HashSet, net::SocketAddr};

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

fn after_until<'a>(text: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    text.split_once(prefix)?
        .1
        .split_once(suffix)
        .map(|(value, _)| value)
}

fn unescape_markup(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn document_schemas(page: &str) -> Vec<Value> {
    page.split(r#"<script type="application/ld+json">"#)
        .skip(1)
        .map(|script| {
            serde_json::from_str(script.split_once("</script>").unwrap().0).expect("valid JSON-LD")
        })
        .collect()
}

#[tokio::test]
async fn sitemap_pages_have_unique_metadata_and_accessible_images() {
    let _db = DB.lock().await;
    seed().await;
    exec("update public.memes set aliases = array['다른 이름', ' 다른 이름 ', '정상 문서', null] where short_id='l2gate10';").await;
    let app = app(&[(
        "AXUM_PUBLIC_DIR",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../public"),
    )])
    .await;
    let sitemap = get(app, "/sitemap.xml").await;
    assert_eq!(sitemap.status, StatusCode::OK);
    let mut titles = HashSet::new();
    let mut descriptions = HashSet::new();
    let mut images = 0;
    let mut issues = Vec::new();
    let mut home_count = 0;
    for entry in sitemap.body.split("<url>").skip(1) {
        let url = unescape_markup(after_until(entry, "<loc>", "</loc>").unwrap());
        let path = url.strip_prefix(SITE).expect("same apex origin");
        let page = get(app, if path.is_empty() { "/" } else { path }).await;
        let body = &page.body;
        let head = after_until(body, "<head>", "</head>").unwrap_or_default();
        let canonical =
            after_until(head, r#"<link rel="canonical" href=""#, "\"").map(unescape_markup);
        if page.status != StatusCode::OK
            || canonical.as_deref() != Some(url.as_str())
            || page
                .header("x-robots-tag")
                .unwrap_or_default()
                .contains("noindex")
            || after_until(head, r#"<meta name="robots" content=""#, "\"")
                .unwrap_or_default()
                .contains("noindex")
        {
            issues.push(format!(
                "{path}: HTTP {}, canonical {canonical:?} or noindex",
                page.status
            ));
        }
        let title = unescape_markup(after_until(head, "<title>", "</title>").unwrap_or_default());
        let desc = unescape_markup(
            after_until(head, r#"<meta name="description" content=""#, "\"").unwrap_or_default(),
        );
        if title.trim().is_empty() || !titles.insert(title.clone()) {
            issues.push(format!("{path}: missing or duplicate title {title:?}"));
        }
        if !(80..=160).contains(&desc.chars().count()) || !descriptions.insert(desc.clone()) {
            issues.push(format!(
                "{path}: description outside 80–160 characters or duplicate ({}): {desc}",
                desc.chars().count()
            ));
        }
        for image in body
            .split("<img ")
            .skip(1)
            .filter_map(|tag| tag.split_once('>').map(|(tag, _)| tag))
        {
            images += 1;
            match after_until(image, " alt=\"", "\"").or_else(|| {
                image
                    .strip_prefix("alt=\"")
                    .and_then(|tag| tag.split_once('"').map(|(value, _)| value))
            }) {
                Some("") if image.contains(r#"aria-hidden="true""#) => {}
                Some(alt) if !alt.trim().is_empty() => {}
                _ => issues.push(format!("{path}: missing accessible alt in <img {image}>")),
            }
        }

        if matches!(path, "/ko" | "/" | "/ja" | "/zh" | "/zh-tw") {
            home_count += 1;
            let prefix = "hreflang=\"";
            let alternates = |markup: &str| -> Vec<String> {
                markup
                    .split(prefix)
                    .skip(1)
                    .filter_map(|attrs| attrs.split_once('>'))
                    .map(|(attrs, _)| attrs.trim().trim_end_matches('/').trim_end().to_owned())
                    .collect()
            };
            let expected = [
                ("ko", "/ko"),
                ("en", "/"),
                ("ja", "/ja"),
                ("zh-Hans", "/zh"),
                ("zh-Hant", "/zh-tw"),
                ("x-default", "/"),
            ]
            .map(|(lang, localized)| format!("{lang}\" href=\"{SITE}{localized}\""));
            assert_eq!(alternates(head), expected, "HTML on {path}");
            assert_eq!(alternates(entry), expected, "sitemap on {path}");
        }
    }
    assert_eq!(home_count, 5);
    assert!(images > 0);
    assert!(issues.is_empty(), "{}", issues.join("\n"));
    eprintln!(
        "{} sitemap URLs, {} unique titles, {} unique descriptions, {images} images, {home_count} home hreflang sets",
        titles.len(),
        titles.len(),
        descriptions.len()
    );

    let detail = get(app, "/memes/l2gate10-renewal-l2-10").await;
    let schemas = document_schemas(&detail.body);
    let defined = schemas
        .iter()
        .find(|schema| schema["@type"] == "DefinedTerm")
        .unwrap();
    let webpage = schemas
        .iter()
        .find(|schema| schema["@type"] == "WebPage")
        .unwrap();
    assert_eq!(defined["alternateName"], json!(["다른 이름"]));
    assert!(detail.body.contains("<dd>다른 이름</dd>"));
    assert_eq!(defined["name"], "정상 문서");
    assert_eq!(defined["inDefinedTermSet"]["@type"], "DefinedTermSet");
    assert_eq!(defined["inDefinedTermSet"]["name"], "밈캐치 밈 해설");
    assert_eq!(
        defined["url"],
        format!("{SITE}/memes/l2gate10-renewal-l2-10")
    );
    assert_eq!(defined["description"], webpage["mainEntity"]["description"]);
    let meaning = after_until(&detail.body, "<p data-korean-body", "</p>")
        .unwrap()
        .split_once('>')
        .unwrap()
        .1;
    assert!(
        unescape_markup(meaning)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .starts_with(defined["description"].as_str().unwrap())
    );
    assert_eq!(webpage["author"]["@type"], "Person");

    let home = document_schemas(&get(app, "/ko").await.body);
    let website = home
        .iter()
        .find(|schema| schema["@type"] == "WebSite")
        .unwrap();
    let organization = home
        .iter()
        .find(|schema| schema["@type"] == "Organization")
        .unwrap();
    assert_eq!(website["name"], "밈캐치");
    assert_eq!(website["url"], format!("{SITE}/ko"));
    assert_eq!(organization["name"], "밈캐치");
    assert_eq!(organization["url"], SITE);
    assert_eq!(organization["logo"], format!("{SITE}/icons/icon-512.png"));
    assert!(organization.get("sameAs").is_none());
    assert_eq!(get(app, "/icons/icon-512.png").await.status, StatusCode::OK);
    assert_eq!(
        get(app, "/memes/l2gate12-renewal-l2-12").await.status,
        StatusCode::NOT_FOUND
    );
    cleanup().await;
}

#[tokio::test]
async fn lists_and_sitemap_show_only_publishable() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;

    for path in ["/sitemap.xml", "/memes", "/explore?sort=recent", "/ko"] {
        let reply = get(app, path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        for n in [1, 2, 3, 4, 5, 6, 7, 8, 12, 13, 14, 17] {
            assert!(
                !reply.body.contains(&format!("/memes/l2gate{n:02}-")),
                "{path} exposed l2gate{n:02}"
            );
        }
        if path == "/ko" {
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
async fn public_detail_omits_automatic_lifecycle_and_links_its_indexable_category() {
    let _db = DB.lock().await;
    seed().await;
    exec("update public.memes set lifecycle_status='rising', trend_score=450, origin_year=2009, category='phrase' where short_id='l2gate09';").await;
    let app = app(&[]).await;
    let response = get(app, "/memes/l2gate09-renewal-l2-9").await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(!response.body.contains("유행 단계"));
    assert!(!response.body.contains(">급상승<"));
    let breadcrumb = response
        .body
        .split("\"@type\":\"BreadcrumbList\"")
        .nth(1)
        .expect("breadcrumb JSON-LD");
    assert!(
        breadcrumb
            .split("</script>")
            .next()
            .unwrap()
            .contains("/slang")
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
            }).map(|id| {
                let mut row = json!({ "id": id, "status": { "privacyStatus": "public", "embeddable": true } });
                if stage >= 2 && id == "test_000018" {
                    row["contentDetails"] = json!({ "regionRestriction": { "blocked": ["KR"] } });
                }
                row
            })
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

    assert_eq!(body(&sweep().await)["demoted"], json!(["l2gate03"]));
    stage.store(2, Ordering::SeqCst);
    assert_eq!(
        body(&sweep().await)["demoted"],
        json!(["l2gate10", "l2gate18"])
    );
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
    exec("update public.meme_contents set availability='live' where content_id='l2mass00021';")
        .await;
    stage.store(2, Ordering::SeqCst);
    let recovered = body(&sweep().await);
    assert_eq!(
        recovered["demoted"].as_array().unwrap().len(),
        20,
        "{recovered}"
    );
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

async fn admin_post(app: SocketAddr, cookie: &str, path: &str, data: Value) -> Reply {
    send(
        app,
        "POST",
        path,
        &[
            ("origin", SITE),
            ("content-type", "application/json"),
            ("cookie", cookie),
        ],
        data.to_string(),
    )
    .await
}

#[tokio::test]
async fn submission_approval_keeps_single_source_meme_in_review() {
    let _db = DB.lock().await;
    exec("delete from public.memes where title='q1 unique submission';").await;
    let cookie = set_operator(test_db().pool()).await;
    let submitter = create_user(test_db().pool()).await;
    exec(&format!("insert into public.meme_submissions (id, submitter_id, name, description, source_url)
          values ('a2030000-0000-4000-8000-000000000001','{}','q1 unique submission','Q1 summary','https://example.org/q1-submit')
          on conflict (id) do update set status='pending';", submitter.id)).await;
    let app = app(&[]).await;
    let reply = admin_post(app, &cookie, "/_axum/admin/submission-approve", json!({
        "submissionId": "a2030000-0000-4000-8000-000000000001",
        "title": "q1 unique submission", "summary": "Q1 summary", "description": "a".repeat(360),
        "origin": "b".repeat(100), "safetyLevel": "green", "category": "phrase", "difficulty": "beginner",
        "originYear": 2024, "tags": [], "usageContext": {}
    })).await;
    assert_eq!(body(&reply)["ok"], true, "{}", reply.body);
    assert_eq!(
        scalar(
            "select moderation_status::text from public.memes where title='q1 unique submission'"
        )
        .await,
        "fact_checking"
    );
    exec(
        "delete from public.meme_submissions where id='a2030000-0000-4000-8000-000000000001';
          delete from public.memes where title='q1 unique submission';",
    )
    .await;
}

#[tokio::test]
async fn generic_meme_write_cannot_publish_unqualified_catalog_meme() {
    let _db = DB.lock().await;
    seed().await;
    let cookie = set_operator(test_db().pool()).await;
    let app = app(&[]).await;
    let reply = admin_post(app, &cookie, "/api/db/query", json!({"plan": {
        "op": "update", "table": "memes", "fields": [], "orGroups": [], "orders": [], "values": {"moderation_status": "approved"},
        "filters": [{"column":"id","op":"eq","value":"a2000000-0000-4000-8000-000000000013"}]
    }})).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);
    assert!(
        reply.body.contains("publication_gate_failed"),
        "{}",
        reply.body
    );
    assert_eq!(
        scalar("select moderation_status::text from public.memes where short_id='l2gate13'").await,
        "rights_checking"
    );
    cleanup().await;
}

#[tokio::test]
async fn editorial_save_records_review_date_and_guards_public_copy() {
    let _db = DB.lock().await;
    seed().await;
    let cookie = set_operator(test_db().pool()).await;
    let app = app(&[]).await;
    let mut fields = json!({
        "memeId": "a2000000-0000-4000-8000-000000000010",
        "title": "정상 문서", "summary": "정상 문서 뜻",
        "description": "다시 확인한 뜻입니다. ".repeat(40), "origin": "다시 확인한 유래입니다. ".repeat(12),
        "usageNote": "", "caution": "", "aliases": [], "safetyLevel": "green",
        "lifecycleStatus": "active", "category": "phrase", "difficulty": "beginner",
        "sentiment": "wholesome", "originYear": 2026, "usageContext": {}
    });
    let edited = admin_post(app, &cookie, "/_axum/admin/meme-update", fields.clone()).await;
    assert_eq!(body(&edited)["ok"], true, "{}", edited.body);
    let date = scalar("select coalesce(content_reviewed_at::text, '') from public.memes where short_id='l2gate10'").await;
    assert!(!date.is_empty());
    fields["aliases"] = json!(["new alias"]);
    assert_eq!(
        body(&admin_post(app, &cookie, "/_axum/admin/meme-update", fields.clone()).await)["ok"],
        true
    );
    assert_eq!(
        scalar("select content_reviewed_at::text from public.memes where short_id='l2gate10'")
            .await,
        date
    );
    fields["description"] = json!("짧음");
    fields["origin"] = json!("");
    let result = admin_post(app, &cookie, "/_axum/admin/meme-update", fields).await;
    assert_eq!(body(&result)["ok"], false, "{}", result.body);
    assert_eq!(
        scalar(
            "select moderation_status::text || ':' || (length(description)>250)::text
                       from public.memes where short_id='l2gate10'"
        )
        .await,
        "approved:true"
    );
    cleanup().await;
}

#[tokio::test]
async fn search_and_retired_recommendations_hide_unpublishable_and_red() {
    let _db = DB.lock().await;
    seed().await;
    exec("update public.memes set title = 'needleq1 ' || short_id, origin_year=2026
          where short_id in ('l2gate01','l2gate09','l2gate10');
          update public.meme_contents set thumbnail_url=null
          where meme_id in (select id from public.memes where short_id in ('l2gate09','l2gate10'));").await;
    let app = app(&[]).await;
    let search = get(app, "/search?q=needleq1").await;
    assert!(search.body.contains("/memes/l2gate10-"));
    assert!(!search.body.contains("/memes/l2gate01-"));
    let reference = send(
        app,
        "POST",
        "/api/memes/semantic-search",
        &[("origin", SITE), ("content-type", "application/json")],
        json!({"query": "needleq1"}).to_string(),
    )
    .await;
    assert!(reference.body.contains("l2gate10"));
    assert!(!reference.body.contains("l2gate01"));
    let suggestions = get(app, "/_axum/search/suggestions?q=needleq1").await;
    assert_eq!(suggestions.status, StatusCode::OK);
    assert!(suggestions.body.contains("/memes/l2gate10-"));
    assert!(!suggestions.body.contains("/memes/l2gate01-"));
    let retired = get(app, "/products/old-item").await;
    assert!(
        retired.body.contains("/memes/l2gate10-"),
        "fixture did not appear on retired page"
    );
    assert!(!retired.body.contains("/memes/l2gate01-"));
    assert!(!retired.body.contains("/memes/l2gate09-"));
    cleanup().await;
}

#[tokio::test]
async fn identifierless_video_does_not_publish_or_render() {
    let _db = DB.lock().await;
    seed().await;
    exec("insert into public.meme_contents (meme_id, platform, type, availability, moderation_status)
          select id, 'YouTube', 'embed', 'live', 'approved' from public.memes where short_id='l2gate01';").await;
    let app = app(&[]).await;
    let path = "/memes/l2gate01-renewal-l2-1";
    assert!(entry(&get(app, "/sitemap.xml").await.body, path).is_none());
    let detail = get(app, path).await;
    assert!(detail.body.contains("noindex, follow"));
    assert!(!detail.body.contains(r#"data-detail-order="scene""#));
    cleanup().await;
}

#[tokio::test]
async fn demoted_curated_winner_has_no_fallback_or_merge_redirect() {
    let _db = DB.lock().await;
    exec(
        "insert into public.memes(short_id,title,slug,moderation_status)
            values ('gnact78h','Curated test','q1-curated-private','approved')
            on conflict (short_id) do nothing;
          update public.memes set moderation_status='fact_checking' where short_id='gnact78h';",
    )
    .await;
    let app = app(&[]).await;
    for path in [
        "/memes/gnact78h-old",
        "/memes/cssqxwmb-old",
        "/en/memes/cssqxwmb-old",
    ] {
        let reply = get(app, path).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert!(reply.header("location").is_none(), "{path}");
    }
    exec("update public.memes set short_id='q1held01' where short_id='gnact78h';").await;
    let fallback = get(app, "/memes/gnact78h-old").await;
    exec("update public.memes set short_id='gnact78h', moderation_status='rights_checking' where short_id='q1held01';
          update public.memes set moderation_status='approved' where short_id='gnact78h';
          delete from public.memes where short_id='gnact78h' and slug='q1-curated-private';").await;
    assert_eq!(fallback.status, StatusCode::OK);
    assert!(fallback.body.contains("noindex, follow"));
}

#[tokio::test]
async fn locale_explore_requires_the_same_minimum_as_the_sitemap() {
    let _db = DB.lock().await;
    seed().await;
    let app = app(&[]).await;
    let page = get(app, "/en/explore").await;
    assert!(page.body.contains("/en/memes/l2gate09-"));
    assert!(
        page.body
            .contains(r#"name="robots" content="noindex, follow""#)
    );
    assert!(entry(&get(app, "/sitemap.xml").await.body, "/en/explore").is_none());
    cleanup().await;
}

#[tokio::test]
async fn red_meme_is_never_recommended_on_locale_home_or_related() {
    let _db = DB.lock().await;
    seed().await;
    let reviewer = create_user(test_db().pool()).await;
    exec(&format!("insert into public.meme_market_profiles
        (meme_id,market_code,language_tag,role,local_title,review_state,reviewed_at,reviewed_by)
        select id,'KR','ko','origin',title,'reviewed',now(),'{}' from public.memes where short_id in ('l2gate09','l2gate10');
        update public.meme_translations set description=repeat('a',249)
          where meme_id = (select id from public.memes where short_id='l2gate10');
        insert into public.tags (name) values ('Q1 related a'), ('Q1 related b')
          on conflict do nothing;
        insert into public.meme_tags_map (meme_id,tag_id) select m.id,t.id from public.memes m
          cross join public.tags t where m.short_id in ('l2gate09','l2gate10','l2gate11','l2gate18')
          and t.name in ('Q1 related a','Q1 related b');", reviewer.id)).await;
    let app = app(&[]).await;
    let home = get(app, "/").await;
    assert!(home.body.contains("/en/memes/l2gate10-"));
    assert!(!home.body.contains("/en/memes/l2gate09-"));
    let related = get(app, "/memes/l2gate10-renewal-l2-10").await;
    assert!(related.body.contains("/memes/l2gate11-"));
    assert!(!related.body.contains("/memes/l2gate09-"));
    cleanup().await;
}

#[tokio::test]
async fn nfd_slug_redirect_canonical_and_sitemap_use_nfc() {
    let _db = DB.lock().await;
    seed().await;
    exec("update public.memes set slug=normalize('renewal-l2-뜻',NFD) where short_id='l2gate10';")
        .await;
    let app = app(&[]).await;
    let from = "/memes/l2gate10-renewal-l2-%E1%84%84%E1%85%B3%E1%86%BA";
    let to = "/memes/l2gate10-renewal-l2-%EB%9C%BB";
    assert_eq!(get(app, from).await.header("location"), Some(to));
    assert!(
        get(app, to)
            .await
            .body
            .contains(&format!(r#"rel="canonical" href="{SITE}{to}""#))
    );
    assert!(entry(&get(app, "/sitemap.xml").await.body, to).is_some());
    cleanup().await;
}

#[tokio::test]
async fn global_feed_needs_publication_gate_and_recommendation_safety() {
    let _db = DB.lock().await;
    seed().await;
    let reviewer = create_user(test_db().pool()).await;
    exec(&format!("
        insert into public.meme_market_profiles
          (meme_id, market_code, language_tag, role, local_title, review_state, reviewed_at, reviewed_by)
        select id, 'KR', 'ko', 'origin', title, 'reviewed', now(), '{}' from public.memes
         where short_id in ('l2gate02','l2gate09','l2gate10');
        insert into public.media_sources (platform, external_id, canonical_url, embeddable, public_status)
        values ('tiktok','7312345678901234567','https://www.tiktok.com/@fixture/video/7312345678901234567',true,'public'),
               ('youtube','test_000009','https://www.youtube.com/watch?v=test_000009',true,'public'),
               ('youtube','test_000010','https://www.youtube.com/watch?v=test_000010',true,'public')
        on conflict do nothing;
        insert into public.meme_media (meme_id,source_id,review_state,rights_basis)
        select c.meme_id,s.id,'approved','official_embed' from public.meme_contents c
          join public.media_sources s on s.canonical_url=c.url
          join public.memes m on m.id=c.meme_id where m.short_id in ('l2gate02','l2gate09','l2gate10');
    ", reviewer.id)).await;
    let app = app(&[]).await;
    let all = get(app, "/global").await;
    assert_eq!(all.status, StatusCode::OK);
    assert!(
        all.body.contains("/memes/l2gate10-"),
        "qualified YouTube document missing"
    );
    assert!(!all.body.contains("/memes/l2gate09-"), "red recommendation");
    let tiktok = get(app, "/global?platform=tiktok").await;
    assert_eq!(tiktok.status, StatusCode::OK);
    assert!(
        !tiktok.body.contains("/memes/l2gate02-"),
        "TikTok-only recommendation"
    );
    cleanup().await;
    exec("delete from public.media_sources where external_id in ('7312345678901234567','test_000009','test_000010');").await;
}

#[tokio::test]
async fn url_only_youtube_counts_and_opens_the_original_player() {
    let _db = DB.lock().await;
    seed().await;
    exec(
        "update public.meme_contents set content_id=null
          where meme_id=(select id from public.memes where short_id='l2gate10');",
    )
    .await;
    let app = app(&[]).await;
    let path = "/memes/l2gate10-renewal-l2-10";
    assert!(entry(&get(app, "/sitemap.xml").await.body, path).is_some());
    let detail = get(app, path).await;
    assert!(detail.body.contains(r#"data-detail-order="scene""#));
    assert!(detail.body.contains(r#"data-youtube="test_000010""#));
    cleanup().await;
}

#[tokio::test]
async fn mpe_projection_rolls_back_when_the_candidate_has_no_verified_video() {
    let _db = DB.lock().await;
    let cookie = set_operator(test_db().pool()).await;
    let reviewer = create_user(test_db().pool()).await;
    let ingestion = "a2060000-0000-4000-8000-000000000001";
    let candidate = "a2060000-0000-4000-8000-000000000002";
    exec(&format!(r#"
        delete from public.media_ingestions where id='{ingestion}';
        insert into public.media_ingestions
            (id,user_id,ingest_mode,mime_type,media_kind,byte_size,sha256,temporary_storage_key,
             expires_at,rights_attested_at,source_role,rights_basis)
        values ('{ingestion}','{}','USER_UPLOADED','image/png','image',10,repeat('d',64),
                'q1-test',now()+interval '1 day',now(),'original','creator_permission');
        insert into public.processing_jobs (ingestion_id,job_type,status,processor_name,processor_version,input_hash,output_json)
        select '{ingestion}',kind,'completed','fixture','1',kind,
            '{{"provider":"openrouter","model":"stealth/ox-alpha","providerBacked":true,"segmentsWritten":1}}'::jsonb
          from unnest(array['inspect','fingerprint','ocr']) kind;
        insert into public.meme_candidates (id,ingestion_id,title,meme_type,review_status,model_version,prompt_version,draft_json)
        values ('{candidate}','{ingestion}','Q1 image-only candidate','REACTION_IMAGE','PUBLISH','fixture','fixture',
                '{{"title":"Q1 image-only candidate","claims":[{{"field":"MEANING","text":"Reviewed meaning"}}]}}');
        insert into public.media_sources (platform,external_id,canonical_url,public_status)
        values ('youtube','q1mpe000001','https://www.youtube.com/watch?v=q1mpe000001','public')
        on conflict do nothing;
        insert into public.claim_evidence (candidate_id,claim_field,claim_text,review_status,source_id)
        select '{candidate}','MEANING','Reviewed meaning','APPROVED',id from public.media_sources
        where platform='youtube' and external_id='q1mpe000001';
        insert into public.review_decisions (candidate_id,review_stage,decision,reviewer_id)
        values ('{candidate}','FACT_CHECKING','APPROVED','{}'),
               ('{candidate}','RIGHTS_CHECKING','APPROVED','{}');
    "#, reviewer.id, reviewer.id, reviewer.id)).await;
    let app = app(&[]).await;
    let reply = admin_post(
        app,
        &cookie,
        "/_axum/admin/mpe-review",
        json!({"candidateId":candidate,"stage":"PUBLISH","decision":"PUBLISHED"}),
    )
    .await;
    let result = body(&reply);
    assert_eq!(result["ok"], false, "{result}");
    assert!(
        result["error"].as_str().unwrap().contains("공개 조건 미달"),
        "{result}"
    );
    assert_eq!(
        scalar(&format!(
            "select review_status || ':' || (target_meme_id is null)::text
                                  from public.meme_candidates where id='{candidate}'"
        ))
        .await,
        "PUBLISH:true"
    );
    exec(&format!(
        "delete from public.media_ingestions where id='{ingestion}';"
    ))
    .await;
}

#[tokio::test]
async fn locale_explore_finds_eligible_pages_after_ineligible_windows() {
    let _db = DB.lock().await;
    seed().await;
    let reviewer = create_user(test_db().pool()).await;
    exec(&format!("
        insert into public.memes (id,short_id,slug,title,description,origin,moderation_status)
        select ('e2050000-0000-4000-8000-' || lpad(n::text,12,'0'))::uuid,
            'q1en' || lpad(n::text,4,'0'), 'renewal-l2-explore-' || n, 'Q1 explore ' || n,
            repeat('Meaning is reviewed. ',30), repeat('Origin has evidence. ',8), 'approved'
        from generate_series(1,1224) n;
        insert into public.meme_translations
          (meme_id,locale,localized_slug,title,summary,description,origin,status,source_updated_at,provider,model,reviewed_at,reviewed_by)
        select id,'en',slug,title,'Summary',repeat('a',249),'b','reviewed',updated_at,'fixture','fixture',now(),'{}'
        from public.memes where slug like 'renewal-l2-explore-%';
        insert into public.meme_contents (meme_id,platform,type,availability,content_id)
        select id,'YouTube','embed','live','q1enid' || right(short_id,4) || 'x'
        from public.memes where short_id between 'q1en0001' and 'q1en0025';
        insert into public.meme_sources (meme_id,platform,source_url)
        select id,'web','https://example.org/explore/' || short_id || '/' || n
        from public.memes cross join generate_series(1,2) n
        where short_id between 'q1en0001' and 'q1en0025';
    ", reviewer.id)).await;
    let app = app(&[]).await;
    let page = get(app, "/en/explore").await;
    assert!(
        page.body
            .contains(r#"name="robots" content="index, follow""#)
    );
    assert!(page.body.contains("/en/memes/q1en0024-"));
    assert!(page.body.contains(r#"href="/en/explore?page=2""#));
    assert!(!page.body.contains("/en/memes/q1en0001-"));
    let second = get(app, "/en/explore?page=2").await;
    assert!(second.body.contains("/en/memes/q1en0001-"));
    assert!(
        second
            .body
            .contains(r#"name="robots" content="noindex, follow""#)
    );
    assert!(
        second
            .body
            .contains(r#"rel="canonical" href="https://memes.example/en/explore""#)
    );
    assert!(
        page.body
            .contains(&format!(r#"hreflang="ko" href="{SITE}/explore""#))
    );
    assert!(
        get(app, "/explore")
            .await
            .body
            .contains(&format!(r#"hreflang="en" href="{SITE}/en/explore""#))
    );
    assert!(entry(&get(app, "/sitemap.xml").await.body, "/en/explore").is_some());
    let first_meme = get(app, "/en/memes/q1en0025-renewal-l2-explore-25").await;
    assert!(first_meme.body.contains("<main><article"));
    cleanup().await;
}

#[tokio::test]
async fn accepting_a_new_public_source_stamps_the_content_review_date() {
    let _db = DB.lock().await;
    seed().await;
    let cookie = set_operator(test_db().pool()).await;
    let source = "a2070000-0000-4000-8000-000000000001";
    let meme = "a2000000-0000-4000-8000-000000000010";
    exec(&format!("
        delete from public.media_sources where id='{source}';
        insert into public.media_sources(id,platform,external_id,canonical_url,embeddable,public_status)
        values ('{source}','youtube','q1src000001','https://www.youtube.com/watch?v=q1src000001',true,'public');
        insert into public.meme_media(meme_id,source_id,review_state) values ('{meme}','{source}','pending');
    ")).await;
    let app = app(&[]).await;
    let reply = admin_post(
        app,
        &cookie,
        "/_axum/admin/source-review",
        json!({
            "memeId": meme, "sourceId": source, "decision": "approve",
            "sourceRole": "earliest_known", "rightsBasis": "link_only"
        }),
    )
    .await;
    assert_eq!(body(&reply)["ok"], true, "{}", reply.body);
    assert_eq!(scalar(&format!("select (content_reviewed_at is not null and exists (
        select 1 from public.meme_sources where meme_id=memes.id and source_url='https://www.youtube.com/watch?v=q1src000001'
    ))::text from public.memes where id='{meme}'")).await, "true");
    cleanup().await;
    exec(&format!(
        "delete from public.media_sources where id='{source}';"
    ))
    .await;
}

#[tokio::test]
async fn english_landing_preserves_explicit_editions_and_saved_korean() {
    let _db = DB.lock().await;
    let app = app(&[]).await;
    let home = get(app, "/?from=test").await;
    assert_eq!(home.status, StatusCode::OK);
    assert_eq!(home.header("content-language"), Some("en"));
    assert!(home.header("cache-control").unwrap().contains("no-store"));
    for marker in [
        r#"<html lang="en""#,
        r#"<link rel="canonical" href="https://memes.example/""#,
        r#"value="ko" data-dest="/ko?from=test""#,
        r#"action="/en/search""#,
        r#"href="/en/explore""#,
        r#"id="starter""#,
        "ohiryeo joa",
        "Bring it on!",
    ] {
        assert!(home.body.contains(marker), "missing {marker}");
    }
    for code in ["ko", "ja", "zh", "zh-tw"] {
        let cookie = format!("memecatch_locale={code}");
        let response = send(
            app,
            "GET",
            "/?from=test",
            &[("cookie", &cookie)],
            Body::empty(),
        )
        .await;
        assert_eq!(response.status, StatusCode::FOUND);
        assert_eq!(
            response.header("location").unwrap(),
            format!("/{code}?from=test")
        );
        assert!(
            response
                .header("cache-control")
                .unwrap()
                .contains("no-store")
        );
    }
    assert!(home.body.contains(r#"href="/login?next=%2F""#));
    let login = get(app, "/login?next=%2Fen%2Fexplore").await;
    assert_eq!(login.header("content-language"), Some("en"));
    assert!(login.body.contains("Welcome back"));
    assert!(login.body.contains(r#"name="next" value="/en/explore""#));
    assert!(login.body.contains("data-login-copy"));
    let signup = get(app, "/login?tab=signup&next=%2F").await;
    assert!(signup.body.contains("Welcome to MemeCatch"));
    assert!(
        signup
            .body
            .contains("12+ characters with a letter and a number")
    );
    assert!(signup.body.contains("Enter your email address."));
    let guide = get(app, "/en/guides/korean-texting").await;
    assert_eq!(guide.status, StatusCode::OK);
    assert_eq!(guide.header("content-language"), Some("en"));
    for marker in [
        r#"href="https://memes.example/en/guides/korean-texting""#,
        r#""@type":"Article""#,
        r#""inLanguage":"en""#,
        "Korean texting: What do the keu-keu and ha-ha laughs mean?",
        "Sources and editing",
        r#"href="/en/about#editor""#,
        r#"href="/en/editorial""#,
        r#"href="/en/contact""#,
    ] {
        assert!(guide.body.contains(marker), "missing {marker}");
    }
    assert!(!guide.body.contains("adsbygoogle"));
    let en_guides = get(app, "/en/guides").await;
    assert_eq!(en_guides.status, StatusCode::OK);
    assert_eq!(en_guides.header("content-language"), Some("en"));
    let description = "Read English guides to K-pop memes, K-drama references, everyday Korean slang, and Korean texting shorthand, with English examples and sources.";
    assert_eq!(
        after_until(&en_guides.body, r#"<p class="page-lede">"#, "</p>"),
        Some(description)
    );
    assert_eq!(
        after_until(
            &en_guides.body,
            r#"<meta name="description" content=""#,
            "\""
        ),
        Some(description)
    );
    let schemas = document_schemas(&en_guides.body);
    let collection = schemas
        .iter()
        .find(|schema| schema["@type"] == "CollectionPage")
        .unwrap();
    assert_eq!(collection["description"], description);
    assert_eq!(collection["inLanguage"], "en");
    assert_eq!(collection["mainEntity"]["numberOfItems"], 4);
    let items = collection["mainEntity"]["itemListElement"]
        .as_array()
        .unwrap();
    assert_eq!(items.len(), 4);
    for (index, slug) in [
        "korean-texting",
        "kpop-memes-and-slang",
        "kdrama-memes-and-quotes",
        "korean-slang-essentials",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("/en/guides/{slug}");
        let page = get(app, &path).await;
        assert_eq!(page.status, StatusCode::OK, "{slug}");
        assert!(!page.body.contains("adsbygoogle"), "{slug}");

        let headline = unescape_markup(
            after_until(&page.body, r#"<h1 class="page-title mt-2">"#, "</h1>").unwrap(),
        );
        let card = en_guides
            .body
            .split_once(&format!(r#"href="{path}">"#))
            .unwrap()
            .1;
        let (card_title, card_tail) = card.split_once("</a>").unwrap();
        assert_eq!(unescape_markup(card_title), headline, "{slug}");
        let card_description = unescape_markup(
            after_until(
                card_tail,
                r#"<p class="mt-2 text-sm leading-relaxed text-muted">"#,
                "</p>",
            )
            .unwrap(),
        );
        assert_eq!(
            card_description,
            unescape_markup(
                after_until(&page.body, r#"<meta name="description" content=""#, "\"").unwrap()
            ),
            "{slug}"
        );
        assert_eq!(items[index]["name"], headline, "{slug}");
        assert_eq!(items[index]["url"], format!("{SITE}{path}"), "{slug}");
        assert_eq!(items[index]["position"], index + 1, "{slug}");
        let related = after_until(
            &page.body,
            r#"aria-labelledby="related-english-guides""#,
            "</nav>",
        )
        .unwrap();
        for (other_index, item) in items.iter().enumerate() {
            let other_path = item["url"].as_str().unwrap().strip_prefix(SITE).unwrap();
            if index == other_index {
                assert!(
                    !related.contains(&format!(r#"href="{other_path}""#)),
                    "{slug}"
                );
            } else {
                let label =
                    after_until(related, &format!(r#"href="{other_path}">"#), "</a>").unwrap();
                assert_eq!(
                    unescape_markup(label),
                    item["name"],
                    "{slug} to {other_path}"
                );
            }
        }
    }
    for trust_path in [
        "/en/about",
        "/en/editorial",
        "/en/contact",
        "/en/privacy",
        "/en/terms",
    ] {
        let page = get(app, trust_path).await;
        assert_eq!(page.status, StatusCode::OK, "{trust_path}");
        assert_eq!(page.header("content-language"), Some("en"), "{trust_path}");
        assert!(!page.body.contains("adsbygoogle"), "{trust_path}");
    }
    let sitemap = get(app, "/sitemap.xml").await;
    for expected_loc in [
        "/en/guides",
        "/en/guides/korean-texting",
        "/en/guides/kpop-memes-and-slang",
        "/en/guides/kdrama-memes-and-quotes",
        "/en/guides/korean-slang-essentials",
        "/en/about",
        "/en/editorial",
        "/en/contact",
        "/en/privacy",
        "/en/terms",
    ] {
        assert!(
            sitemap
                .body
                .contains(&format!("<loc>https://memes.example{expected_loc}</loc>")),
            "missing sitemap loc {expected_loc}"
        );
    }
    assert!(!sitemap.body.contains("<loc>https://memes.example/en</loc>"));
    let guide_hit = get(app, "/en/search?q=wonyoungism").await;
    assert_eq!(guide_hit.status, StatusCode::OK);
    assert!(guide_hit.body.contains("data-en-guide-answer"));
    assert!(
        guide_hit
            .body
            .contains("/en/guides/kpop-memes-and-slang#guide-part-")
    );
    let filtered = get(app, "/en/explore?category=challenge").await;
    assert_eq!(filtered.status, StatusCode::OK);
    assert!(filtered.body.contains(r#"content="noindex, follow""#));
    assert!(filtered.body.contains("K-Pop &amp; Challenges"));
    let legacy = get(app, "/en?ref=test").await;
    assert_eq!(legacy.status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(legacy.header("location"), Some("/?ref=test"));
    assert!(!home.body.contains(r#"href="/en""#));
    let english = send(
        app,
        "GET",
        "/",
        &[("cookie", "memecatch_locale=en")],
        Body::empty(),
    )
    .await;
    assert_eq!(english.header("content-language"), Some("en"));
    let korean = send(
        app,
        "GET",
        "/ko",
        &[("cookie", "memecatch_locale=en")],
        Body::empty(),
    )
    .await;
    assert_eq!(korean.header("content-language"), Some("ko"));
    assert!(korean.body.contains(r#"value="en" data-dest="/""#));
    assert!(korean.body.contains(r#"action="/search""#));
}

#[tokio::test]
async fn english_names_and_aliases_use_only_public_translations() {
    let _db = DB.lock().await;
    seed().await;
    exec(
        "update public.meme_sources set title='한국어 출처 제목'
          where source_url='https://example.org/l2gate10/1';",
    )
    .await;
    exec("update public.meme_translations set title='Even Better (정상 문서)', summary='A reviewed English summary',
          aliases=array['Ohiryeo Joa'], description=repeat('a',249),
          source_updated_at=(select updated_at from public.memes where short_id='l2gate10')
          where meme_id = (select id from public.memes where short_id='l2gate10');").await;
    let app = app(&[]).await;
    let target = "/en/memes/l2gate10-renewal-l2-10-en";
    exec("update public.meme_translations set usage_examples='[{\"situation\":\"Chatting with a friend\",\"text\":\"Even better! Let us stay home.\"}]'::jsonb
          where meme_id = (select id from public.memes where short_id='l2gate10');").await;
    // A test-only loser/winner relationship avoids touching the repository
    // merge ledger or production data. The same handler is used by the app.
    let merge_state =
        memecatch_server::AppState::new(config(&database_url(), &[("NEXT_PUBLIC_SITE_URL", SITE)]))
            .expect("disposable merge test state");
    let merges = Arc::new(
        memecatch_server::pages::meme_detail::merge::Merges::parse(
            r#"{"merges":[{"loser":"l2alias0","winner":"l2gate10"}]}"#,
        )
        .expect("synthetic merge"),
    );
    let merge_app = spawn_router(Router::new().fallback(move |request: Request| {
        let state = merge_state.clone();
        let merges = Arc::clone(&merges);
        async move {
            memecatch_server::pages::meme_detail::edition::page_with(state, request, &merges).await
        }
    }))
    .await;
    let merged = get(merge_app, "/en/memes/l2alias0-old").await;
    assert_eq!(merged.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(merged.header("location"), Some(target));
    let clean = get(app, target).await;
    assert_eq!(clean.status, StatusCode::OK);
    assert!(clean.body.contains(">Even Better</h1>"));
    assert!(clean.body.contains(">Reviewed translation<"));
    assert!(
        document_schemas(&clean.body)
            .iter()
            .any(|schema| schema["@type"] == "DefinedTerm")
    );
    // The same raw gate remains satisfied; a missing meaningful English
    // presentation must not advertise review/indexability.
    exec(
        "update public.meme_translations set summary='English summary 정상 문서'
          where meme_id=(select id from public.memes where short_id='l2gate10');",
    )
    .await;
    let first = get(app, "/en/search?q=EVEN+better").await;
    assert!(first.body.contains(target), "title search");
    assert!(!first.body.contains("Even Better (정상 문서)"));
    let typed = get(app, "/_axum/en/search/body?q=ohiryeo").await;
    assert_eq!(body(&typed)["results"], 1);
    assert!(body(&typed)["html"].as_str().unwrap().contains(target));
    let suggestions = get(app, "/_axum/en/search/suggestions?q=ohiryeo").await;
    assert_eq!(body(&suggestions)[0]["href"], target);
    assert_eq!(body(&suggestions)[0]["title"], "Even Better");
    assert_eq!(
        body(&suggestions)[0]["summary"],
        "English wording is under review. See the Korean-language entry."
    );
    assert_eq!(
        scalar("select title from public.meme_translations where locale='en' and meme_id=(select id from public.memes where short_id='l2gate10')").await,
        "Even Better (정상 문서)"
    );
    let detail = get(app, target).await;
    assert_eq!(detail.status, StatusCode::OK);
    assert!(detail.body.contains(">Even Better</h1>"));
    assert!(!detail.body.contains("Even Better (정상 문서)"));
    assert!(!detail.body.contains(">Original Korean title<"));
    assert!(!detail.body.contains("English summary 정상 문서"));
    assert!(detail.body.contains("English wording under review"));
    assert!(!detail.body.contains(">Reviewed translation<"));
    assert!(detail.body.contains("Korean-language edition"));
    assert!(detail.body.contains("noindex, follow"));
    assert!(
        !document_schemas(&detail.body)
            .iter()
            .any(|schema| schema["@type"] == "DefinedTerm")
    );
    assert!(
        detail
            .body
            .contains("English wording is under review. See the Korean-language entry.")
    );
    assert!(!detail.body.contains("한국어 출처 제목"));
    assert!(detail.body.contains("https://example.org/l2gate10/1"));
    assert!(detail.body.contains("In a conversation"));
    assert!(detail.body.contains("Even better! Let us stay home."));
    // Red-safety entries must not render usage examples on localized detail pages.
    exec("update public.meme_translations set usage_examples='[{\"situation\":\"Unsafe\",\"text\":\"Should stay hidden\"}]'::jsonb
          where meme_id = (select id from public.memes where short_id='l2gate09');").await;
    let red_detail = get(app, "/en/memes/l2gate09-renewal-l2-9-en").await;
    assert_eq!(red_detail.status, StatusCode::OK);
    assert!(!red_detail.body.contains("Should stay hidden"));
    assert!(!red_detail.body.contains("data-edition-examples"));
    exec("update public.meme_translations set status='stale' where meme_id = (select id from public.memes where short_id='l2gate10');").await;
    let hidden = get(app, "/_axum/en/search/suggestions?q=ohiryeo").await;
    assert_eq!(body(&hidden), json!([]));
    let hidden = get(app, "/_axum/en/search/body?q=ohiryeo").await;
    assert_eq!(body(&hidden)["results"], 0);
    let missing = get(app, target).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(missing.header("content-language"), Some("en"));
    assert!(missing.body.contains("English meme entry not found"));
    assert!(!missing.body.contains("이 밈은... 아직 없네요"));
    assert!(missing.body.contains("noindex, follow"));
    assert!(missing.header("location").is_none());
    assert!(missing.body.contains("Open the Korean-language edition"));
    assert!(
        missing
            .body
            .contains("href=\"/memes/l2gate10-renewal-l2-10\"")
    );

    let merged = get(merge_app, "/en/memes/l2alias0-old").await;
    assert_eq!(merged.status, StatusCode::NOT_FOUND);
    assert_eq!(merged.header("content-language"), Some("en"));
    assert!(merged.header("location").is_none());
    assert!(merged.body.contains("Open the Korean-language edition"));
    assert!(
        merged
            .body
            .contains(r#"href="/memes/l2gate10-renewal-l2-10""#)
    );
    // Non-English editions retain the established Korean winner redirect.
    let japanese = get(merge_app, "/ja/memes/l2alias0-old").await;
    assert_eq!(japanese.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        japanese.header("location"),
        Some("/memes/l2gate10-renewal-l2-10")
    );

    // Searching the Korean name still finds the public Korean source on the
    // Korean page, but an English page/suggestion must not fall back to it.
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    serializer.append_pair("q", "정상 문서");
    let query = serializer.finish();
    let korean = get(app, &format!("/search?{query}")).await;
    let original = "/memes/l2gate10-renewal-l2-10";
    assert_eq!(korean.status, StatusCode::OK);
    assert!(korean.body.contains(original));
    let korean_detail = get(app, original).await;
    assert_eq!(korean_detail.status, StatusCode::OK);
    assert!(korean_detail.body.contains("정상 문서"));
    assert!(
        korean_detail
            .body
            .contains("https://example.org/l2gate10/1")
    );
    let suggestions = get(app, &format!("/_axum/en/search/suggestions?{query}")).await;
    assert_eq!(body(&suggestions), json!([]));
    let english = get(app, &format!("/_axum/en/search/body?{query}")).await;
    let english = body(&english);
    assert_eq!(english["results"], 0);
    let html = english["html"].as_str().unwrap();
    assert!(html.contains("No reviewed English translation available"));
    assert!(html.contains("data-localized-search-original-action"));
    assert!(!html.contains(original));
    cleanup().await;
}
