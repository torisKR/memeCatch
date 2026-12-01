-- The publication rule of the renewal (docs/adsense/renewal-2026-12/02-plan.md
-- §4.2): a meme is listed only when its prose passes the index test (G), it has
-- an approved, available YouTube video (V) and two public sources, one of them
-- outside a wiki (S). The seeds before this one were written for the index test
-- alone. This one gives every public catalog meme that passes it, and has no
-- video at all, a YouTube video, and two web sources when it lacks them, so the
-- memes the scenarios expect listed stay listed. A meme the index test leaves
-- out is not touched: adding sources and a video raises the score, which would
-- list memes that were not listed before. A meme whose only videos are dead or
-- on another platform keeps them: the rule leaves it out, as intended.
--
-- `listed` is the index test of server/src/pages/content_depth.rs
-- (`content_depth`, `is_indexable`) in SQL. Lengths are in characters, which
-- is the UTF-16 length for the seeds' text.

create temporary table listed on commit drop as
with prose as (
  select m.id, m.short_id,
         char_length(btrim(coalesce(m.description, ''))) as description,
         case when btrim(coalesce(m.origin, '')) ~ '공개\s*Wikimedia\s*기록을\s*바탕으로' then 0
              else char_length(btrim(coalesce(m.origin, ''))) end as origin,
         char_length(btrim(coalesce(m.usage_note, ''))) as usage_note,
         char_length(btrim(coalesce(m.caution, ''))) as caution,
         examples.count as example_count,
         examples.chars as example_chars,
         (select count(distinct lower(btrim(s.source_url))) from public.meme_sources s
           where s.meme_id = m.id and s.hidden_from_public is not true
             and btrim(coalesce(s.source_url, '')) <> '') as source_count,
         exists (select 1 from public.meme_contents c
                  where c.meme_id = m.id and c.moderation_status = 'approved'
                    and coalesce(c.availability::text, '') not in ('dead', 'region_blocked')) as renderable,
         (select count(*) from public.meme_tags_map t where t.meme_id = m.id) as tags
    from public.memes m
    cross join lateral (
      select count(*) as count,
             coalesce(sum(char_length(btrim(e->>'situation')) + char_length(btrim(e->>'text'))), 0) as chars
        from jsonb_array_elements(case when jsonb_typeof(m.usage_examples) = 'array'
                                       then m.usage_examples else '[]'::jsonb end) e
       where jsonb_typeof(e->'situation') = 'string' and jsonb_typeof(e->'text') = 'string'
         and btrim(e->>'situation') <> '' and btrim(e->>'text') <> ''
    ) examples
   where m.moderation_status in ('approved', 'limited')
     and m.origin_kind is distinct from 'house_original'
)
select id, short_id from prose
 where description + origin
       + case when usage_note >= 40 then usage_note else 0 end
       + case when caution >= 40 then caution else 0 end
       + example_chars >= 250
   and (case when description >= 400 then 3 when description >= 250 then 2 when description >= 150 then 1 else 0 end)
       + (case when origin >= 60 then 2 when origin >= 30 then 1 else 0 end)
       + least(example_count, 2) + least(source_count, 2) + renderable::int
       + (usage_note >= 40)::int + (caution >= 40)::int + (tags >= 3)::int >= 5;

insert into public.meme_contents (meme_id, type, platform, content_id, url, availability, moderation_status)
select l.id, 'video', 'YouTube', left(md5(l.short_id), 11),
       'https://www.youtube.com/watch?v=' || left(md5(l.short_id), 11), 'unchecked', 'approved'
  from listed l
 where not exists (select 1 from public.meme_contents c
                    where c.meme_id = l.id and c.type in ('video', 'embed'))
 order by l.short_id;

