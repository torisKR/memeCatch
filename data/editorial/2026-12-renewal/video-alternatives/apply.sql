-- T10 대안 영상 적용: 영상 감사 뒤 영상이 남지 않는 밈 42개에 원본 장면 공식 HD 영상을 하나씩 붙인다.
-- 근거: docs/adsense/renewal-2026-12/qa/video-alternatives.csv(채택=Y). 적용 직전 check.md의 재검사를 먼저 통과해야 한다.
-- 순서: B1 배치를 만들기 전에 적용한다(이미 비공개된 밈은 영상만 붙고 다시 공개되지 않는다 — NOTICE로 알린다).
-- 실행: psql -v ON_ERROR_STOP=1 -f apply.sql > alt-inserted.csv
--   표준 출력은 넣은 행만 CSV(id,short_id,content_id)로 내보낸다. rollback.sql이 이 id만 지운다. 파일을 보관한다.
-- house_original 밈은 콘텐츠를 넣으면 트리거가 비공개로 내리므로 건너뛴다. 같은 영상이 이미 붙어 있으면 건너뛴다.
\set ON_ERROR_STOP on
\set QUIET on
begin;
create temp table t10_alt_values (short_id text, content_id text, caption text) on commit preserve rows;
insert into t10_alt_values values
  ($alt$25kmycfs$alt$, $alt$wiAI6AUtltE$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$2eu27rzb$alt$, $alt$pm-w7PmR9lA$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$369e5dtd$alt$, $alt$Vp9I_m6znMM$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$3quqs62g$alt$, $alt$1Kg4yomNEgs$alt$, $alt$Mnet K-POP · 공식 클립$alt$),
  ($alt$45ynxkxh$alt$, $alt$oEHdZnCDyeA$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 공식 클립$alt$),
  ($alt$46m5czgv$alt$, $alt$k-6n9dsaRaI$alt$, $alt$M2 · 공식 클립$alt$),
  ($alt$4my2fxb8$alt$, $alt$wHALzbrTfbY$alt$, $alt$SK telecom · 원본$alt$),
  ($alt$4vcnfmsx$alt$, $alt$aK1zxCo7vUA$alt$, $alt$Netflix Korea 넷플릭스 코리아 · 원본$alt$),
  ($alt$6uye4vfu$alt$, $alt$bmqaZMc1jnc$alt$, $alt$SMTOWN · 원본$alt$),
  ($alt$7b4wppp7$alt$, $alt$0g-_cDxZzMg$alt$, $alt$GENIE MUSIC · 원본$alt$),
  ($alt$8bv4kknq$alt$, $alt$c330ov8bsxI$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$9gzfuejc$alt$, $alt$nxtpyEQXFCU$alt$, $alt$KBS Entertain: 깔깔티비 · 공식 클립$alt$),
  ($alt$aufsna4z$alt$, $alt$T9RUDILLmS0$alt$, $alt$Mnet TV · 공식 클립$alt$),
  ($alt$cds6t7bt$alt$, $alt$ismBTTacG-Q$alt$, $alt$KBS Kpop · 공식 클립$alt$),
  ($alt$cmz3rw6v$alt$, $alt$Qcp47ImNGYw$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 공식 클립$alt$),
  ($alt$dj24zx6c$alt$, $alt$dgvf3uQNzbI$alt$, $alt$SBS 옛날 예능 - 빽능 · 공식 클립$alt$),
  ($alt$ehwqcvex$alt$, $alt$Qa5ve47TD4E$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$g9d78e49$alt$, $alt$HALG3Ty52mY$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$gqdszbfz$alt$, $alt$-p2U6VKL3YQ$alt$, $alt$KBS 레전드 케이팝 · 공식 클립$alt$),
  ($alt$h49br6xs$alt$, $alt$75J26hLiYao$alt$, $alt$SBS Catch · 공식 클립$alt$),
  ($alt$h4w6zhbr$alt$, $alt$wVkv2DaRp68$alt$, $alt$MBCdrama · 공식 클립$alt$),
  ($alt$hnvnf5z5$alt$, $alt$5frG3gLqqmk$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$j27qcfsq$alt$, $alt$3Uyoe-0AWJE$alt$, $alt$KBS 레전드 케이팝 · 공식 클립$alt$),
  ($alt$jsmncrum$alt$, $alt$n7-y0X5reVc$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 공식 클립$alt$),
  ($alt$khtzbzpz$alt$, $alt$GoBLWClS4ts$alt$, $alt$M2 · 공식 클립$alt$),
  ($alt$ng8pgpfz$alt$, $alt$AJUCkCxEdRA$alt$, $alt$올스 · 공식 클립$alt$),
  ($alt$nreumpyz$alt$, $alt$KJg7Wi7D3oo$alt$, $alt$신해철 - Topic · 원본$alt$),
  ($alt$pkahgrks$alt$, $alt$7wfhdzigTfM$alt$, $alt$네이버웹툰 · 원본$alt$),
  ($alt$t8wncvva$alt$, $alt$gdZLi9oWNZg$alt$, $alt$HYBE LABELS · 원본$alt$),
  ($alt$v2kq6jp9$alt$, $alt$hBwaYS1qyZo$alt$, $alt$올끌 (All of MBClassic) · 공식 클립$alt$),
  ($alt$v87wb8p7$alt$, $alt$vU1g8yjCSVs$alt$, $alt$MBCentertainment · 공식 클립$alt$),
  ($alt$wsb3xunv$alt$, $alt$4CecAFOAARU$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$wwvqat4n$alt$, $alt$KyJ8uQNTBBM$alt$, $alt$tvN Joy · 공식 클립$alt$),
  ($alt$xawqwxax$alt$, $alt$KpJBkeTyvp8$alt$, $alt$농심 nongshim · 원본$alt$),
  ($alt$xb9jpwd7$alt$, $alt$Vu_kdZNcltM$alt$, $alt$Mnet TV · 공식 클립$alt$),
  ($alt$5k9bbh4q$alt$, $alt$mz-XGrPkf0k$alt$, $alt$디글 :Diggle · 공식 클립$alt$),
  ($alt$5pzu8tzp$alt$, $alt$AYns7emScHk$alt$, $alt$KBS동물티비 : 애니멀포유 animal4u · 공식 클립$alt$),
  ($alt$a2wbfcev$alt$, $alt$3lHU039wRZc$alt$, $alt$tvN DRAMA · 공식 클립$alt$),
  ($alt$c9msnu5q$alt$, $alt$6KmeldG_uFM$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$tet9nfv7$alt$, $alt$6KmeldG_uFM$alt$, $alt$MBCkpop · 공식 클립$alt$),
  ($alt$cg9uvyv5$alt$, $alt$JWZmdWP67DA$alt$, $alt$영국남자 Korean Englishman · 원본$alt$),
  ($alt$fnk7kztn$alt$, $alt$NsY-9MCOIAQ$alt$, $alt$STAYC · 원본$alt$);
