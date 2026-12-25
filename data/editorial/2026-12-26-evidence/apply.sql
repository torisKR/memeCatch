-- 2026-12-26: takes 59 unrelated sources and 41 players off six documents and
-- corrects four. Run once: psql -v ON_ERROR_STOP=1 -1 -f apply.sql
-- Undo with rollback.sql.
do $do$
declare n int;
begin
  update public.meme_sources set hidden_from_public = true where hidden_from_public is distinct from true and id in (
  '7e7b3bdb-57e1-467b-91e0-a92ea5042695',
  '3ab1dc45-d467-41d3-899f-99569e1b5605',
  '0f31cd80-0cab-4869-9c9a-16681c9c6e05',
  'af5edb2a-6ae6-4dbf-8abf-08c4f1e9378b',
  '827179f5-93ac-4d94-b0e3-f9914d1f9a22',
  'aca23b98-a8a9-485f-8667-3e6fb628a548',
  'b2ec7196-0177-4c9d-baf3-35858a5cbfb5',
  'c13aef8a-9ff5-48d2-98ed-fd7039b86d5e',
  '407a0d99-b6f2-4c44-8d00-c2a8e7f28e50',
  '1707600f-e162-4120-b18c-7f844159bbc8',
  '357d074d-62a7-48f9-91bc-baa6b6d14d6a',
  '279c6244-33a7-4563-812e-c4d45547dfc7',
  'cb4c343d-7e2e-4d56-8ec6-9dcdc187981d',
  'f8d62f9a-8f31-4b76-bdcc-2ad06b0460cc',
  'dbaac75e-0ec0-4c6d-b0c4-1f3083e96b27',
  '5c015693-d300-4f29-8236-46c06b0ed5da',
  '079709b7-3095-4ed1-b745-72ff33326c3c',
  '019eabb3-6ddf-4ef2-a8de-37e792d636cc',
  '783084d4-b5c4-41bb-9d00-f4cd5c02dd14',
  '8233b4a1-60eb-4406-80db-c72237ffbc54',
  '49bda196-534c-4de1-a041-923a54808444',
  'ade1b875-ee8d-4034-b627-9e369085fa40',
  '0e2b573a-6b0a-4109-abcf-41b1622be781',
  '4fdf4aaf-4e86-4133-af07-84940ce065c6',
  '29139fc5-ad4f-4f9d-a24e-df011c53ba8e',
  'd7a1b291-682c-48c9-96fc-b51f4e3bb540',
  'a287e043-f590-4c6c-aa76-7894b9dcbf84',
  '69751a91-4345-43f8-b6eb-9dc1b661dede',
  '61bd66cf-bea9-4dfa-90c0-0d2f73a559f4',
  '65cc6602-1885-403f-9e33-1b9dadba9a4d',
  '0f723340-c14f-4905-993c-05bcad115f1c',
  '229f4602-7f97-479a-810a-ece5da84d6a0',
  'ff7dbc05-714f-45e0-a910-2e93c84db7bb',
  '2a0b1e6d-604e-4d7c-96a8-cb3f105503f1',
  '53841354-c3ff-42b3-bd2f-9d15d9afa246',
  '5ecdfb4d-a182-4837-8b36-2797e15338d3',
  'ce4a0f70-d33f-4d57-b134-94ac48e6a1c9',
  '81dba12a-a340-4cf1-995c-10bd70567454',
  '23014ea4-92d8-4440-8aaf-031bc37ce319',
  'b96660db-c714-4025-9def-9d66102d0e3f',
  'cef21ea4-9634-4ce5-be60-9fccffb8bdc7',
  'cd11df3f-578d-4172-8e2f-30f639704d75',
  'd9e18df6-7f66-4a4e-a56c-3ab1d3de9609',
  '64630334-6250-4699-ab34-c22c2c860015',
  '04260245-798d-49b5-91ca-42f7e0861ee5',
  '2e0e159f-340a-468e-a001-418881f4cedf',
  '66af1e17-4be5-44f3-b3b6-a30a85a0d71b',
  '5efbd8d4-6c74-426e-b9cb-934513e3d699',
  'b2492707-9252-4ae9-91ea-896e1c194436',
  '3d43e00f-0242-4425-9ec0-752f264aaaa5',
  'dae87150-fd72-423d-b3eb-168dcb87fcff',
  'd3ff39b5-d42c-4a40-b042-76e6d40b0cee',
  'a5965ed7-a373-421c-bfbf-2dc69d849528',
  '0e4335b3-8a0e-494a-87f1-d5cc26ffc43d',
  '5c20170b-7bcc-4b2b-b2b5-ed3754c8fed1',
  '7b60e9d2-da5f-4e49-a908-d45592a70333',
  'b633e0f5-9d85-41a5-972d-77d5ba82d416',
  'c7727d86-c833-4951-ab88-cd18dc01c662',
  'a3267081-82a6-4866-8539-f6a890502cee');
  get diagnostics n = row_count;
  if n <> 59 then raise exception 'sources: % rows', n; end if;
  update public.meme_contents set moderation_status = 'rejected' where moderation_status = 'approved' and id in (
  '5aaf7c0f-c73f-4c96-bee1-3d2e2bcd1cc0',
  '15817867-d6cd-4315-a81c-bc1e719393d3',
  '2840a542-309e-49ac-b6da-3f3193645a06',
  'c5c7ee21-7f9a-4b92-8941-3a838310b5e5',
  '21479282-7ae4-4031-a632-fad6821ae00e',
  'ffd5baef-9eb6-43b6-992a-bb2bbc823e3f',
  '7557f53c-a505-4cbd-953b-edd96a7ccfb5',
  '52acb26a-b807-4b07-85a2-26acfa26192a',
  '0b03bd35-c342-45a3-9e95-11a2f2ad3e60',
  '2e34a917-3bf7-4982-9fce-123cf8312c8a',
  '45560492-89ec-4777-833c-c5c8083605f6',
  'ce6eee05-a785-46a4-889a-ba222a17a7ba',
  '9fc32e39-a4e5-4df6-b3be-374af6cafb1c',
  '8cc5bff5-fd62-45ce-a618-aa856bb28b56',
  '7561e633-636d-4b7b-92d5-87760af68b36',
  'd738a0a1-ac54-42cf-8bf5-517a60daf89c',
  'af219784-4b4f-4ffb-aebe-5ca603689bf6',
  'e86acb1b-570e-43dc-95ef-213a044db59f',
  'a9a2c5c1-2644-4ac3-aaf5-efee46d661c3',
  'b68e00f8-929d-49b8-bd79-02521b383342',
  '2e8699e1-c68f-4d54-9f71-cddde60f10ef',
  'd89c28c1-0eba-46af-94d2-5ec446d5ca22',
  'c8074208-761d-44c1-a069-f9a2ea4fde98',
  '7b02e681-3796-482a-960b-ce806dc41c8b',
  'e8151e2a-4327-423a-b3f8-4a1d19fb921a',
  '4e335d9f-cee8-45b0-abf4-e91268ffd5f9',
  '3fcff8a1-344e-42a5-848a-6e67d1962b81',
  '453f5de5-ac26-4f04-ae25-c415d3ccc0a5',
  '2ee7f98f-590f-4dfc-9ac0-ce47ecffb887',
  'e7bac4c8-1800-4ed5-8fd7-a1b5be677a99',
  '3d8adc69-6b3e-4289-9363-16b61217413e',
  'e717e47c-cb1c-495c-bab0-5493baa8bd24',
  'f042244e-3078-4292-aab2-6a8cb26b0363',
  'ef4af0cf-5925-403b-8369-3c7e249b37ea',
  '63f3d8bf-1aea-4363-92b2-5acaf9daa04f',
  '1a23fd13-555d-468b-911c-04d06e9cce83',
  '56964c67-3432-44bd-aa5d-edb15cd41144',
  '7e056a08-e3b8-484c-903b-85814e70c3f7',
  'bbd6b196-3de1-4550-89d0-8458a4fc4bc9',
  'a6d9ffb9-65b0-4b7e-8464-f82756881783',
  'e1592ebf-e95b-446e-a03a-b2e28423a82e');
  get diagnostics n = row_count;
  if n <> 41 then raise exception 'contents: % rows', n; end if;