insert into public.meme_sources (meme_id, platform, source_url, title)
select l.id, 'web', 'https://example.org/behaviour/' || l.short_id || '/' || n, '검증 출처 ' || n
  from listed l, generate_series(1, 2) n
 cross join lateral (
   select count(distinct lower(btrim(s.source_url))) as documents,
          count(*) filter (where s.source_url !~* '^https?://(namu\.wiki|[a-z-]+\.wikipedia\.org)/') as outside_wiki
     from public.meme_sources s
    where s.meme_id = l.id and s.hidden_from_public is not true
      and btrim(coalesce(s.source_url, '')) <> ''
 ) public_sources
 where public_sources.documents < 2 or public_sources.outside_wiki = 0
 order by l.short_id, n;

-- A translation is listed only with 250 characters of prose
-- (`content_depth::localized_prose_chars`, 02-plan §4.6). The edition pages
-- do not print a translation's usage examples, so a reviewed translation of
-- a listed meme that is shorter gets one more example of about 300
-- characters. Replica mode keeps the update trigger from moving `updated_at`.
set local session_replication_role = replica;
update public.meme_translations t
   set usage_examples = coalesce(case when jsonb_typeof(t.usage_examples) = 'array' then t.usage_examples end, '[]'::jsonb)
       || jsonb_build_array(jsonb_build_object(
            'situation', 'In a group chat',
            'text', repeat('An example sentence long enough to count. ', 7)))
  from listed l
 where t.meme_id = l.id and t.status = 'reviewed'
   and char_length(btrim(coalesce(t.description, ''))) + char_length(btrim(coalesce(t.origin, '')))
       + char_length(btrim(coalesce(t.usage_note, ''))) + char_length(btrim(coalesce(t.caution, '')))
       + coalesce((select sum(char_length(btrim(e->>'situation')) + char_length(btrim(e->>'text')))
                     from jsonb_array_elements(case when jsonb_typeof(t.usage_examples) = 'array'
                                                    then t.usage_examples else '[]'::jsonb end) e
                    where jsonb_typeof(e->'situation') = 'string' and jsonb_typeof(e->'text') = 'string'
                      and btrim(e->>'situation') <> '' and btrim(e->>'text') <> ''), 0) < 250;

-- Name search has a qualified database match without an image or a curated card.
insert into public.memes (short_id,slug,title,summary,description,origin,category,moderation_status,trend_score)
values ('q1seek01','renewal-search-sample','renewalneedle 검색 표본','검색 화면 표본',
        repeat('체크한 문장을 뜻과 쓰임에 맞게 설명한다. ',16),
        repeat('원본 기록을 두 곳 대조해서 유래를 설명한다. ',8),
        'phrase','approved',-10000);

-- Keep just a few feed fixtures eligible on each platform; include one
-- eligible red card and one without YouTube to exercise both exclusions.
update public.memes
   set description = repeat('공개 심사를 마친 밈의 뜻을 설명한다. ',16),
       origin = repeat('이 표현이 퍼진 맥락을 출처에서 확인했다. ',8)
 where short_id in ('pggl0001','pggl0002','pggl0042','pggl0053','pggl0054','pggl0055','pggl0060','pggl0061');
insert into public.meme_sources (meme_id,platform,source_url)
select id,'web','https://example.org/q1-fixture/' || short_id || '/' || n
  from public.memes cross join generate_series(1,2) n
 where short_id in ('q1seek01','pggl0001','pggl0002','pggl0042','pggl0053','pggl0054',
                    'pggl0055','pggl0060','pggl0061','pgb2tik3','pgb2rel4','pgb2pst5','pgb2ver6','pgb2two7');
insert into public.meme_contents (meme_id,type,platform,content_id,availability,moderation_status)
select id,'video','YouTube',left(md5(short_id),11),'unchecked','approved'
  from public.memes
 where short_id in ('q1seek01','pggl0053','pggl0054','pggl0060','pggl0061','pgb2tik3','pgb2rel4','pgb2pst5','pgb2ver6','pgb2two7');
