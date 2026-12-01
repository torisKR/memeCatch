mod common;

use axum::http::StatusCode;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};
use memecatch_server::pages::works;

const FIXTURE: &str = "
    insert into public.memes
        (short_id, title, slug, summary, description, origin, category, safety_level,
         moderation_status, origin_kind, published_at)
    select short_id, title, 'kmdb-test-' || short_id, '문서 요약', '문서 뜻', '문서 유래',
           'phrase', 'green', status::public.moderation_status, 'catalog', now()
      from (values ('s64tpdwu', '친구 영상 A', 'approved'),
                   ('dbjgg4vn', '친구 영상 B', 'approved'),
                   ('xyfnse8f', '친구 영상 C', 'limited'),
                   ('6d2gv3zv', '비공개 작품 밈', 'rejected'),
                   ('m636h8p8', '타짜 영상 A', 'approved'),
                   ('suqzav8y', '타짜 영상 B', 'approved'),
                   ('tc692cm4', '타짜 검수 철회', 'approved')) as m(short_id, title, status);

    insert into public.meme_contents
        (meme_id, type, platform, content_id, url, moderation_status, availability)
    select id, 'embed', 'YouTube', content_id, 'https://www.youtube.com/watch?v=' || content_id,
           'approved', 'live'
      from public.memes
      join (values ('s64tpdwu', 'KMDbTest001'), ('dbjgg4vn', 'KMDbTest002'),
                   ('xyfnse8f', 'KMDbTest003'), ('6d2gv3zv', 'KMDbTest004'),
                   ('m636h8p8', 'KMDbTest005'), ('suqzav8y', 'KMDbTest006'),
                   ('tc692cm4', 'KMDbTest007')) as c(short_id, content_id) using (short_id);

    insert into public.media_sources (id, platform, external_id, canonical_url, public_status, removed_at)
    values ('5b7c56e8-5cf4-4705-93b1-b778be2a6943', 'youtube', 'KMDbTest007',
            'https://www.youtube.com/watch?v=KMDbTest007', 'private', now());
    insert into public.meme_media (meme_id, source_id, source_role, rights_basis, review_state)
    select id, '5b7c56e8-5cf4-4705-93b1-b778be2a6943', 'original', 'official_embed', 'approved'
      from public.memes where short_id = 'tc692cm4';
";
const CLEANUP: &str = "
    delete from public.memes where slug like 'kmdb-test-%';
    delete from public.media_sources where id = '5b7c56e8-5cf4-4705-93b1-b778be2a6943';
";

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
async fn a_work_requires_three_public_memes_with_available_video() {
    let url = common::database_url();
    let db = Db::connect_lazy(&url, 2).unwrap();
    execute(&db, CLEANUP).await;
    execute(&db, FIXTURE).await;

    let app = common::spawn_app(common::config(&url, &[])).await;
    let friend = common::get(app, "/works/friend-2001").await;
    let tazza = common::get(app, "/works/tazza-2006").await;
    let non_candidate = common::get(app, "/works/my-sassy-girl-2001").await;
    let missing = common::get(app, "/works/no-such-work").await;
    let friend_available = works::hub_is_available(&db, "friend-2001").await.unwrap();
    let tazza_available = works::hub_is_available(&db, "tazza-2006").await.unwrap();

    execute(
        &db,
        "update public.meme_contents set availability = 'dead' where content_id = 'KMDbTest003'",
    )
    .await;
    let lost_video = common::get(app, "/works/friend-2001").await;
    execute(&db, CLEANUP).await;

    assert_eq!(friend.status, StatusCode::OK);
    assert!(friend.body.contains(r#""@type":"Movie""#));
    assert!(friend.body.contains("이 작품의 밈 3개"));
    assert!(friend.body.contains("편집 소개 출처"));
    assert!(friend.body.contains("KMDb(한국영상자료원) 작품 상세"));
    for title in ["친구 영상 A", "친구 영상 B", "친구 영상 C"] {
        assert!(friend.body.contains(title));
    }
    assert!(!friend.body.contains("비공개 작품 밈"));
    assert!(friend_available);
    assert!(!tazza_available);
    for response in [tazza, non_candidate, missing, lost_video] {
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        assert!(
            response
                .body
                .contains(r#"name="robots" content="noindex, follow""#)
        );
    }
}
