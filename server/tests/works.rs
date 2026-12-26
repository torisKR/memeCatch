mod common;

use axum::http::StatusCode;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};

// Every listed meme passes the publication gate (`content_depth::is_publishable`):
// an approved, live YouTube embed, two non-wiki sources and indexable prose.
// 타짜's third meme has one source, so only two of its memes are public.
const FIXTURE: &str = "
    insert into public.memes
        (short_id, title, slug, summary, description, origin, category, safety_level,
         moderation_status, origin_kind, published_at)
    select short_id, title, 'kmdb-test-' || short_id, '문서 요약',
           repeat(title || ' 장면을 인용하는 문장. ', 30),
           repeat(title || ' 대사가 나온 작품의 장면. ', 5),
           'phrase', 'green', status::public.moderation_status, 'catalog', now()
      from (values ('s64tpdwu', '친구 영상 A', 'approved'),
                   ('dbjgg4vn', '친구 영상 B', 'approved'),
                   ('xyfnse8f', '친구 영상 C', 'limited'),
                   ('6d2gv3zv', '비공개 작품 밈', 'rejected'),
                   ('m636h8p8', '타짜 영상 A', 'approved'),
                   ('suqzav8y', '타짜 영상 B', 'approved'),
                   ('tc692cm4', '타짜 출처 하나', 'approved')) as m(short_id, title, status);

    insert into public.meme_sources (meme_id, source_url, platform)
    select id, 'https://example.org/kmdb-test/' || short_id || '/' || slot, 'web'
      from public.memes cross join generate_series(1, 2) slot
     where slug like 'kmdb-test-%' and (short_id <> 'tc692cm4' or slot = 1);

    insert into public.meme_contents
        (meme_id, type, platform, content_id, url, moderation_status, availability)
    select id, 'embed', 'YouTube', content_id, 'https://www.youtube.com/watch?v=' || content_id,
           'approved', 'live'
      from public.memes
      join (values ('s64tpdwu', 'KMDbTest001'), ('dbjgg4vn', 'KMDbTest002'),
                   ('xyfnse8f', 'KMDbTest003'), ('6d2gv3zv', 'KMDbTest004'),
                   ('m636h8p8', 'KMDbTest005'), ('suqzav8y', 'KMDbTest006'),
                   ('tc692cm4', 'KMDbTest007')) as c(short_id, content_id) using (short_id);
";
const CLEANUP: &str = "delete from public.memes where slug like 'kmdb-test-%';";
const ADS: &[(&str, &str)] = &[
    ("NEXT_PUBLIC_ADSENSE_CLIENT", "ca-pub-3004906966180197"),
    ("ADS_LOADER", "on"),
    ("ADS_SLOTS", "on"),
    ("ADSENSE_SLOT_INARTICLE", "111"),
    ("ADSENSE_SLOT_DISPLAY", "222"),
];

async fn execute(db: &Db, sql: &'static str) {
    db.with_identity(
        &DbIdentity::service_role(),
        IdentityOptions::default(),
        move |conn| {
            Box::pin(async move {
                sqlx::raw_sql(sql).execute(conn).await?;
                Ok::<(), sqlx::Error>(())
            })
        },
    )
    .await
    .expect("test SQL");
}

#[tokio::test]
async fn a_work_hub_lists_three_memes_that_pass_the_publication_gate() {
    let url = common::database_url();
    let db = Db::connect_lazy(&url, 2).unwrap();
    execute(&db, CLEANUP).await;
    execute(&db, FIXTURE).await;

    let app = common::spawn_app(common::config(&url, ADS)).await;
    let friend = common::get(app, "/works/friend-2001").await;
    let tazza = common::get(app, "/works/tazza-2006").await;
    let non_candidate = common::get(app, "/works/my-sassy-girl-2001").await;
    let missing = common::get(app, "/works/no-such-work").await;
    let sitemap = common::get(app, "/sitemap.xml").await;
    let index = common::get(app, "/works").await;
    let detail = common::get(app, "/memes/s64tpdwu-kmdb-test-s64tpdwu").await;

    execute(
        &db,
        "update public.meme_contents set availability = 'dead' where content_id = 'KMDbTest003'",
    )
    .await;
    // A new app: the first one keeps the directory it read.
    let app = common::spawn_app(common::config(&url, ADS)).await;
    let lost_video = common::get(app, "/works/friend-2001").await;
    let no_index = common::get(app, "/works").await;
    execute(&db, CLEANUP).await;

    assert_eq!(friend.status, StatusCode::OK);
    assert!(friend.body.contains(r#""@type":"Movie""#));
    assert!(friend.body.contains(r#""@type":"Article""#));
    assert!(friend.body.contains(r#"href="/about#editor""#));
    assert!(friend.body.contains("이 작품의 밈 3개"));
    assert!(friend.body.contains("편집 소개 출처"));
    assert!(friend.body.contains("KMDb(한국영상자료원) 작품 상세"));
    for title in ["친구 영상 A", "친구 영상 B", "친구 영상 C"] {
        assert!(friend.body.contains(title));
    }
    assert!(!friend.body.contains("비공개 작품 밈"));
    // A public hub without a matched original comparison stays ad-free.
    assert!(!friend.body.contains("data-ads="));
    assert!(!friend.body.contains("data-work-practice"));
    assert!(!friend.body.contains("work-after-list"));

    // The list of hubs, which the frame links once a hub is public.
    assert_eq!(index.status, StatusCode::OK);
    assert!(
        index
            .body
            .contains("어느 작품에서 나왔는지 찾을 수 있는 목록")
    );
    assert!(!index.body.contains("noindex, follow"));
    assert!(index.body.contains(r#"href="/works/friend-2001""#));
    assert!(!index.body.contains(r#"href="/works/tazza-2006""#));
    assert!(index.body.contains(r#"href="/works""#));

    // The meme's page shows its work and links the public hub.
    assert_eq!(detail.status, StatusCode::OK);
    assert!(detail.body.contains(r#"data-detail-order="work""#));
    assert!(detail.body.contains("이 밈이 나온 작품"));
    assert!(detail.body.contains(r#"href="/works/friend-2001""#));

    // The sitemap lists the hubs the route serves.
    assert!(sitemap.body.contains("/works/friend-2001</loc>"));
    assert!(sitemap.body.contains("/works</loc>"));
    assert!(!sitemap.body.contains("/works/tazza-2006"));

    for response in [tazza, non_candidate, missing, lost_video, no_index] {
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        assert!(
            response
                .body
                .contains(r#"name="robots" content="noindex, follow""#)
        );
        assert!(!response.body.contains("data-ads="));
    }
}
