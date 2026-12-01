-- T10 본문·분류 수정 되돌리기. apply.sql 직후 상태(수정값 그대로)인 행만 이전 값으로 되돌린다.
-- 이전 값은 2026-12-01 운영 읽기 전용 조회 기준이며 backup.sql 출력과 같아야 한다(다르면 backup 출력을 따른다).
-- content_reviewed_at·safety_reviewed_at은 backup.sql 출력의 값으로 따로 복원한다(caution 트리거가 덮어쓰므로 2단계).
-- 되돌릴 수 없는 것: 트리거가 'stale'로 바꾼 meme_translations 상태, meme_public_change_events 행, 임베딩 무효화.
--   수정 전 번역 상태는 backup.sql 출력의 translations 배열에 있다.
\set ON_ERROR_STOP on
begin;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$국민 전기밥솥 쿠쿠가 IMF 시기 공격적 마케팅으로 히트시킨 CM송 카피$fix$
   where m.short_id = '28v42j4m' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$'쿠쿠 하세요~ 쿠쿠!' CM송으로 친숙해진 전기밥솥 브랜드 쿠쿠의 광고 카피$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 28v42j4m: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$dance$fix$::public.meme_category
   where m.short_id = '3pr36rva' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 3pr36rva: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$조성모의 1998년 데뷔곡, 국내 최초 드라마타이즈 뮤직비디오$fix$
   where m.short_id = '45ynxkxh' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$조성모의 1998년 데뷔곡, 배우들이 출연한 영화 같은 뮤직비디오로 화제$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 45ynxkxh: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '46n84j7c' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 46n84j7c: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '47exgvcf' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 47exgvcf: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set caution = $fix$특정 기업의 광고 문구이므로 제품 홍보처럼 읽히지 않도록 출처를 밝히고 쓴다. 광고 영상의 방영 연도는 기사로 확인되지 않았으니 연도를 단정하지 않는다.$fix$
   where m.short_id = '4hnjsdex' and m.origin_kind is distinct from 'house_original'
     and m.caution = $fix$특정 기업의 광고 문구이므로 제품 홍보처럼 읽히지 않도록 출처를 밝히고 쓴다. 광고 문구가 쓰인 해는 1991년으로 보도됐지만, 광고 매체와 방영 기간은 기사에 나오지 않으니 따로 단정하지 않는다.$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 4hnjsdex: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '4szgv4km' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 4szgv4km: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$1999년 포켓몬빵 속 스티커 수집 열풍으로 전국 품절 사태$fix$
   where m.short_id = '4yfbvu95' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$1998년 출시된 포켓몬빵 속 띠부씰 스티커를 모으려는 전국적 수집 열풍$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 4yfbvu95: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '56hnkxyk' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 56hnkxyk: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '5bpsy9uw' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 5bpsy9uw: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '5k9bbh4q' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 5k9bbh4q: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '5ppgrnbr' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 5ppgrnbr: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$'오징어 게임' 참가자들의 초록색 트레이닝복이 2021년 할로윈 최고 인기 코스튬으로 등극$fix$
   where m.short_id = '5r3f7r8a' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$'오징어 게임' 참가자들의 초록색 트레이닝복이 2021년 할로윈을 앞두고 미국에서 인기 코스튬이 된 현상$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 5r3f7r8a: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$'오징어게임' 첫 게임인 얼음땡 놀이를 따라 하는 전 세계 챌린지$fix$
   where m.short_id = '5svrjr3j' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$'오징어 게임' 1화의 전통 놀이 '무궁화 꽃이 피었습니다'를 따라 하는 전 세계 챌린지$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 5svrjr3j: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '62ebmavz' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 62ebmavz: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$피프티피프티 '큐피드' 트윈버전 곡에 맞춘 2023년 글로벌 1위 댄스챌린지$fix$
   where m.short_id = '6dqfb248' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$피프티피프티 '큐피드' 트윈버전 곡에 맞춘 2023년 글로벌 댄스챌린지$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 6dqfb248: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '6umhkq5y' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 6umhkq5y: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '73cx569f' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 73cx569f: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '7amph4z9' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 7amph4z9: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$터보의 1997년 곡, 멤버 김종국이 애정하는 곡으로 유명$fix$
   where m.short_id = '7fpmdazd' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$터보의 1997년 3집 수록곡이자 감성적인 미디엄 템포 히트곡$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 7fpmdazd: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '7kqc35wv' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 7kqc35wv: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '7szbuhgt' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 7szbuhgt: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '7uxr7cvb' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 7uxr7cvb: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '8bd7enj4' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 8bd7enj4: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '8kz4upjt' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 8kz4upjt: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = '92rv6nfp' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 92rv6nfp: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set caution = $fix$실존 방송인의 부캐를 소재로 할 때 본인의 실제 성격이나 사생활과 연결해 단정하지 않는다. 방송 장면과 음원 클립은 MBC와 제작진의 저작권을 확인해야 한다. 카놀라유 등 확인되지 않은 부캐 정보는 사실처럼 옮기지 않는다.$fix$, description = $fix$유재석은 MBC '놀면 뭐하니?'의 '뽕포유' 프로젝트에서 트로트 가수 '유산슬'로 변신해 새 캐릭터를 선보였다. 2019년 11월 16일 방송에서는 유산슬이 '사랑의 재개발'로 인천 차이나타운에서 첫 버스킹에 도전하는 모습이 그려졌고, 녹음 현장도 공개됐다. 2020년 2월에는 제작진이 '하피스트' 부캐의 이름 공모전을 공지했으며, 이 보도는 드러머 유고스타, 트로트 가수 유산슬, 라면가게 사장 유라섹 등 앞선 부캐를 함께 소개했다. 한 출연자가 여러 이름과 직업으로 변신하는 형식이 주목받았다.$fix$, category = $fix$comment$fix$::public.meme_category
   where m.short_id = '988c3sj5' and m.origin_kind is distinct from 'house_original'
     and m.caution = $fix$실존 방송인의 부캐를 소재로 할 때 본인의 실제 성격이나 사생활과 연결해 단정하지 않는다. 방송 장면과 음원 클립은 MBC와 제작진의 저작권을 확인해야 한다. 부캐 이름과 등장 시기는 방송 보도로 확인한 것만 옮긴다.$fix$ and m.description = $fix$유재석은 MBC '놀면 뭐하니?'의 '뽕포유' 프로젝트에서 트로트 가수 '유산슬'로 변신해 새 캐릭터를 선보였다. 2019년 11월 16일 방송에서는 유산슬이 '사랑의 재개발'로 인천 차이나타운에서 첫 버스킹에 도전하는 모습이 그려졌고, 녹음 현장도 공개됐다. 2020년 2월에는 제작진이 '하피스트' 부캐의 이름 공모전을 공지했으며, 이 보도는 드러머 유고스타, 트로트 가수 유산슬, 라면가게 사장 유라섹 등 앞선 부캐를 함께 소개했다. 2021년 1월에는 엔터계 거물을 자처하는 새 부캐 '카놀라유'가 예능 유망주 발굴 프로젝트로 등장했다. 한 출연자가 여러 이름과 직업으로 변신하는 형식이 주목받았다.$fix$ and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 988c3sj5: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$나는가수다 최초로 기립박수를 받은 임재범의 전설적 무대$fix$
   where m.short_id = '9sqg76n8' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$2011년 '나는 가수다'에서 청중평가단의 기립박수를 받은 임재범의 '여러분' 무대$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback 9sqg76n8: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'b6xambed' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback b6xambed: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$아삭한 식감의 초당옥수수가 2022년 이후 각종 메뉴에 쓰이며 유행한 현상$fix$
   where m.short_id = 'bsy3dfz3' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$아삭한 식감의 초당옥수수가 2020년 출시 직후부터 SNS를 중심으로 인기를 얻은 현상$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback bsy3dfz3: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$1999~2003년 개그콘서트 인기 코너와 유행어 '무를 주세요'$fix$
   where m.short_id = 'by5gkxee' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$2001년 첫 방송된 개그콘서트 인기 코너와 유행어 '무를 주세요'$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback by5gkxee: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$마라탕에 이어 2020년대 배달앱서 인기를 끈 사천식 볶음 요리 유행$fix$
   where m.short_id = 'c4sv7vdd' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$마라탕과 함께 2019년 배달앱에서 인기를 끈 사천식 볶음 요리 유행$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback c4sv7vdd: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'cdrxb4xa' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback cdrxb4xa: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$2023년 출시 나흘 만에 품절 대란을 일으킨 농심 마른명태 과자$fix$
   where m.short_id = 'cgxer23u' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$2023년 출시 직후 품절 대란을 일으킨 농심 마른명태 과자$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback cgxer23u: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$2019년 데뷔해 대식가 먹방으로 유명해진 여성 유튜버 별명이자 밈$fix$, category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'ckzrrca9' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$대식가 먹방으로 유명해진 여성 유튜버의 이름이자 밈$fix$ and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ckzrrca9: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'cpujgv78' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback cpujgv78: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$직설적 화법의 EBS 펭귄 캐릭터 표정·대사 캡처짤$fix$
   where m.short_id = 'd4wb5ew8' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$어른 시청자에게도 인기를 얻은 EBS '자이언트 펭TV'의 펭귄 캐릭터$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback d4wb5ew8: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'd7wm5kkj' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback d7wm5kkj: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'db3bd33n' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback db3bd33n: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'df42f2ya' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback df42f2ya: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'dgd3vzd9' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback dgd3vzd9: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$1997년부터 짝을 이뤄 2004 아테네올림픽 남자복식을 제패한 배드민턴 복식조$fix$
   where m.short_id = 'dqq2mw57' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$초등학교 때부터 함께 라켓을 잡아 2004 아테네올림픽 남자복식을 제패한 배드민턴 복식조$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback dqq2mw57: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'dxknx6eh' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback dxknx6eh: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'ef2cynar' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ef2cynar: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$국내 첫 섹시 콘셉트로 화제 모은 베이비복스의 2001년 타이틀곡$fix$, category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'ehwqcvex' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$베이비복스가 성숙한 콘셉트로 변신한 1999년 3집 타이틀곡$fix$ and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ehwqcvex: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'f2jjy62y' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback f2jjy62y: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'f6qbwugh' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback f6qbwugh: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$22세에 씨름 최연소 천하장사에 오른 뒤 예능인으로 전업한 강호동의 서사$fix$, category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'f8ttp9w6' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$1990년 만 19세로 당시 최연소 천하장사에 오른 뒤 예능인으로 전업한 강호동의 서사$fix$ and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback f8ttp9w6: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$4년 6주 만에 한국 주말 박스오피스 1위를 차지한 일본 애니메이션 극장판$fix$
   where m.short_id = 'fjhcw2w7' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$2021년 1월 개봉 첫날 한국 박스오피스 1위에 오른 일본 애니메이션 극장판$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback fjhcw2w7: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'fjr242pe' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback fjr242pe: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'fu9du7qr' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback fu9du7qr: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'fxryahdn' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback fxryahdn: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'g9jsxkfb' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback g9jsxkfb: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'gh6sac5f' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback gh6sac5f: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$2006년 보험 광고가 남긴 대표 카피$fix$
   where m.short_id = 'gv8wc8uv' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$라이나생명 보험 광고가 남긴 대표 카피$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback gv8wc8uv: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$골목식당 역대 최고 성과로 꼽히는 홍은동 포방터시장 편의 홍탁집 반전 스토리$fix$, category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'h49br6xs' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$태도 논란에서 반전으로 이어진 '백종원의 골목식당' 포방터시장 편 홍탁집 이야기$fix$ and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback h49br6xs: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$발매 첫날 90만 장 초동을 기록한 서태지의 2000년 컴백작$fix$
   where m.short_id = 'hnvnf5z5' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$선주문 80만 장이 소화됐다는 보도가 나온 서태지의 2000년 컴백 타이틀곡$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback hnvnf5z5: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'hs7653kg' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback hs7653kg: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'jd9t24mf' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback jd9t24mf: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$국내 첫 레게 히트곡, 김건모의 흐느적 춤이 유행$fix$, category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'jsmncrum' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$한국에 레게 유행을 불러온 김건모의 1993년 히트곡$fix$ and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback jsmncrum: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'k2e4g7ur' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback k2e4g7ur: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'kr99nar8' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback kr99nar8: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'kvn6xxfn' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback kvn6xxfn: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'kypyp4vj' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback kypyp4vj: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'mar9fhpz' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback mar9fhpz: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$2018~2019년 흑당(黑糖) 버블티가 한국 음료 시장을 휩쓴 유행$fix$
   where m.short_id = 'mfm9qqd7' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$2019년 흑당(黑糖) 버블티가 한국 음료 시장을 휩쓴 유행$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback mfm9qqd7: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'mt6pqan8' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback mt6pqan8: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'mx2p9d97' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback mx2p9d97: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'n2jxctj2' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback n2jxctj2: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'n5s5eq5p' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback n5s5eq5p: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'ncrbuvqt' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$song$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ncrbuvqt: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'ntryvds9' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ntryvds9: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'pre96psn' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback pre96psn: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'ptpx5kfx' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback ptpx5kfx: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'q246gvj2' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback q246gvj2: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'q48qmbqv' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback q48qmbqv: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'qpdjqu4q' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback qpdjqu4q: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'qwme37gx' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback qwme37gx: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'qz6c5pkw' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback qz6c5pkw: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$디시인사이드 출신 작가 이말년의 병맛 웹툰, 2009년 데뷔작$fix$
   where m.short_id = 'r57ffqg6' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$디시인사이드 카툰 갤러리에서 출발해 야후·네이버로 이어진 이말년의 병맛 웹툰$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback r57ffqg6: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$EBS 캐릭터 펭수의 인사말이자 2019년 최고 유행어$fix$
   where m.short_id = 'rgazmqqx' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$EBS 캐릭터 펭수가 쓰는 인사말로 온라인에서 널리 쓰인 유행어$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback rgazmqqx: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$'오징어 게임' 시즌2 짝짓기 게임에 쓰인 국민 동요 '둥글게 둥글게'가 뮤지컬풍으로 편곡돼 유행$fix$
   where m.short_id = 'rhdc5ybw' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$'오징어 게임' 시즌2 짝짓기 게임에 쓰인 국민 동요 '둥글게 둥글게'가 해외 클럽 EDM 리믹스와 함께 유행한 밈$fix$;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback rhdc5ybw: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'rp65ru4r' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback rp65ru4r: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$dance$fix$::public.meme_category
   where m.short_id = 'txhw84yg' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback txhw84yg: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'u5w3wz3t' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback u5w3wz3t: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'umbkdcjs' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback umbkdcjs: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'utxgy8un' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback utxgy8un: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'v3qdygpf' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback v3qdygpf: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'vcq49fua' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback vcq49fua: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'vtu3rkyg' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback vtu3rkyg: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'wjdwmwxp' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback wjdwmwxp: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'wtcrevxq' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback wtcrevxq: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'wwvqat4n' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback wwvqat4n: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'wyu84dvf' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback wyu84dvf: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set summary = $fix$1970년대 원조 광고를 2005년 서경석 이윤석 콤비로 리메이크한 농심라면 카피$fix$, aliases = $fix${"서경석 이윤석 육개장"}$fix$::text[]
   where m.short_id = 'xawqwxax' and m.origin_kind is distinct from 'house_original'
     and m.summary = $fix$1975년 출시된 농심라면의 광고 카피로 전국적 인기를 끈 말$fix$ and m.aliases = $fix${}$fix$::text[];
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback xawqwxax: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'xpad2ccw' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$phrase$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback xpad2ccw: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'xy7w7jnk' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback xy7w7jnk: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$comment$fix$::public.meme_category
   where m.short_id = 'yeyam8cm' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback yeyam8cm: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'yrxra5fe' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback yrxra5fe: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'yv2fk2un' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback yv2fk2un: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'zp58qm98' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback zp58qm98: expected 1 row, got %', n; end if;
