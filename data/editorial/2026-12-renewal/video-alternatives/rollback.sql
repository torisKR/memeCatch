-- T10 대안 영상 되돌리기: apply.sql이 넣은 행(id)만 지운다. 그 사이 붙은 다른 행은 건드리지 않는다.
-- 실행: psql -v ON_ERROR_STOP=1 -v inserted="$(tail -n +2 alt-inserted.csv | cut -d, -f1 | paste -sd, -)" -f rollback.sql
--   inserted = apply 출력 CSV의 id 열(쉼표 구분). id가 하나라도 없거나 다른 밈·영상 행이면 전체 취소한다.
-- 밈이 그 사이 house_original이 됐으면 지우기가 비공개 트리거를 부르므로 멈춘다.
\set ON_ERROR_STOP on
\set QUIET on
begin;
-- psql 변수는 $..$ 블록 안에서 치환되지 않으므로 트랜잭션 설정값으로 넘긴다.
select set_config('t10.inserted', :'inserted', true) as inserted_ids \gset
do $rb$ declare ids uuid[] := string_to_array(current_setting('t10.inserted'), ',')::uuid[]; n int; begin
  if coalesce(array_length(ids, 1), 0) not between 1 and 42 then
    raise exception 'rollback: expected 1..42 ids, got %', coalesce(array_length(ids, 1), 0);
  end if;
  if exists (select 1 from public.meme_contents c join public.memes m on m.id = c.meme_id
              where c.id = any(ids) and m.origin_kind = 'house_original') then
    raise exception 'rollback: a target meme is house_original now';
  end if;
  delete from public.meme_contents c
   using public.memes m, (values
    ($alt$25kmycfs$alt$, $alt$wiAI6AUtltE$alt$),
    ($alt$2eu27rzb$alt$, $alt$pm-w7PmR9lA$alt$),
    ($alt$369e5dtd$alt$, $alt$Vp9I_m6znMM$alt$),
    ($alt$3quqs62g$alt$, $alt$1Kg4yomNEgs$alt$),
    ($alt$45ynxkxh$alt$, $alt$oEHdZnCDyeA$alt$),
    ($alt$46m5czgv$alt$, $alt$k-6n9dsaRaI$alt$),
    ($alt$4my2fxb8$alt$, $alt$wHALzbrTfbY$alt$),
    ($alt$4vcnfmsx$alt$, $alt$aK1zxCo7vUA$alt$),
    ($alt$6uye4vfu$alt$, $alt$bmqaZMc1jnc$alt$),
    ($alt$7b4wppp7$alt$, $alt$0g-_cDxZzMg$alt$),
    ($alt$8bv4kknq$alt$, $alt$c330ov8bsxI$alt$),
    ($alt$9gzfuejc$alt$, $alt$nxtpyEQXFCU$alt$),
    ($alt$aufsna4z$alt$, $alt$T9RUDILLmS0$alt$),
    ($alt$cds6t7bt$alt$, $alt$ismBTTacG-Q$alt$),
    ($alt$cmz3rw6v$alt$, $alt$Qcp47ImNGYw$alt$),
    ($alt$dj24zx6c$alt$, $alt$dgvf3uQNzbI$alt$),
    ($alt$ehwqcvex$alt$, $alt$Qa5ve47TD4E$alt$),
    ($alt$g9d78e49$alt$, $alt$HALG3Ty52mY$alt$),
    ($alt$gqdszbfz$alt$, $alt$-p2U6VKL3YQ$alt$),
    ($alt$h49br6xs$alt$, $alt$75J26hLiYao$alt$),
    ($alt$h4w6zhbr$alt$, $alt$wVkv2DaRp68$alt$),
    ($alt$hnvnf5z5$alt$, $alt$5frG3gLqqmk$alt$),
    ($alt$j27qcfsq$alt$, $alt$3Uyoe-0AWJE$alt$),
    ($alt$jsmncrum$alt$, $alt$n7-y0X5reVc$alt$),
    ($alt$khtzbzpz$alt$, $alt$GoBLWClS4ts$alt$),
    ($alt$ng8pgpfz$alt$, $alt$AJUCkCxEdRA$alt$),
    ($alt$nreumpyz$alt$, $alt$KJg7Wi7D3oo$alt$),
    ($alt$pkahgrks$alt$, $alt$7wfhdzigTfM$alt$),
    ($alt$t8wncvva$alt$, $alt$gdZLi9oWNZg$alt$),
    ($alt$v2kq6jp9$alt$, $alt$hBwaYS1qyZo$alt$),
    ($alt$v87wb8p7$alt$, $alt$vU1g8yjCSVs$alt$),
    ($alt$wsb3xunv$alt$, $alt$4CecAFOAARU$alt$),
    ($alt$wwvqat4n$alt$, $alt$KyJ8uQNTBBM$alt$),
    ($alt$xawqwxax$alt$, $alt$KpJBkeTyvp8$alt$),
    ($alt$xb9jpwd7$alt$, $alt$Vu_kdZNcltM$alt$),
    ($alt$5k9bbh4q$alt$, $alt$mz-XGrPkf0k$alt$),
    ($alt$5pzu8tzp$alt$, $alt$AYns7emScHk$alt$),
    ($alt$a2wbfcev$alt$, $alt$3lHU039wRZc$alt$),
    ($alt$c9msnu5q$alt$, $alt$6KmeldG_uFM$alt$),
    ($alt$tet9nfv7$alt$, $alt$6KmeldG_uFM$alt$),
    ($alt$cg9uvyv5$alt$, $alt$JWZmdWP67DA$alt$),
    ($alt$fnk7kztn$alt$, $alt$NsY-9MCOIAQ$alt$)) p(short_id, content_id)
   where c.id = any(ids) and m.id = c.meme_id and m.short_id = p.short_id and c.content_id = p.content_id;
  get diagnostics n = row_count;
  if n <> array_length(ids, 1) then
    raise exception 'rollback: deleted % rows, expected %', n, array_length(ids, 1);
  end if;
  raise notice 'video alternatives rollback: deleted % rows', n;
end $rb$;
commit;
