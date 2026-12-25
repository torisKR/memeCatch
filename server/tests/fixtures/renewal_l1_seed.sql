-- The memes of tests/renewal_detail.rs (lane L1, 02 §6.2). Every slug starts
-- with `renewal-l1-` and every tag name too, so the test can delete them.
-- Run as service_role, after tests/fixtures/r1_reviewer.sql (the reviewer
-- of the translations).
--
--   rl1main1  public; caution, usage note, contexts that differ, two tags
--             shared with rl1rel01 and rl1rel02, a content review date, four
--             translations (en 3xx, ja 249, zh 250, zh-tw 3xx prose chars)
--   rl1dup01  public; its origin repeats its meaning, one context level,
--             two tags shared with rl1solo1 only, no content review date
--   rl1rel01 (a challenge), rl1rel02 (a drama line), rl1solo1  public relatives
--   rl1popul  public, same category, the highest trend score, no tags
--   rl1early  public; content reviewed before it was first published
--   rl1art01  public; a phrase card is its representative, a video is not
--   rl1art02  the same with one source: not public, keeps the card
--   rl1red01  public, red signal
--   rl1loser  public; the fixture merge list sends it to rl1main1

insert into public.tags (name) values
  ('renewal-l1-a'), ('renewal-l1-b'), ('renewal-l1-c'), ('renewal-l1-d');

insert into public.memes
  (short_id, slug, title, summary, description, origin, usage_note, caution,
   usage_examples, usage_context, category, origin_year, year_precision,
   safety_level, moderation_status, published_at, content_reviewed_at, trend_score)