end $rb$;
do $rb$ declare n int; begin
  update public.memes m set category = $fix$challenge$fix$::public.meme_category
   where m.short_id = 'zsfh8dr5' and m.origin_kind is distinct from 'house_original'
     and m.category = $fix$image$fix$::public.meme_category;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'rollback zsfh8dr5: expected 1 row, got %', n; end if;
end $rb$;
do $rbs$ declare n int; begin
  delete from public.meme_sources s using public.memes m
   where m.id = s.meme_id and m.short_id = '988c3sj5' and m.origin_kind is distinct from 'house_original'
     and s.source_url = $fix$https://www.tenasia.co.kr/article/2021011053614$fix$ and s.title = $fix$'놀면 뭐하니' 조병규X김소연, 반전 예능감…최고 시청률 16.5%$fix$ and s.creator_name = $fix$텐아시아$fix$
     and s.captured_at = $fix$2026-12-01T09:00:00+09:00$fix$::timestamptz;
  get diagnostics n = row_count;
  if n > 1 then raise exception 'rollback source 988c3sj5: deleted % rows', n; end if;
  if n = 0 then raise notice 'rollback source 988c3sj5: nothing to delete (apply skipped it)'; end if;
end $rbs$;

-- 2단계: 검토 시각 복원(위 값은 2026-12-01 조회값. backup 출력과 다르면 그 값으로 바꾼 뒤 실행).
do $rbt$ declare n int; begin
  update public.memes m set content_reviewed_at = v.reviewed
    from (values
    ('28v42j4m', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('3pr36rva', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('45ynxkxh', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('46n84j7c', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('47exgvcf', null::timestamptz),
    ('4hnjsdex', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('4szgv4km', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('4yfbvu95', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('56hnkxyk', $fix$2026-11-11T06:00:00+00:00$fix$::timestamptz),
    ('5bpsy9uw', null::timestamptz),
    ('5k9bbh4q', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('5ppgrnbr', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('5r3f7r8a', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('5svrjr3j', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('62ebmavz', null::timestamptz),
    ('6dqfb248', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('6umhkq5y', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('73cx569f', null::timestamptz),
    ('7amph4z9', null::timestamptz),
    ('7fpmdazd', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('7kqc35wv', null::timestamptz),
    ('7szbuhgt', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('7uxr7cvb', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('8bd7enj4', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('8kz4upjt', $fix$2026-11-11T06:00:00+00:00$fix$::timestamptz),
    ('92rv6nfp', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('988c3sj5', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('9sqg76n8', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('b6xambed', null::timestamptz),
    ('bsy3dfz3', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('by5gkxee', null::timestamptz),
    ('c4sv7vdd', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('cdrxb4xa', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('cgxer23u', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('ckzrrca9', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('cpujgv78', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('d4wb5ew8', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('d7wm5kkj', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('db3bd33n', null::timestamptz),
    ('df42f2ya', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('dgd3vzd9', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('dqq2mw57', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('dxknx6eh', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('ef2cynar', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('ehwqcvex', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('f2jjy62y', null::timestamptz),
    ('f6qbwugh', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('f8ttp9w6', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('fjhcw2w7', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('fjr242pe', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('fu9du7qr', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('fxryahdn', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('g9jsxkfb', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('gh6sac5f', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('gv8wc8uv', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('h49br6xs', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('hnvnf5z5', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('hs7653kg', $fix$2026-11-21T06:00:00+00:00$fix$::timestamptz),
    ('jd9t24mf', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('jsmncrum', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('k2e4g7ur', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('kr99nar8', null::timestamptz),
    ('kvn6xxfn', null::timestamptz),
    ('kypyp4vj', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('mar9fhpz', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('mfm9qqd7', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('mt6pqan8', null::timestamptz),
    ('mx2p9d97', null::timestamptz),
    ('n2jxctj2', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('n5s5eq5p', null::timestamptz),
    ('ncrbuvqt', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('ntryvds9', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('pre96psn', null::timestamptz),
    ('ptpx5kfx', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('q246gvj2', $fix$2026-11-11T06:00:00+00:00$fix$::timestamptz),
    ('q48qmbqv', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('qpdjqu4q', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('qwme37gx', null::timestamptz),
    ('qz6c5pkw', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('r57ffqg6', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('rgazmqqx', $fix$2026-11-21T00:00:00+00:00$fix$::timestamptz),
    ('rhdc5ybw', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('rp65ru4r', null::timestamptz),
    ('txhw84yg', null::timestamptz),
    ('u5w3wz3t', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('umbkdcjs', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('utxgy8un', $fix$2026-11-11T06:00:00+00:00$fix$::timestamptz),
    ('v3qdygpf', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('vcq49fua', null::timestamptz),
    ('vtu3rkyg', $fix$2026-11-11T06:00:00+00:00$fix$::timestamptz),
    ('wjdwmwxp', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('wtcrevxq', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('wwvqat4n', null::timestamptz),
    ('wyu84dvf', null::timestamptz),
    ('xawqwxax', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('xpad2ccw', null::timestamptz),
    ('xy7w7jnk', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz),
    ('yeyam8cm', null::timestamptz),
    ('yrxra5fe', $fix$2026-11-17T16:07:36.744055+00:00$fix$::timestamptz),
    ('yv2fk2un', $fix$2026-11-21T03:00:00+00:00$fix$::timestamptz),
    ('zp58qm98', null::timestamptz),
    ('zsfh8dr5', $fix$2026-11-20T09:00:00+00:00$fix$::timestamptz)) v(short_id, reviewed)
   where m.short_id = v.short_id and m.origin_kind is distinct from 'house_original';
  get diagnostics n = row_count;
  if n <> 102 then raise exception 'rollback reviewed_at: expected 102 rows, got %', n; end if;
end $rbt$;
-- safety_reviewed_at: caution을 바꾼 4hnjsdex, 988c3sj5만 해당. backup 출력의 값으로
--   update public.memes set safety_reviewed_at = '<backup 값>' where short_id = '<id>'; 를 실행한다.

commit;
