mod common;

use axum::http::StatusCode;
use memecatch_server::db::{Db, DbIdentity, IdentityOptions};

const FIXTURE: &str = "
    insert into public.kmdb_works
        (kmdb_id, slug, title, production_year, directors, principal_cast, production_companies,
         kmdb_url, source_url, source_label, source_license, imported_on)
    select id, slug, '테스트 작품 ' || slug, 2001, array['감독 이름'], array['배우 이름'], array['제작사 이름'],
           'https://www.kmdb.or.kr/db/kor/detail/movie/Z/' || substr(id, 2),
           'https://www.data.go.kr/data/15109019/fileData.do',
           '한국영상자료원 KMDb(공공데이터포털)', '이용허락범위 제한 없음', current_date
      from (values ('Z91001', 'kmdb-test-many'), ('Z91002', 'kmdb-test-one'),
                   ('Z91003', 'kmdb-test-empty')) as w(id, slug);

    insert into public.memes
        (short_id, title, slug, summary, description, origin, category, safety_level,
         moderation_status, origin_kind, published_at)
    select short_id, title, 'kmdb-test-' || short_id, '문서 요약', '문서 뜻', '문서 유래',
           'phrase', 'green', status::public.moderation_status, 'catalog', now()
      from (values ('wkmdb001', '공개 영상 밈 A', 'approved'),
                   ('wkmdb002', '공개 영상 밈 B', 'limited'),
                   ('wkmdb003', '비공개 영상 밈', 'rejected'),
                   ('wkmdb004', '영상 없는 밈', 'approved'),
                   ('wkmdb005', '삭제된 영상 밈', 'approved'),
                   ('wkmdb006', '검토 중인 연결', 'approved'),
                   ('wkmdb007', '검증하지 않은 인스타그램 게시물', 'approved'),
                   ('wkmdb008', '삭제된 원본 영상 밈', 'approved')) as m(short_id, title, status);

    insert into public.meme_contents
        (meme_id, type, platform, content_id, url, moderation_status, availability)
    select id, 'embed', 'YouTube', content_id, 'https://www.youtube.com/watch?v=' || content_id,
           'approved', availability::public.availability_status
      from public.memes
      join (values ('wkmdb001', 'KMDbTest001', 'live'), ('wkmdb002', 'KMDbTest002', 'live'),
                   ('wkmdb003', 'KMDbTest003', 'live'), ('wkmdb005', 'KMDbTest005', 'dead'),
                   ('wkmdb006', 'KMDbTest006', 'live'), ('wkmdb008', 'KMDbTest008', 'live'))
        as c(short_id, content_id, availability) using (short_id);
    insert into public.meme_contents (meme_id, type, platform, content_id, url, moderation_status, availability)
    select id, 'embed', 'Instagram', 'KmdbTest007', 'https://www.instagram.com/p/KmdbTest007/',
           'approved', 'live' from public.memes where short_id = 'wkmdb007';

    insert into public.media_sources (id, platform, external_id, canonical_url, public_status, removed_at)
    values ('5b7c56e8-5cf4-4705-93b1-b778be2a6943', 'youtube', 'KMDbTest008',
            'https://www.youtube.com/watch?v=KMDbTest008', 'private', now());
    insert into public.meme_media (meme_id, source_id, source_role, rights_basis, review_state)
    select id, '5b7c56e8-5cf4-4705-93b1-b778be2a6943', 'original', 'official_embed', 'approved'
      from public.memes where short_id = 'wkmdb008';

    insert into public.meme_works (meme_id, work_id, relation, confidence, verified_at)
    select id, 'Z91001', 'origin', case short_id when 'wkmdb006' then 'medium' else 'high' end, now()
      from public.memes where short_id between 'wkmdb001' and 'wkmdb008';
    insert into public.meme_works (meme_id, work_id, relation, confidence, verified_at)
    select id, case short_id when 'wkmdb001' then 'Z91002' else 'Z91003' end, 'origin', 'high', now()
      from public.memes where short_id in ('wkmdb001', 'wkmdb004');
";
const CLEANUP: &str = "
    delete from public.kmdb_works where kmdb_id in ('Z91001', 'Z91002', 'Z91003');
    delete from public.memes where short_id between 'wkmdb001' and 'wkmdb008';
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
async fn work_pages_and_sitemap_use_only_public_verified_video_links() {
    let url = common::database_url();
    let db = Db::connect_lazy(&url, 2).unwrap();
    execute(&db, CLEANUP).await;
    execute(&db, FIXTURE).await;

    let app = common::spawn_app(common::config(&url, &[])).await;
    let many = common::get(app, "/works/kmdb-test-many").await;
    let one = common::get(app, "/works/kmdb-test-one").await;
    let empty = common::get(app, "/works/kmdb-test-empty").await;
    let detail = common::get(app, "/memes/wkmdb001-kmdb-test-wkmdb001").await;
    let no_video = common::get(app, "/memes/wkmdb004-kmdb-test-wkmdb004").await;
    let blocked_video = common::get(app, "/memes/wkmdb008-kmdb-test-wkmdb008").await;
    let sitemap = common::get(app, "/sitemap.xml").await;
    execute(&db, CLEANUP).await;

    assert_eq!(many.status, StatusCode::OK);
    assert!(many.body.contains(r#""@type":"Movie""#));
    assert!(
        !many
            .body
            .contains(r#"name="robots" content="noindex, follow""#)
    );
    for visible in ["공개 영상 밈 A", "공개 영상 밈 B"] {
        assert!(many.body.contains(visible), "missing {visible}");
    }
    for hidden in [
        "wkmdb003", "wkmdb004", "wkmdb005", "wkmdb006", "wkmdb007", "wkmdb008",
    ] {
        assert!(!many.body.contains(hidden), "leaked {hidden}");
    }
    assert_eq!(one.status, StatusCode::OK);
    assert!(
        one.body
            .contains(r#"name="robots" content="noindex, follow""#)
    );
    assert!(!one.body.contains(r#""@type":"Movie""#));
    assert_eq!(empty.status, StatusCode::NOT_FOUND);
    assert_eq!(detail.status, StatusCode::OK);
    assert!(detail.body.contains("이 밈이 나온 작품"));
    assert!(detail.body.contains(r#"href="/works/kmdb-test-many""#));
    assert_eq!(no_video.status, StatusCode::OK);
    assert!(!no_video.body.contains("이 밈이 나온 작품"));
    assert_eq!(blocked_video.status, StatusCode::OK);
    assert!(!blocked_video.body.contains("이 밈이 나온 작품"));
    assert!(sitemap.body.contains("/works/kmdb-test-many</loc>"));
    assert!(!sitemap.body.contains("/works/kmdb-test-one"));
    assert!(!sitemap.body.contains("/works/kmdb-test-empty"));
}