select v.short_id, 'renewal-l1-' || v.slug, v.title, v.title || '를 한 줄로 풀면 상황을 웃어넘기는 말',
       coalesce(v.description,
         v.title || '은 친구들 사이에서 곤란한 상황을 짧게 정리할 때 쓰는 표현이다. '
         || '처음에는 한 커뮤니티 게시글의 댓글에서 쓰였고 이후 짧은 영상 플랫폼으로 퍼졌다. '
         || '지금은 일상 대화에서 가볍게 웃음을 주려고 덧붙이는 말로 자리 잡았다. '
         || '문장 끝에 붙여 쓰거나 단독으로 답장할 때도 어색하지 않게 통한다.'),
       coalesce(v.origin,
         v.title || ' 표현은 2020년 무렵 한 인터넷 방송 진행자가 시청자 채팅에 답하던 중 '
         || '처음 쓴 것으로 알려져 있으며 그 장면이 짧은 영상으로 퍼졌다.'),
       v.usage_note, v.caution,
       coalesce(v.examples,
         jsonb_build_array(
           jsonb_build_object('situation', '단톡방에서', 'text', v.title || ' 그 자체네'),
           jsonb_build_object('situation', '친구에게 답장할 때', 'text', '오늘 완전 ' || v.title || '였어'))),
       v.contexts, 'phrase', 2020, 'year', v.safety::public.safety_level, 'approved',
       '2026-07-10T00:00:00+00:00', v.reviewed, v.trend
  from (values
    ('rl1main1', 'main', '테스트밈',
     '회의가 끝없이 이어질 때 지친 마음을 가볍게 털어놓는 말이다. 직장인 커뮤니티에서 반쯤 농담으로 피로를 나눌 때 주로 쓴다. '
     || '상대를 탓하기보다 상황 자체를 웃어넘기려는 뉘앙스가 강하다. 짧게 줄여 쓰거나 이모티콘과 함께 붙이는 경우도 많다. '
     || '비슷한 말보다 덜 공격적으로 들려서 단체 대화방에서도 부담 없이 쓰인다.',
     '2019년 가을 방송된 여행 예능에서 한 출연자가 버스가 늦어지자 카메라를 보며 중얼거린 장면이 처음으로 화제가 되었다.',
     '가까운 동료나 친구에게 피곤함을 가볍게 알릴 때 쓰면 자연스럽게 받아들여진다.',
     '처음 만난 사람이나 윗사람 앞에서는 불평으로 들릴 수 있으니 쓰지 않는 편이 낫다.',
     '[{"situation": "회의가 길어질 때", "text": "오늘도 회의 끝이 안 보이네, 진짜 테스트밈이다"},
       {"situation": "야근하는 친구에게", "text": "너도 테스트밈 상태구나, 얼른 퇴근하자"},
       {"situation": "기사 제목", "text": "이쯤 되면 테스트밈", "place": "테스트 신문 기사",
        "source_url": "https://news.example.org/usage-1", "observed_on": "2026-05-14"}]'::jsonb,
     '{"work": "yellow", "friends": "green", "family": "green", "sns": "yellow"}'::jsonb,
     'green', '2026-11-25T16:00:00+00:00'::timestamptz, 10::float8),
    ('rl1dup01', 'dup', '겹침밈',
     '겹침밈은 친구들 사이에서 곤란한 상황을 짧게 정리할 때 쓰는 표현이다. '
     || '2018년 한 게임 방송에서 해설자가 실수를 덮으려고 외친 말이 처음이다. '
     || '누군가 실수했을 때 분위기를 풀려고 일부러 크게 외치는 경우가 많다. '
     || '지금은 일상 대화에서 가볍게 웃음을 주려고 덧붙이는 말로 자리 잡았다. '
     || '문장 끝에 붙여 쓰거나 단독으로 답장할 때도 어색하지 않게 통한다.',
     '2018년, 한 게임 방송에서 해설자가 실수를 덮으려고 외친 말이 처음이다!',
     null, null, null,
     '{"work": "green", "friends": "green", "family": "green", "sns": "green"}'::jsonb,
     'green', null, 5),
    ('rl1rel01', 'rel-one', '이웃밈하나', null, null, null, null, null, '{}'::jsonb, 'green', null, 4),
    ('rl1rel02', 'rel-two', '이웃밈둘', null, null, null, null, null, '{}'::jsonb, 'green', null, 3),
    ('rl1solo1', 'solo', '외톨밈', null, null, null, null, null, '{}'::jsonb, 'green', null, 2),
    ('rl1popul', 'popular', '인기밈', null, null, null, null, null, '{}'::jsonb, 'green', null, 9999),
    ('rl1early', 'early', '이른밈', null, null, null, null, null, '{}'::jsonb, 'green',
     '2026-01-01T00:00:00+00:00'::timestamptz, 1),
    ('rl1art01', 'art', '카드밈', null, null, null, null, null, '{}'::jsonb, 'green', null, 1),
    ('rl1art02', 'art-private', '카드밈둘', null, null, null, null, null, '{}'::jsonb, 'green', null, 1),
    ('rl1red01', 'red', '위험밈', null, null, null, null, null, '{}'::jsonb, 'red', null, 1),
    ('rl1loser', 'loser', '패자밈', null, null, null, null, null, '{}'::jsonb, 'green', null, 1)
  ) as v(short_id, slug, title, description, origin, usage_note, caution, examples, contexts,
         safety, reviewed, trend);

-- The three kinds the e2e walks: a phrase (rl1main1), a challenge, a drama line.
update public.memes set category = 'challenge' where short_id = 'rl1rel01';
update public.memes set category = 'comment' where short_id = 'rl1rel02';