end $do$;

update public.memes set
  description = $q$KBS 드라마 '가을동화'에서 재벌 2세 한태석(원빈 분)이 은서(송혜교 분)에게 사랑을 돈으로 사겠다며 내뱉는 대사에서 나온 표현이다. 극 중에서는 "사랑? 웃기지 마. 이젠 돈으로 사겠어. 얼마면 돼!"로 이어지는 격한 고백 장면이었다. 방송이 끝난 뒤에도 오래 회자되며 개그 소재와 패러디에 자주 쓰였고, 지금은 상대의 마음이나 호의를 값으로 환산하려는 태도를 과장해서 흉내 낼 때 인용한다. 기사마다 '얼마면 돼', '얼마면 되니', '얼마면 될까'처럼 표기가 조금씩 다르고, 보그 코리아의 원빈 인터뷰는 '얼마면 되는데?'로 적었다.$q$,
  origin = $q$2000년 KBS 드라마 '가을동화'에서 원빈이 연기한 한태석이 송혜교가 연기한 은서에게 하는 대사로 나왔다. 2014년과 2015년, 2016년 기사들은 이 대사를 한국 멜로 드라마의 명대사로 꼽으며 방영 후 10년 넘게 회자되었고 개그 소재로도 자주 쓰였다고 전한다. KBS가 공식 채널에 올린 영상은 이 장면을 12회로 표시한다.$q$,
  year_precision = $q$year$q$,
  content_reviewed_at = now()