create temp table t10_alt_inserted (id uuid, short_id text, content_id text) on commit preserve rows;
do $pre$ declare r record; begin
  for r in select v.short_id, m.moderation_status from t10_alt_values v join public.memes m on m.short_id = v.short_id
            where m.moderation_status not in ('approved', 'limited') loop
    raise notice 'not public now, video only: % (%)', r.short_id, r.moderation_status;
  end loop;
end $pre$;
create temp table t10_alt_expected on commit preserve rows as
  select m.id as meme_id, v.short_id, v.content_id, v.caption
    from t10_alt_values v join public.memes m on m.short_id = v.short_id
   where m.origin_kind is distinct from 'house_original'
     and not exists (select 1 from public.meme_contents c where c.meme_id = m.id and c.content_id = v.content_id);
with ins as (
  insert into public.meme_contents (meme_id, type, platform, content_id, url, thumbnail_url, caption, is_representative, availability, moderation_status)
  select e.meme_id, 'embed', 'YouTube', e.content_id, 'https://www.youtube.com/watch?v=' || e.content_id,
         'https://i.ytimg.com/vi/' || e.content_id || '/hqdefault.jpg', e.caption, false, 'live', 'approved'
    from t10_alt_expected e
  returning id, meme_id, content_id)
insert into t10_alt_inserted
select ins.id, e.short_id, ins.content_id from ins join t10_alt_expected e on e.meme_id = ins.meme_id and e.content_id = ins.content_id;
do $post$ declare n int; expected int; begin
  select count(*) into n from t10_alt_inserted;
  select count(*) into expected from t10_alt_expected;
  if n <> expected or n > 42 then
    raise exception 'video alternatives: inserted % rows, expected % (max 42)', n, expected;
  end if;
  raise notice 'video alternatives: inserted % of 42', n;
end $post$;
commit;
\copy (select id, short_id, content_id from t10_alt_inserted order by short_id) to stdout with (format csv, header)