-- One live YouTube video each (rl1main1's is the YouTube IFrame API demo, which any site may embed).
insert into public.meme_contents
  (meme_id, type, platform, content_id, url, caption, is_representative, availability)
select m.id, 'video', 'youtube', v.video, 'https://www.youtube.com/watch?v=' || v.video,
       v.caption, m.short_id not in ('rl1art01', 'rl1art02'), 'live'
  from public.memes m
  join (values
    ('rl1main1', 'M7lc1UVf-VE', '출연자가 버스 정류장에서 혼잣말하는 장면'),
    ('rl1dup01', 'rl1dup01vid', null), ('rl1rel01', 'rl1rel01vid', null),
    ('rl1rel02', 'rl1rel02vid', null), ('rl1solo1', 'rl1solo1vid', null),
    ('rl1popul', 'rl1populvid', null), ('rl1early', 'rl1earlyvid', null),
    ('rl1art01', 'rl1art01vid', null), ('rl1art02', 'rl1art02vid', null),
    ('rl1red01', 'rl1red01vid', null), ('rl1loser', 'rl1loservid', null)
  ) as v(short_id, video, caption) on v.short_id = m.short_id;

-- The phrase cards: what a public document must never open with.
insert into public.meme_contents (meme_id, type, thumbnail_url, is_representative, availability)
select id, 'image', 'https://catchmeme.com/api/media/meme-card-art/' || short_id || '.jpg', true, 'live'
  from public.memes where short_id in ('rl1art01', 'rl1art02');

-- Two independent sources each (rl1art02 has the news one only).
insert into public.meme_sources (meme_id, platform, source_url, title, creator_name, captured_at)
select m.id, s.platform, s.url_prefix || m.short_id, s.title_prefix || m.title, s.creator,
       '2026-03-04T05:06:07+00:00'
  from public.memes m
  cross join (values
    ('Web', 'https://news.example.org/', '기사: ', '테스트 신문'),
    ('나무위키', 'https://namu.wiki/w/', '나무위키: ', '나무위키')
  ) as s(platform, url_prefix, title_prefix, creator)
 where m.slug like 'renewal-l1-%'
   and not (m.short_id = 'rl1art02' and s.platform = '나무위키');

-- The channel of rl1main1's scene, as a reviewed source stores it.
insert into public.meme_sources (meme_id, platform, source_url, title, creator_name)
select id, 'YouTube', 'https://www.youtube.com/watch?v=M7lc1UVf-VE', '원본 영상', '테스트 공식 채널'
  from public.memes where short_id = 'rl1main1';

insert into public.meme_tags_map (meme_id, tag_id)
select m.id, t.id
  from public.memes m
  join (values
    ('rl1main1', 'renewal-l1-a'), ('rl1main1', 'renewal-l1-b'),
    ('rl1rel01', 'renewal-l1-a'), ('rl1rel01', 'renewal-l1-b'),
    ('rl1rel02', 'renewal-l1-a'), ('rl1rel02', 'renewal-l1-b'),
    ('rl1dup01', 'renewal-l1-c'), ('rl1dup01', 'renewal-l1-d'),
    ('rl1solo1', 'renewal-l1-c'), ('rl1solo1', 'renewal-l1-d')
  ) as v(short_id, tag) on v.short_id = m.short_id
  join public.tags t on t.name = v.tag;

-- Reviewed, current translations of rl1main1. Prose (description, origin,
-- note, caution, examples): en and zh-tw well over 250, ja 249, zh 250.
insert into public.meme_translations
  (meme_id, locale, localized_slug, title, summary, description, origin, usage_note, status,
   source_updated_at, provider, model, reviewed_at, reviewed_by)
select m.id, v.locale, v.slug, v.title, v.summary, v.description, v.origin, v.note, 'reviewed',
       m.updated_at, 'test', 'test', now(), 'a1000000-0000-4000-8000-00000000ffff'
  from public.memes m
  cross join (values
    ('en', 'test-meme', 'Test meme', 'A light way to sigh about a meeting that never ends',
     'People say it when a meeting drags on and everyone is tired, half joking, to share the fatigue without blaming anyone. '
     || 'It is softer than similar complaints, so it works in group chats with coworkers and friends alike.',
     'It started in a 2019 travel show, when a cast member muttered it to the camera while waiting for a late bus.',
     'Use it with close coworkers or friends to admit you are worn out.'),
    ('ja', 'tesuto-mimu', 'テストミーム', '終わらない会議をため息まじりに笑う言葉',
     repeat('説', 200), repeat('由', 49), null),
    ('zh', 'ceshi-miyin', '测试迷因', '用来自嘲开不完的会的说法',
     repeat('说', 200), repeat('源', 50), null),
    ('zh-tw', 'ceshi-miyin-tw', '測試迷因', '用來自嘲開不完的會的說法',
     repeat('說', 240), repeat('源', 60), null)
  ) as v(locale, slug, title, summary, description, origin, note)
 where m.short_id = 'rl1main1';
