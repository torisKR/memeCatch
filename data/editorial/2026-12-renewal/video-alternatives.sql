-- T10 제안 SQL — 적용하지 않는다. 영상 감사 뒤 영상이 하나도 남지 않는 밈(59개)에 붙일 공식 HD 대안 영상 후보.
-- 근거·판단: docs/adsense/renewal-2026-12/qa/video-alternatives.csv. 모두 2026-12-01 oEmbed 200 + maxresdefault 200 확인.
-- 적용하려면: 먼저 scripts/check-preview-candidates.mjs 형식의 후보 파일로 다시 검사하고(채널명 일치 포함),
--   '방송사 공식 보도·회고' 행은 원본 장면이 아니므로 사람이 채택 여부를 정한 뒤 ingest 절차(scripts/ingest-meme-content.mjs)로 넣는다.
-- house_original 밈은 콘텐츠를 넣으면 트리거가 비공개로 내리므로 조건에서 뺀다. 같은 영상이 이미 붙어 있으면 건너뛴다.
\set ON_ERROR_STOP on
begin;
with v(short_id, content_id, caption) as (values
  ($alt$25kmycfs$alt$, $alt$wiAI6AUtltE$alt$, $alt$MBCkpop · 원본$alt$),
  ($alt$2eu27rzb$alt$, $alt$pm-w7PmR9lA$alt$, $alt$MBCkpop · 원본$alt$),
  ($alt$369e5dtd$alt$, $alt$Vp9I_m6znMM$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$3quqs62g$alt$, $alt$1Kg4yomNEgs$alt$, $alt$Mnet K-POP · 원본$alt$),
  ($alt$45ynxkxh$alt$, $alt$oEHdZnCDyeA$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 원본$alt$),
  ($alt$46m5czgv$alt$, $alt$k-6n9dsaRaI$alt$, $alt$M2 · 원본$alt$),
  ($alt$4my2fxb8$alt$, $alt$wHALzbrTfbY$alt$, $alt$SK telecom · 원본$alt$),
  ($alt$4vcnfmsx$alt$, $alt$aK1zxCo7vUA$alt$, $alt$Netflix Korea 넷플릭스 코리아 · 원본$alt$),
  ($alt$4yfbvu95$alt$, $alt$gXkZyj3_UIw$alt$, $alt$스브스뉴스 SUBUSUNEWS · 공식 보도$alt$),
  ($alt$6bq59hy5$alt$, $alt$TMBzmjaAMT4$alt$, $alt$채널A News · 공식 보도$alt$),
  ($alt$6uye4vfu$alt$, $alt$bmqaZMc1jnc$alt$, $alt$SMTOWN · 원본$alt$),
  ($alt$6xrk92pw$alt$, $alt$J8OVYhY_Wes$alt$, $alt$스탐 · 공식 보도$alt$),
  ($alt$7b4wppp7$alt$, $alt$0g-_cDxZzMg$alt$, $alt$GENIE MUSIC · 원본$alt$),
  ($alt$7uqt9f2b$alt$, $alt$Wa-wUalCLVA$alt$, $alt$JTBC Entertainment · 공식 보도$alt$),
  ($alt$8bv4kknq$alt$, $alt$c330ov8bsxI$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$9gzfuejc$alt$, $alt$nxtpyEQXFCU$alt$, $alt$KBS Entertain: 깔깔티비 · 원본$alt$),
  ($alt$aqv9he5e$alt$, $alt$Ia5IkMdc_WE$alt$, $alt$MBN News · 공식 보도$alt$),
  ($alt$aufsna4z$alt$, $alt$T9RUDILLmS0$alt$, $alt$Mnet TV · 원본$alt$),
  ($alt$bsy3dfz3$alt$, $alt$Ln9K3rshZnY$alt$, $alt$KBS News · 공식 보도$alt$),
  ($alt$cds6t7bt$alt$, $alt$ismBTTacG-Q$alt$, $alt$KBS Kpop · 원본$alt$),
  ($alt$cmz3rw6v$alt$, $alt$Qcp47ImNGYw$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 원본$alt$),
  ($alt$dj24zx6c$alt$, $alt$dgvf3uQNzbI$alt$, $alt$SBS 옛날 예능 - 빽능 · 원본$alt$),
  ($alt$ehwqcvex$alt$, $alt$Qa5ve47TD4E$alt$, $alt$MBCkpop · 원본$alt$),
  ($alt$evr2qu8t$alt$, $alt$Uw9sBoJbxSE$alt$, $alt$JTBC News · 공식 보도$alt$),
  ($alt$facgycuz$alt$, $alt$9d9ki8p5IOI$alt$, $alt$SBS STORY · 공식 보도$alt$),
  ($alt$fu9du7qr$alt$, $alt$rNU6jFlMtog$alt$, $alt$크크조이 : KBS Joy 종합 예능 채널 · 공식 보도$alt$),
  ($alt$g9d78e49$alt$, $alt$HALG3Ty52mY$alt$, $alt$STUDIO CHOOM [스튜디오 춤] · 원본$alt$),
  ($alt$gqdszbfz$alt$, $alt$-p2U6VKL3YQ$alt$, $alt$KBS 레전드 케이팝 · 원본$alt$),
  ($alt$h49br6xs$alt$, $alt$75J26hLiYao$alt$, $alt$SBS Catch · 원본$alt$),
  ($alt$h4w6zhbr$alt$, $alt$wVkv2DaRp68$alt$, $alt$MBCdrama · 원본$alt$),
  ($alt$hbhbyd3t$alt$, $alt$Cs35Hv33dK0$alt$, $alt$스브스뉴스 SUBUSUNEWS · 공식 보도$alt$),
  ($alt$hnvnf5z5$alt$, $alt$5frG3gLqqmk$alt$, $alt$MBCkpop · 원본$alt$),
  ($alt$j27qcfsq$alt$, $alt$3Uyoe-0AWJE$alt$, $alt$KBS 레전드 케이팝 · 원본$alt$),
  ($alt$jcdupe54$alt$, $alt$R5jKT7Lui7c$alt$, $alt$KBS 1라디오 · 공식 보도$alt$),
  ($alt$jkd7vu6x$alt$, $alt$yDs9cVfvywg$alt$, $alt$미래뉴스 by MBC · 공식 보도$alt$),
  ($alt$jsmncrum$alt$, $alt$n7-y0X5reVc$alt$, $alt$Again 가요톱10 : KBS KPOP Classic · 원본$alt$),
  ($alt$jt6zznzd$alt$, $alt$wazgBmnxhVc$alt$, $alt$크랩 KLAB · 공식 보도$alt$),
  ($alt$khtzbzpz$alt$, $alt$GoBLWClS4ts$alt$, $alt$M2 · 원본$alt$),
  ($alt$m266mu7d$alt$, $alt$0PT50cduv6w$alt$, $alt$달리 [SBS DALI] - SBS 공식 교양 채널 · 공식 보도$alt$),
  ($alt$ng8pgpfz$alt$, $alt$AJUCkCxEdRA$alt$, $alt$올스 · 원본$alt$),
  ($alt$nreumpyz$alt$, $alt$KJg7Wi7D3oo$alt$, $alt$신해철 - Topic · 원본$alt$),
  ($alt$pkahgrks$alt$, $alt$7wfhdzigTfM$alt$, $alt$네이버웹툰 · 원본$alt$),
  ($alt$pnphbt7f$alt$, $alt$ZIdXNooBIa8$alt$, $alt$KBC 뉴스 · 공식 보도$alt$),
  ($alt$qptvgzyy$alt$, $alt$_DSKUB8GHcI$alt$, $alt$오분순삭 · 공식 보도$alt$),
  ($alt$rhp52s5u$alt$, $alt$lkx-0FK0fyg$alt$, $alt$KBS News · 공식 보도$alt$),
  ($alt$rpbqu7a8$alt$, $alt$zqR8TJ-Idgw$alt$, $alt$MBCentertainment · 공식 보도$alt$),
  ($alt$ssz92m8b$alt$, $alt$zugI_d5gd-Q$alt$, $alt$KBS News · 공식 보도$alt$),
  ($alt$t4n9can6$alt$, $alt$HiXc8-tIELc$alt$, $alt$tvN Joy · 공식 보도$alt$),
  ($alt$t8wncvva$alt$, $alt$gdZLi9oWNZg$alt$, $alt$HYBE LABELS · 원본$alt$),
  ($alt$uhe6h8eu$alt$, $alt$aNwae53bf4M$alt$, $alt$워크맨-Workman · 공식 보도$alt$),
  ($alt$umbkdcjs$alt$, $alt$z8yF4wTIiiM$alt$, $alt$JTBC Sports · 원본$alt$),
  ($alt$v2kq6jp9$alt$, $alt$hBwaYS1qyZo$alt$, $alt$올끌 (All of MBClassic) · 원본$alt$),
  ($alt$v87wb8p7$alt$, $alt$vU1g8yjCSVs$alt$, $alt$MBCentertainment · 원본$alt$),
  ($alt$wsb3xunv$alt$, $alt$4CecAFOAARU$alt$, $alt$MBCkpop · 원본$alt$),
  ($alt$wwvqat4n$alt$, $alt$KyJ8uQNTBBM$alt$, $alt$tvN Joy · 원본$alt$),
  ($alt$xawqwxax$alt$, $alt$KpJBkeTyvp8$alt$, $alt$농심 nongshim · 원본$alt$),
  ($alt$xb9jpwd7$alt$, $alt$Vu_kdZNcltM$alt$, $alt$Mnet TV · 원본$alt$),
  ($alt$xtm69k7y$alt$, $alt$lYEodbr4BUg$alt$, $alt$JTBC Entertainment · 공식 보도$alt$),
  ($alt$z6zarg9q$alt$, $alt$1nqK8rEwPmo$alt$, $alt$14F 일사에프 · 공식 보도$alt$))
insert into public.meme_contents (meme_id, type, platform, content_id, url, thumbnail_url, caption, is_representative, availability, moderation_status)
select m.id, 'embed', 'YouTube', v.content_id, 'https://www.youtube.com/watch?v=' || v.content_id,
       'https://i.ytimg.com/vi/' || v.content_id || '/hqdefault.jpg', v.caption, false, 'live', 'approved'
  from v join public.memes m on m.short_id = v.short_id
 where m.origin_kind is distinct from 'house_original'
   and not exists (select 1 from public.meme_contents c where c.meme_id = m.id and c.content_id = v.content_id);
-- 기대: 59행(이미 붙은 영상 제외). 확인 뒤 commit, 아니면 rollback.
rollback;