where short_id = 'acm59har';

update public.memes set
  description = $q$2003년 방영된 MBC 드라마 '대장금' 5회에서 어린 장금이가 최고상궁의 질문에 '어찌 홍시라 생각했느냐 하시면, 그냥 홍시 맛이 나서 홍시라 생각한 것이온데'이라 답한 장면이 시청률 50%대의 인기와 함께 오랫동안 회자되는 명대사가 됐다.$q$,
  origin = $q$2003년 9월 29일 방영된 MBC 드라마 <대장금> 5회에서 나온 장면이다. 수라간 최고상궁 정상궁이 음식 재료를 알아맞히게 하자 어린 장금이가 유일하게 홍시를 맞히며 "어찌 홍시라 생각했느냐 하시면, 그냥 홍시 맛이 나서 홍시라 생각한 것이온데"이라는 대사를 남겼다. 시청률 50%대를 넘나들던 국민 드라마의 장면이었던 만큼 오랫동안 회자되며, 이유를 명확히 설명하기 어려운 직관적 판단을 가리키는 관용구처럼 인용되고 있다.$q$,
  year_precision = $q$year$q$,
  content_reviewed_at = now()
where short_id = 'm9qmrhxz';

update public.memes set
  origin_year = 2024,
  year_precision = $q$year$q$
where short_id = 'gq2zdefh';

update public.memes set
  summary = $q$2002년 월드컵 16강을 이룬 뒤, 히딩크 감독이 여기서 만족하지 않겠다며 한 말$q$,
  description = $q$배고픔은 음식이 아니라 다음 승리를 가리킨다. 첫 목표는 이뤘지만 멈추지 않겠다는 말이다. 겸손보다는 욕심을 드러낸 말에 가깝다. 2002년의 기록 두 건 가운데 하나는 기자에게 밝힌 포부였고, 하나는 들뜬 선수들을 꾸짖는 말이었다. 한국어로는 ‘나는 아직도 배가 고프다’, ‘나는 아직 배고프다’처럼 조금씩 다르게 옮겨 적는다.$q$,
  origin = $q$2002년 6월 15일, 기자들에게 한 말이다. 포르투갈을 이기고 16강을 확정한 다음 날, 인천문학경기장 보조구장에서 회복 훈련을 마친 뒤였다. 16강이라는 큰 목표는 이루지 않았느냐는 물음에 “첫 번째 목표는 달성했다. 하지만 나는 아직도 배가 고프다”라고 답했다. 그날 밤 올라온 문화일보 문답 기사가 우리가 찾은 가장 이른 기록이다.

2002년 6월 18일에는 선수들에게 했다. 이탈리아전을 몇 시간 앞두고, 일본이 터키에 져 탈락한 경기를 본 선수들이 농담을 주고받던 때였다. 히딩크는 자신은 아직 배고픈데 너희는 그렇지 않은 것 같다며 꾸짖었다. 2010년 코리아중앙데일리가 전한 일화다. 당시 대한축구협회 기술위원이던 이용수 교수는 그 화가 계산된 것이었다고 말했다.

흔히 이탈리아를 이긴 뒤 나온 말로 기억하지만, 문화일보 기사는 이탈리아전 사흘 전에 이미 나와 있었다. 2009년 이데일리는 이탈리아전 승리 뒤, 2012년 일간스포츠는 16강전 직후라고 적어 매체마다 시점이 다르다. 2002년 당시의 영어 원문은 찾지 못했다.

