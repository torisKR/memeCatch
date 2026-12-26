-- Use only against the isolated test database from server/scripts/test-db.sh.
delete from public.memes where slug like 'renewal-l2-%';

insert into public.memes
 (id, short_id, slug, title, summary, description, origin, moderation_status,
  origin_kind, doc_class, safety_level, published_at, content_reviewed_at, updated_at, trend_score)
select ('a2000000-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
       short_id, 'renewal-l2-' || n, title, title || ' 뜻',
       repeat(title || '에 쓰는 문장. ', 40), repeat(title || '의 검증된 유래. ', 10),
       status::public.moderation_status, kind, doc_class, safety::public.safety_level,
       '2026-02-01 UTC', reviewed_at::timestamptz, '2026-03-01 UTC', 100000 - n
from (values
 (1, 'l2gate01', '영상 없음', 'approved', 'catalog', 'meme', 'green', null),
 (2, 'l2gate02', '틱톡만 있음', 'approved', 'catalog', 'meme', 'green', null),
 (3, 'l2gate03', '영상 삭제됨', 'approved', 'catalog', 'meme', 'green', null),
 (4, 'l2gate04', '출처 하나', 'approved', 'catalog', 'meme', 'green', null),
 (5, 'l2gate05', '위키 두 곳', 'approved', 'catalog', 'meme', 'green', null),
 (6, 'l2gate06', '자체 제작', 'pending', 'house_original', 'meme', 'green', null),
 (7, 'l2gate07', '사건 기록', 'limited', 'catalog', 'event', 'red', null),
 (8, 'l2gate08', '제한 공개', 'limited', 'catalog', 'meme', 'green', null),
 (9, 'l2gate09', '빨간 판정', 'approved', 'catalog', 'meme', 'red', '2026-02-12 UTC'),
 (10, 'l2gate10', '정상 문서', 'approved', 'catalog', 'meme', 'green', null),
 (11, 'l2gate11', '검토 날짜 순서', 'approved', 'catalog', 'meme', 'green', '2026-01-12 UTC'),
 (12, 'l2gate12', '비공개 원문', 'rights_checking', 'catalog', 'meme', 'green', null),
 (13, 'l2gate13', '가드 거부', 'rights_checking', 'catalog', 'meme', 'green', null),
 (14, 'l2gate14', '정상 문서', 'rights_checking', 'catalog', 'meme', 'green', null),
 (15, 'cssqxwmb', '통합 패자', 'limited', 'catalog', 'event', 'red', null),
 (16, '38fj4jdb', '민감한 공개 문서', 'approved', 'catalog', 'meme', 'red', null),
 (17, 'l2gate17', '산문 보강', 'approved', 'catalog', 'meme', 'green', null),
 (18, 'l2gate18', '번역 날짜 역전', 'approved', 'catalog', 'meme', 'green', null)
) fixture(n, short_id, title, status, kind, doc_class, safety, reviewed_at);

insert into public.meme_sources (meme_id, source_url, platform, source_role, rights_basis)
select id, case
  when short_id = 'l2gate05' and slot = 1 then 'https://namu.wiki/w/example'
  when short_id = 'l2gate05' then 'https://ko.wikipedia.org/wiki/example'
  else 'https://example.org/' || short_id || '/' || slot
 end, 'web',
 case when short_id = 'l2gate06' and slot = 1 then 'original' end,
 case when short_id = 'l2gate06' and slot = 1 then 'creator_permission' end
from public.memes cross join generate_series(1,2) slot
where slug like 'renewal-l2-%' and (short_id <> 'l2gate04' or slot = 1);

update public.memes set moderation_status = 'fact_checking' where short_id = 'l2gate06';
update public.memes set moderation_status = 'rights_checking' where short_id = 'l2gate06';
update public.memes set moderation_status = 'approved', house_rights_attested_at = now()
 where short_id = 'l2gate06';

update public.memes set description = '짧음', origin = '' where short_id = 'l2gate17';

-- Three real uses each: only a document that keeps its uses is indexed.
update public.memes set usage_examples = (
  select jsonb_agg(jsonb_build_object('situation', '기사', 'text', '예' || n, 'place', '예시 신문', 'reuse_note', '배역의 호칭을 선수의 별명으로 바꿨다.',
           'source_url', 'https://news.example.org/' || short_id || '/' || n, 'observed_on', '2026-01-0' || n))
    from generate_series(1, 3) n)
 where slug like 'renewal-l2-%';

insert into public.meme_contents (meme_id, platform, type, availability, url, thumbnail_url, content_id, is_representative)
select id, case when short_id = 'l2gate02' then 'TikTok' else 'YouTube' end,
       'embed', (case when short_id = 'l2gate03' then 'dead' else 'live' end)::public.availability_status,
       case when short_id = 'l2gate02' then 'https://www.tiktok.com/@fixture/video/7312345678901234567'
         else 'https://www.youtube.com/watch?v=test_' || right(id::text, 6) end,
       'https://i.ytimg.com/vi/test_' || right(id::text, 6) || '/hqdefault.jpg',
       'test_' || right(id::text, 6), true
from public.memes where short_id in
 ('l2gate02', 'l2gate03', 'l2gate04', 'l2gate05', 'l2gate09', 'l2gate10',
  'l2gate11', 'l2gate12', 'l2gate14', 'l2gate17', 'l2gate18');

insert into public.meme_translations
 (meme_id, locale, localized_slug, title, summary, description, origin, status, source_updated_at,
  provider, model, reviewed_at, reviewed_by, updated_at)
select id, 'en', slug || '-en', 'Fixture ' || short_id, 'Fixture summary',
       repeat('a', case when short_id = 'l2gate10' then 248 else 249 end),
       'b', 'reviewed', updated_at, 'fixture', 'fixture', '2026-03-02 UTC',
       '__REVIEWER__'::uuid,
       (case when short_id = 'l2gate18' then '2026-01-10 UTC' else '2026-03-02 UTC' end)::timestamptz
from public.memes where short_id in ('l2gate09','l2gate10','l2gate12','l2gate18');