그 뒤에도 되풀이했다. 2005년 4월 에인트호벤 감독으로 챔피언스리그 8강전을 앞두고, 2008년 7월 러시아 대표팀을 유럽 4강에 올린 뒤 인천공항에서, 2012년 6월 K리그 올스타전 예고 영상에서 같은 말을 했다.$q$,
  usage_note = $q$성과를 낸 뒤 여기서 멈추지 않겠다고 말할 때 쓴다. 아래 기록 8건 가운데 7건이 그런 뜻이고, 1건은 정말 배가 고프다는 농담이다. 히딩크 이름 없이 제목에 쓰인 기사도 있어, 설명 없이 통하는 말이 됐다고 볼 수 있다.$q$,
  caution = $q$내 포부로만 쓰는 편이 안전하다. “나는 아직 배고픈데 너희는?”처럼 상대에게 돌리면 꾸중이 된다. 2002년 6월 18일에 히딩크가 선수들에게 바로 그렇게 썼다.$q$,
  usage_examples = $q$[{"situation": "신형 자동차를 의인화해 더 큰 목표를 말함", "text": "난, 아직도 배고프다", "place": "매일경제 자동차 기사", "observed_on": "2026-05-14", "source_url": "https://v.daum.net/v/20260514083305358"}, {"situation": "성과가 있었지만 할 일이 많다는 다짐", "text": "나는 아직도 배가 고프다", "place": "전북일보 김제시장 기고", "observed_on": "2025-07-06", "source_url": "https://www.jjan.kr/article/20250703580018"}, {"situation": "1위 팀이 10연승에 도전함", "text": "단독 1위 한화 아직도 배고프다", "place": "OSEN 야구 기사 제목", "observed_on": "2025-05-08", "source_url": "https://www.osen.co.kr/article/G1112564124"}, {"situation": "먹는 예능에서 정말 배고프다는 농담", "text": "나는 아직도 배가 고프다!", "place": "E채널 「토요일은 밥이 좋아」 쇼츠 제목", "observed_on": "2023-11-06", "source_url": "https://www.youtube.com/watch?v=boXIggtGUPU"}, {"situation": "회사가 새 사업에 계속 도전함", "text": "쿠팡, 아직도 배고파…신사업 흑자 날까?", "place": "뉴스핌 영상 기사 제목", "observed_on": "2022-11-02", "source_url": "https://news.nate.com/view/20221102n08623"}, {"situation": "햄버거 회사가 더 큰 시장을 노림", "text": "나는 아직 배고프다", "place": "기호일보 기사 제목", "observed_on": "2022-09-14", "source_url": "https://www.kihoilbo.co.kr/news/articleView.html?idxno=995540"}, {"situation": "지역이 작은 성과에 머물지 말자는 주장", "text": "아직도 배가 고프다", "place": "매일신문 칼럼 제목", "observed_on": "2009-09-03", "source_url": "https://www.imaeil.com/page/view/2009090311432450464"}, {"situation": "유학생이 지금은 중간 목표라며 인용", "text": "나는 아직도 배가 고프다", "place": "아주대학교 칼럼 제목", "observed_on": "2008-07-16", "source_url": "https://www.ajou.ac.kr/kr/ajou/column.do?mode=view&articleNo=72609"}]$q$::jsonb,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  year_precision = $q$year$q$,
  content_reviewed_at = now()
where short_id = 'gnact78h';

update public.meme_sources set title = $q$나는 아직도 배가 고프다! | 토요일은 밥이 좋아$q$, creator_name = $q$E채널$q$ where id = '64c7aa96-aabd-4f27-8887-a9c846ae654f';

update public.meme_sources set title = $q$[캡틴 코리아] "나는 아직 배가 고프다"…히딩크 감독$q$, creator_name = $q$SBS 뉴스$q$ where id = '20a8bdb7-b263-41c9-97bd-89060cfc905f';

insert into public.meme_sources (meme_id, platform, source_url, title, creator_name, source_role, rights_basis)
select m.id, 'Web', v.url, v.title, v.publisher, 'secondary_reference', 'link_only'
  from (values
    ('acm59har', $q$https://www.vogue.co.kr/?p=27349$q$, $q$아름다운 청년 원빈과 봉준호 인터뷰!$q$, $q$보그 코리아$q$),
    ('gnact78h', $q$https://www.munhwa.com/article/10373654$q$, $q$히딩크, ‘나는 아직도 배고프다’$q$, $q$문화일보$q$),
    ('gnact78h', $q$https://www.koreajoongangdaily.com/sports/motivating-players-by-any-means-necessary/10947615$q$, $q$Motivating players by any means necessary$q$, $q$코리아중앙데일리$q$),
    ('gnact78h', $q$https://m.edaily.co.kr/News/Read?newsId=01400566589594456&mediaCodeNo=258$q$, $q$히딩크, 첼시서도 '나는 아직도 배고프다'$q$, $q$이데일리$q$),
    ('gnact78h', $q$https://isplus.com/article/view/isp201206080053$q$, $q$히딩크, “나는 아직 배고프다” K-리그 올스타전 참석?$q$, $q$일간스포츠$q$),
    ('gnact78h', $q$https://www.ytn.co.kr/_ln/0309_200504131145423469$q$, $q$히딩크, 아직도 배가 고프다$q$, $q$YTN$q$),
    ('gnact78h', $q$http://www.ijejutoday.com/news/articleView.html?idxno=55532$q$, $q$히딩크 "나는 여전히 배고프다"$q$, $q$제주투데이$q$)
  ) v(short_id, url, title, publisher)
  join public.memes m on m.short_id = v.short_id;

do $do$
begin
  if (select count(*) from public.memes where moderation_status = 'approved' and short_id in ('n4srdru6','m9qmrhxz','ftx4r8r9','gq2zdefh','f2u4n8u2','wc8266rp','gnact78h','zp58qm98','acm59har','qwme37gx')) <> 10 then
    raise exception 'a document is no longer public';
  end if;
end $do$;
