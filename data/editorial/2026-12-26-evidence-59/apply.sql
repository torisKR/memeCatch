-- 2026-12-26: rewrites 59 documents from checked sources, adds 239 sources
-- and takes 51 unrelated, made-up or dead ones off the pages.
-- Run once: psql -v ON_ERROR_STOP=1 -1 -f apply.sql. Undo with rollback.sql.
do $do$
declare n int;
begin
  -- Nobody edited these documents since they were read.
  select count(*) into n from public.memes m join (values
    ('2au7br9f', '7d95d68aa227bcbcd476e7a74de4283a'),
    ('3qc4nr6p', '475d3d7fd72fb8bb3574733168c209c2'),
    ('3t93h8ru', '93057bd249ee975a729c7ae0143f01b8'),
    ('3zm24ew8', '9433ea9d9e7e8449e2411ef77202da4d'),
    ('64u6wftq', '1aaa4617a9b962a530317c2883f25eab'),
    ('68jvjktr', 'c61354fddb04e074162d1d03f84404dd'),
    ('6jh86zgk', '5b2facfacfe2be98143f57e3ba58bf79'),
    ('6mshw7z9', 'a3d91714322e8e04b07e365034b052f7'),
    ('6umhkq5y', 'f24c1bf3bd0aaca3e195745eec1faa3f'),
    ('793w6xjv', 'a30e74fa125829dd8a9390cead513c58'),
    ('7hgpw8mh', '4aa20acf776676239476998b40bc060d'),
    ('825zwnk4', 'fdb5d58678b41d477b1f719ca1d72233'),
    ('8kdqbymh', 'b78c718e823f59700fd067b591fbc209'),
    ('a8txvsut', '1649209ef61e56adf0602ebf3cdbaa2a'),
    ('a9zmnefq', 'b99b4f005ef61ee62de1cc7a36bfad22'),
    ('acm59har', '99caed3ee72a044fa7333da33bcee504'),
    ('aufsna4z', '78bd52678a8a303fb2023f1db37171a9'),
    ('bbncxqzh', '3449b13d45356d99e825955afca2c83a'),
    ('bjj96x3t', '998bc3417e9119ea3d50a7687ee3835b'),
    ('bnhvbgk6', '0fb7b82782099ffc1bfa384dec84ff58'),
    ('c6bu6up2', 'e74727b535cecaa7b6a1563a4e14b986'),
    ('cg9uvyv5', 'e6a4524dbf7ed1a0474387e15a4b9e63'),
    ('chmhpbjd', '98dde50933918ff1649aa369c673eb5d'),
    ('dj24zx6c', '108f001d2cd8773fcfea0ec88e2b4411'),
    ('epzwegpc', '6ad26121595401bcc9bb64e5895f8754'),
    ('fedrc4zu', '2adc2d3e338a4c0e34b9971043e04041'),
    ('g2ubgtj4', '809175784908bccd42a9861a2d69a71c'),
    ('g9jsxkfb', '574fe7a48de4ba2290eca218a35d0256'),
    ('gq2zdefh', '1dcf0e96899d09fe2807cfa149fb7ab4'),
    ('h49br6xs', 'db325c7fde07998074103bba0ef816aa'),
    ('h4w6zhbr', 'c2b2fdd1c5333d3ee2235c10934931dc'),
    ('hfm8tfmd', '80dfd90a7ae6c0d19b27e199cd20b980'),
    ('jnvtdwtz', 'a6d6fe1c35b917cb23a627725c0099ad'),
    ('m8nj7cm6', '827cecfa0cdaecf770678b4737867b2a'),
    ('m9qmrhxz', 'c50e29e791cccfcd7c7507059c316e74'),
    ('mzgvq8xt', '20d0dcd0c075107c0e15b25c37ed40c1'),
    ('n2jxctj2', 'bcddad0f18d10cca7b8500ce9c704b9f'),
    ('n3gkrzah', '8b8f277d66430d0db871b60964dac03e'),
    ('nwrkxzua', 'c3ce4511481be18e75d864e94f6696af'),
    ('py3fd5gq', '31eba1a7dd6d1b01597adb0fc1080755'),
    ('qpgnpt7m', '4d148a28dc332b5d36e2c0a8a4306bda'),
    ('qwgxkeva', 'fb5564a772f08f9da47fed932ce4ae1f'),
    ('qzn5gs9f', '5f048d4cd64ec907504d92707a373470'),
    ('ra86attn', '74e2d66ecf48fb75c7bb3a8bce28e133'),
    ('rqjcm7af', '33d7500e14e669c87f8b5a0fc2a5aaf3'),
    ('rst6agpj', '3ba3e5af151bcc91d0c3e2b1575d5f78'),
    ('tj5rze52', 'e4a630e1625076898897fe7925800db3'),
    ('u5w3wz3t', '2a33aa689b45e1b563c2273e937351df'),
    ('ujgvhuha', 'fd4a8b5c981ced7e8e4c6a67f76f28d9'),
    ('us5jg4gj', 'fd401915b779a11889dd6566a29be8c1'),
    ('uvft4u9n', '6402a35efc1aa9c663e7cbd9461880a2'),
    ('v2kq6jp9', '64dbc844ce24562e6569355208587bbb'),
    ('vmyzpbcj', '8af6b3fdfbaa66f3b96ed83cfdea8a2c'),
    ('wtcrevxq', 'abc5548b684fe799d319216a273ada98'),
    ('xawqwxax', '48ebad0a948f5b1d9ad175ae31ea89e1'),
    ('xb493bq3', 'b6740311ecad53a5dc911d264f169eb5'),
    ('xedax3m5', '3f845191e69195954a6c575808ec1870'),
    ('zcg68bbz', '18c30bf32f8bf7157560a4db20520012'),
    ('zsfh8dr5', 'ec3d1271b60873b8f41b4f1e50ce81a8')
  ) v(short_id, prose) on v.short_id = m.short_id
   where m.moderation_status = 'approved' and md5(concat_ws(chr(31), coalesce(m.summary, ''), coalesce(m.description, ''), coalesce(m.origin, ''), coalesce(m.usage_note, ''), coalesce(m.caution, ''))) = v.prose;
  if n <> 59 then raise exception 'documents changed since they were read: % of 59 match', n; end if;
  update public.meme_sources set hidden_from_public = true where hidden_from_public is distinct from true and id in (
  '06568975-fc3c-40f3-b464-923d2ebfaa15',
  '0975385f-481e-4d05-982f-247f86d472ff',
  '0aa50100-4d60-4478-975c-da28940adc4a',
  '14abfcf3-9fca-466a-b49c-79708828d2da',
  '16fce6bb-a06a-40a9-aa64-d5f4a2cca8d3',
  '182a12ea-090f-4bfa-8964-d3fe50cc760f',
  '1a58746d-84f8-4b78-87d2-1bb0731c41fe',
  '1f57e465-1f01-4bc1-828f-00cc27d77efc',
  '261bda60-0907-4911-a440-02ec38fcc764',
  '2d55d29f-9c2f-4e82-b830-6b86de5deae4',
  '2fdde747-661c-40e6-b4b5-edfa2e8fe5d7',
  '3230a458-bb6b-4659-b77e-dcc575a57c4a',
  '3ab3e9b0-0a06-46e2-9cee-3518ed15d8fc',
  '3d408422-8ec2-4f2b-884a-723d2cf52450',
  '3d554b09-58bc-4d9b-9a88-a24999264a69',
  '3f6796f1-e4ba-437a-b088-373bd9d8d7ee',
  '46fa8f8d-7770-4c74-91a0-d422d52706e2',
  '497b7553-50c3-4f39-a4ff-fb45c342e39f',
  '54e25023-f1d8-4f3c-a05a-e0338f34be73',
  '57ee1f75-4c1a-48c9-8b8f-fa392587ee3d',
  '5917e4c2-efe0-44d2-aed4-38493a4736fb',
  '5b5e61fa-53f0-4861-956c-767f7f5b9925',
  '616c6571-e454-4dec-93c5-41a798e5aa8a',
  '753caacb-4c4b-45b5-a9ee-31491afb2fb0',
  '7c7578f6-4ffb-48ae-bee6-8981c184da46',
  '84c40f10-efdd-4940-b428-ca3299edf154',
  '8ad28413-567f-41b0-9a84-d16782167277',
  '8f0721d0-304e-4305-84e3-b044be2aa5ae',
  '96772d6e-b328-4a0f-848a-3d7144ad4fef',
  '96849ba4-bf76-4535-a32a-c3f437ebf44f',
  '9a4b1748-9611-42a3-b536-09aa49a56e38',
  'abc70de5-e7f1-4533-aed8-3c84dd3aa1eb',
  'ac3dc9e5-9cff-4355-a9be-a8608e237d6e',
  'aded3aa0-cfae-4df0-8f70-cd0f2dd7d841',
  'bc9ee00b-36bc-43a5-aa54-893d2b41322b',
  'c140581c-f281-495e-b921-f01f30560cd1',
  'caea70eb-e960-43be-92dc-37659dc2d29f',
  'ccd654dd-f283-4eb2-85df-273f3cd78db9',
  'd190d3f3-182f-4bc0-8b3e-7281b175320b',
  'd43fd08e-c7dc-40e9-9404-c0e1b45ad262',
  'd7420d16-224c-4b44-a741-3aa91aa7dff4',
  'd83f3305-443d-4f9f-b5d7-cd35573b1b34',
  'e1ce7847-4d28-4ee9-9165-396a1fbd82ca',
  'e2bbe8a2-bea1-402a-a321-9567daaf5187',
  'e5079937-6720-4cc4-9789-e2b8c91c11e2',
  'e7d384b9-de29-4ed6-bfd3-fa207b87c0af',
  'e8019a1f-9cd8-45bb-a1ad-95850fff8d2a',
  'f23a2d5d-f0a5-4fe8-a22e-d1952d24432d',
  'f47cca03-0996-470f-aec6-76b9615f7d77',
  'f4e3dfb4-648c-4a23-8cb0-461b3c8faf20',
  'f7fe1010-a65e-4ec6-8dc9-890d161cba4b');
  get diagnostics n = row_count;
  if n <> 51 then raise exception 'sources: % rows', n; end if;
end $do$;

update public.memes set
  summary = $q$브라질 펑크 MENTE MÁ의 ‘toma toma’가 ‘도마’로 들려 이름이 붙은 춤 챌린지$q$,
  description = $q$‘도마’는 주방 도마가 아니라 브라질 펑크 곡 MENTE MÁ에서 반복되는 포르투갈어 ‘vai, toma, toma, toma(받아)’가 그렇게 들린 것이다. 위픽레터가 풀이한 가사의 대략은 30구경 소총과 총알 세례 이야기다. 이 매체는 권총 모양이 들어간 안무도 이 가사에서 왔다고 보았다. 매력으로는 따라 하기 쉬운 노래와 안무, 비주얼을 내세우는 분위기를 꼽았다. 기사와 영상 제목에는 ‘도마도마’보다 짧은 ‘도마 챌린지’도 자주 보인다.$q$,
  origin = $q$곡은 브라질의 Nakama와 Mc Staff가 만든 MENTE MÁ다. 애플 음원 정보의 발매일은 2025년 5월 1일이다.

챌린지의 출발점으로는 라이즈 원빈이 꼽힌다. 위픽레터는 2025년 7월 말 원빈의 숏폼이 중국 도우인에서 퍼진 뒤, 한국 아이돌들 사이로 번졌다고 정리했다. 인사이트는 팬들이 원빈의 챌린지에 ‘원빈행진곡’이라는 별명을 붙였고, 중국의 대형 쇼핑몰과 대학 강의에서도 영상이 재생됐다고 전했다.

2025년 10월에는 2NE1 산다라박이 같은 곡으로 춘 영상이 기사로 나왔다. 2026년 2월에는 지드래곤, 3월에는 아이브 레이의 ‘도마 챌린지’를 제목에 단 영상이 유튜브에 올라왔다. 2026년 6월 한 가요 기사는 기획사가 만든 챌린지와 달리 팬덤이 남의 노래에 춤을 붙여 퍼뜨리는 ‘역챌린지’의 대표 사례로 원빈의 도마 챌린지를 들었다.$q$,
  usage_note = $q$가수 이름 뒤에 붙여 누가 이 춤을 췄는지 가리키는 말로 쓴다. 기록 4건은 모두 이 곡에 맞춘 산다라박, 원빈, 지드래곤, 아이브 레이의 춤을 다룬 영상이나 기사의 제목이다. 일상 대화에서 다른 뜻으로 쓴 기록은 찾지 못했다.$q$,
  caution = $q$‘도마’만 쓰면 ‘도마에 올랐다’(비판받다)나 주방 도마와 섞여 검색된다. 원곡 가사는 총을 소재로 하니 어린이 행사나 공식 홍보에 쓸 때는 가사를 확인한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "도마 챌린지", "place": "스타뉴스 연예 기사 제목", "situation": "가수가 올린 춤 영상을 전함", "source_url": "http://v.daum.net/v/20251007062848181", "observed_on": "2025-10-07"}, {"text": "원빈 도마챌린지 20분 반복", "place": "유튜브 영상 제목", "situation": "원빈의 챌린지 장면을 반복해서 보려고 이어 붙인 영상", "source_url": "https://www.youtube.com/watch?v=HrVjL7nMIkU", "observed_on": "2025-10-13"}, {"text": "지드래곤 도마 챌린지", "place": "유튜브 영상 제목", "situation": "지드래곤의 춤 장면을 올림", "source_url": "https://www.youtube.com/watch?v=HSBEVHvnMFc", "observed_on": "2026-02-07"}, {"text": "아이브 레이 (IVE REI) - '도마' 챌린지 직캠", "place": "유튜브 팬콘서트 직캠 제목", "situation": "팬콘서트에서 춘 장면을 올림", "source_url": "https://www.youtube.com/watch?v=NNyuj9v2eYI", "observed_on": "2026-03-22"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2025,
  source_work_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2025,
  content_reviewed_at = now()
where short_id = '2au7br9f';

update public.memes set
  summary = $q$펜과 사과, 파인애플을 말로 합치는 피코타로의 2016년 노래. 낱말을 이어 붙이는 패러디 틀로 퍼졌다$q$,
  description = $q$“I have a pen, I have an apple”처럼 가진 물건 두 개를 말한 뒤 이름을 이어 붙이는 노래다. 쉬운 영어 낱말을 이어 붙이는 것이 거의 전부인 단순한 가사다. 물건 이름만 갈아 끼우면 되니 광고는 치즈 스틱을 넣었고, 코미디 프로그램도 같은 틀을 가져다 썼다. 일본의 업무 메일 이야기에서 PPAP는 비밀번호를 건 압축파일과 그 비밀번호를 같은 경로로 보내는 방식을 가리키기도 한다. ITmedia에 따르면 이 이름도 피코타로의 노래에서 힌트를 얻어 붙였다.$q$,
  origin = $q$일본의 고사카 다이마오가 ‘피코타로’라는 캐릭터로 2016년 8월 25일 유튜브에 영상을 올렸다. 9월 저스틴 비버가 트위터에서 가장 좋아하는 영상이라고 소개했고, 45초짜리 이 곡은 10월 29일 자 빌보드 ‘핫 100’에 77위로 올라 차트에 든 가장 짧은 곡으로 기네스 기록이 됐다.

국내에서는 2016년 10월 14일 트와이스 지효·모모·사나가 따라 한 영상을 모은 글이 인스티즈에 올라왔고, 11월 17일 롯데리아가 배우 김민교를 내세워 ‘롱치즈스틱’ 판 광고를 올렸다. 같은 달 25일에는 피코타로가 이튿날 킨텍스에서 열리는 시상식에 온다는 보도가 나왔다. 2021년에는 tvN 「코미디빅리그」의 ‘오동나무엔터’에서 김성원이 이 형식을 다시 썼다.

2026년 12월 9일 피코타로 공식 채널은 10주년에 맞춰 ‘2026 long ver.’를 새로 공개했다.$q$,
  usage_note = $q$물건이나 낱말 두 개를 합쳐 새 이름을 만드는 장난에 쓴다. 기록 4건 가운데 2건은 롯데리아 신제품 광고와 「코미디빅리그」 코너처럼 형식을 가져다 바꾼 것이다. 나머지는 피코타로가 직접 나온 냥코 대전쟁 협업 홍보와, 아이돌이 노래를 따라 한 영상 모음이다.$q$,
  caution = $q$일본 업무 대화에서 ‘PPAP 방식’은 노래가 아니라 압축파일 메일 이야기일 수 있다. 롯데리아 광고는 2016년 당시 ‘19cm’ 표현이 성적 묘사로 읽힌다는 반응이 함께 보도됐으니 바꿔 부를 때 낱말을 살핀다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "지효,모모,사나 버전 PPAP", "place": "인스티즈 공개 게시글 제목", "situation": "아이돌이 따라 한 영상과 움짤을 모아 올림", "source_url": "https://www.instiz.net/pt/4135711", "observed_on": "2016-10-14"}, {"text": "#롱치즈스틱스틱롱", "place": "롯데리아 공식 채널 광고 설명", "situation": "신제품 이름을 PPAP 식으로 이어 붙임", "source_url": "https://www.youtube.com/watch?v=8K8YbDwGnEs", "observed_on": "2016-11-17"}, {"text": "냥코 대전쟁×피코 타로(PPAP) 콜라보 프로모션 영상", "place": "모바일 게임 공식 채널 영상 제목", "situation": "게임 협업 캠페인 홍보", "source_url": "https://www.youtube.com/watch?v=jcCq-V3pIlo", "observed_on": "2016-12-12"}, {"text": "[오동나무엔터 ep.34] PPAP 사과 버전?!?!", "place": "tvN 「코미디빅리그」 공식 채널 영상 제목", "situation": "코미디 코너에서 형식을 변주함", "source_url": "https://www.youtube.com/watch?v=NfTJlMht4ac", "observed_on": "2021-12-20"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2016,
  source_work_year = 2016,
  meme_first_seen_year = 2016,
  korea_viral_year = 2016,
  content_reviewed_at = now()
where short_id = '3qc4nr6p';

update public.memes set
  summary = $q$2012년 개콘 ‘멘붕스쿨’에서 박성호가 “사람이 아니무니다”라고 하던 캐릭터$q$,
  description = $q$개그맨 박성호가 금발과 짙은 눈화장, 일본식 한국어 말투로 연기한 학생 캐릭터다. ‘갸루’는 영어 girl의 일본식 발음에서 온 말로 특이한 화장을 한 여성을 가리킨다. 자기 존재를 스스로 부정하는 엉뚱한 대답이 웃음을 만든다. 박성호는 2012년 8월 ‘사람이 아니무니다’에 대해, 남에게 “너 사람도 아니야” 하는 말을 자기 자신에게 던져 본 것이라고 설명했다.$q$,
  origin = $q$KBS2 ‘개그콘서트’의 코너 ‘멘붕스쿨’은 2012년 6월 24일 첫 방송을 했다. 황현희가 상담교사를 맡아 문제 학생들 때문에 ‘멘탈 붕괴’에 빠지는 구성이었고, 첫날 소개에 갸루상은 없었다.

7월 8일 방송을 전한 뉴스엔 기사는 갸루상이 이날 첫선을 보였다고 적었다. 같은 매체의 8월 인터뷰는 코너 2회부터 나왔다고 해 날짜가 엇갈린다. 7월 8일 방송에서 박성호는 아유미의 ‘큐티허니’를 부르며 나와 남자도 여자도 아니라고 했다. 그날 시청률 조사업체 TNmS 기준으로 ‘멘붕스쿨’은 30.2%를 기록해 개콘 코너 1위에 올랐다. 7월 22일 방송(655회)은 KBS 공식 채널에 다시 올라와 있다.

8월에는 일부 일본 누리꾼이 일본인을 깎아내리는 개그라며 불편해한다는 보도가 나왔다. 박성호는 스포츠동아에 분장과 말투는 개그를 위한 장치일 뿐이며 일본 문화를 비하할 뜻은 없었다고 말했다. 9월에는 수지, 장근석 같은 연예인의 갸루상 분장이 잇따라 기사가 됐고, 10월 이후에는 코너와 상관없는 기사 제목에도 ‘아니무니다’가 쓰였다.$q$,
  usage_note = $q$기록 6건 가운데 4건은 ‘사람이 아니무니다’를 쓰고, 2건은 ‘이것은’, ‘일본인’으로 앞말을 바꿨다. 쓰임으로 보면 3건은 지자체 일본어 누리집, 노동자 처우, 어린이집 폭행처럼 잘못된 일을 꼬집는 말이다. 나머지는 예능의 포도 홍보 애드리브, 야근에 지친 직장인의 하소연, 갸루 분장을 알린 기사 제목이다.$q$,
  caution = $q$일본인의 한국어 발음을 흉내 낸 캐릭터라 방송 당시에도 일본인 비하라는 지적이 있었다. 일본인이나 외국인 앞에서 말투를 따라 하거나, 그 말투로 상대를 부르는 것은 피한다.$q$,
  usage_context = $q${"sns": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "연기가 아니무니다. 사람이 아니무니다", "place": "KBS2 「청춘불패 시즌2」 장면을 전한 한국일보 기사", "situation": "예능에서 수지가 갸루상 분장으로 포도를 홍보함", "source_url": "http://v.daum.net/v/20120923145905746", "observed_on": "2012-09-23"}, {"text": "지자체 일본어 홈피 이것은 아니무니다", "place": "서울신문 기사 제목", "situation": "지방자치단체 일본어 누리집의 문제를 꼬집음", "source_url": "http://v.daum.net/v/20121016034125683", "observed_on": "2012-10-16"}, {"text": "부당대우 받는 노동자 사람이 아니무니까?", "place": "한겨레 경제 칼럼 제목", "situation": "출연료를 못 받은 연기자 등 노동 처우를 비판함", "source_url": "http://v.daum.net/v/20121202201014537", "observed_on": "2012-12-02"}, {"text": "사람이 아니무니다", "place": "개그콘서트 ‘도찐개찐’ 방송 기사", "situation": "어린이집 폭행 사건을 비판하며 옛 유행어를 다시 씀", "source_url": "http://v.daum.net/v/20150125220006935", "observed_on": "2015-01-25"}, {"text": "‘사람이 아니무니다’라고 외치고픈 심정", "place": "경향신문 청년 노동 기획 기사", "situation": "야근과 주말 출근이 힘들다는 직장인의 말", "source_url": "http://v.daum.net/v/20160119060011129", "observed_on": "2016-01-19"}, {"text": "박한별, 두 아이 엄마의 갸루 변신 “일본인 아니무니다\"", "place": "미디어파인 연예 기사 제목", "situation": "배우의 갸루 화장을 소개함", "source_url": "https://cp.news.search.daum.net/p/178309694", "observed_on": "2026-06-04"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2012,
  source_work_year = 2012,
  meme_first_seen_year = 2012,
  korea_viral_year = 2012,
  content_reviewed_at = now()
where short_id = '3t93h8ru';

update public.memes set
  summary = $q$'아~기상어 뚜루루뚜루'로 시작하는 핑크퐁의 동요 '상어 가족'과 그 율동$q$,
  description = $q$더핑크퐁컴퍼니가 2015년 만든 동요 '상어 가족'과, 2016년 아이들의 율동을 넣어 다시 낸 '핑크퐁 아기상어 체조'를 가리킨다. 일간스포츠는 중독성 있는 후렴구와 따라 하기 쉬운 안무를 인기 이유로 꼽았다. 안전 교육 노래로 개사되고, 야구장 등장곡이나 시위대가 차 안의 아기에게 불러 준 노래로도 쓰였다.$q$,
  origin = $q$상어 가족 노래는 2015년 더핑크퐁컴퍼니(당시 스마트스터디)가 선보였다. 세계적 유행은 두 아이와 춤 동작을 더한 2016년의 '핑크퐁 아기상어 체조'에서 나왔다고 유튜브 공식 블로그는 설명한다. 이 영상은 2020년 11월 '데스파시토'를 제치고 유튜브 조회수 1위가 됐고, 2022년 1월 13일 유튜브 영상 가운데 처음으로 100억 뷰를 넘겼다. 같은 블로그에 따르면 2025년 6월에는 160억 뷰를 돌파했다.

노래의 뿌리는 북미권 구전동요다. 2019년 3월 미국 작곡가 조니 온리는 자신이 2011년에 낸 '베이비 샤크'를 핑크퐁이 베꼈다며 한국 법원에 소송을 냈다. 회사는 구전동요를 자체 편곡한 것이라고 맞섰고, 2025년 8월 14일 대법원은 작곡가의 패소를 확정했다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 가사나 영상을 바꿔 공공 안내에 쓴 것이다. 서울시의 방역 감사 노래, 행정안전부 등의 구명조끼 노래, 서울교통공사의 지하철 안전 영상이 그렇다. 나머지 2건은 레바논 시위대가 아기에게 불러 준 노래와, 워싱턴 내셔널스의 백악관 우승 행사에서 해병대 악단이 연주한 등장곡이다.$q$,
  caution = $q$대법원 판결은 미국 작곡가의 저작권 침해 주장을 받아들이지 않은 것이지 핑크퐁의 영상과 캐릭터를 마음대로 써도 된다는 뜻이 아니다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "상어가족의 영어판 '베이비 샤크'(Baby Shark)를 부르기 시작한 것", "place": "YTN 국제 기사", "situation": "레바논 시위대가 차 안의 아기를 위해 '베이비 샤크'를 부른 장면", "source_url": "https://www.ytn.co.kr/_ln/0104_201910221705064588", "observed_on": "2019-10-22"}, {"text": "singalong tune “Baby Shark.”", "place": "Roll Call 기사", "situation": "워싱턴 내셔널스의 백악관 우승 행사에서 해병대 악단이 연주한 장면", "source_url": "https://rollcall.com/2019/11/04/the-nats-got-a-custom-white-house-walkout-song/", "observed_on": "2019-11-04"}, {"text": "핑크퐁·아기상어와 함께 ‘참, 고마워요!’ 캠페인", "place": "서울시 '내 손안에 서울' 기사 제목", "situation": "방역에 협조한 시민에게 개사곡으로 고마움을 전하려고", "source_url": "https://mediahub.seoul.go.kr/archives/1297792", "observed_on": "2020-10-12"}, {"text": "아기상어 구명조끼 송", "place": "베이비뉴스 기사(행정안전부 등 합동 캠페인)", "situation": "어린이에게 물놀이 구명조끼 착용을 알리려고", "source_url": "https://ibabynews.com/news/articleView.html?idxno=106177", "observed_on": "2022-07-04"}, {"text": "\"아기상어 10주년\"…더핑크퐁컴퍼니, 지하철 안전 캠페인 연다", "place": "디지털데일리 기사 제목", "situation": "더핑크퐁컴퍼니와 서울교통공사가 지하철 사고 예방 영상을 함께 만든다고 알림", "source_url": "https://www.ddaily.co.kr/page/view/2025090310370616607", "observed_on": "2025-09-03"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2015,
  source_work_year = 2015,
  meme_first_seen_year = 2016,
  content_reviewed_at = now()
where short_id = '3zm24ew8';

update public.memes set
  summary = $q$'SKY 캐슬' 한서진의 급한 '선생님'이 '쓰앵님'으로 들려 퍼진 호칭$q$,
  description = $q$‘선생님’을 급하게 부르면 ‘쓰앵님’처럼 들린다는 데서 나온 호칭이다. JTBC ‘SKY 캐슬’에서 학부모 한서진(염정아)이 입시 코디네이터 김주영(김서형)을 부르는 말이 그렇게 들린다며 일부 시청자가 퍼뜨렸다. 연말정산을 맡기라는 행정안전부 홍보물이나 조카의 입시를 책임지는 이모의 사례처럼, 일을 대신 맡아 주는 사람을 부르는 말로도 쓰였다. 부르는 사람이 만든 발음이지만 별명은 불리는 쪽에 옮겨 가, 김주영이나 그 역의 김서형을 ‘쓰앵님’이라 부르기도 했다.$q$,
  origin = $q$‘SKY 캐슬’은 2018년 11월 23일 첫 방송해 2019년 2월 1일 20부작으로 끝났다. 유행은 종영 전에 이미 퍼져 있었다. 행정안전부는 2019년 1월 15일 페이스북과 인스타그램에 연말정산 안내를 올리며 정부24를 ‘쓰앵님’으로 표현했다. 1월 23일에는 윤아가 카페에서 음료를 기다리며 이 말투를 썼다.

정작 말한 사람은 몰랐다. 염정아는 2019년 2월 7일 종영 인터뷰에서 젊은 층이 쓰는 신조어인 줄 알았고, 주변에 물어본 뒤에야 급하게 말한 ‘선생님’이 그렇게 들린다는 것을 알았다고 했다. 2022년 7월 MBC 라디오 ‘두시의 데이트’에서는 발음이 좋은 편이라 자기 나름대로는 ‘선생님’이라고 말한 것이라고 다시 설명했다.

드라마가 끝난 뒤에는 현실의 고액 입시 코디를 ‘대치동 쓰앵님들’이라 부른 기사가 나왔고, 2024년 채널A 예능에서는 조카의 입시를 챙기는 이모를 두고도 쓰였다.$q$,
  usage_note = $q$무언가를 대신 책임져 줄 사람을 부르거나, 그런 사람을 가리킬 때 쓴다. 기록 8건 가운데 2건은 연예인의 패러디이고, 나머지는 행정안전부 홍보물, 공연 홍보, 사교육 기사, 예능, 기업 기사, 사내 팀 이름이다. 사교육과 관계없는 정부24 서비스나 연예인의 대사 패러디에도 붙었다.$q$,
  caution = $q$‘선생님’을 일부러 뭉갠 발음이라 실제 교사나 교수에게 직접 쓰면 놀리는 것으로 들릴 수 있다. 입시 코디와 고액 사교육이 함께 떠오르는 말이라 수험생 가족 앞의 진지한 상담 자리에는 어울리지 않는다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "\"쓰앵님~ 복잡한 연말정산 서류는 저한테 맡기시죠\"", "place": "뉴스1 기사 제목 (행정안전부 SNS 홍보)", "situation": "정부24 증빙서류 발급 안내를 드라마 패러디로 만듦", "source_url": "https://v.daum.net/v/20190116141127893", "observed_on": "2019-01-16"}, {"text": "\"쓰앵님(선생님) 저에게 버블티를 빨리 주셔야 합니다\"", "place": "스타뉴스가 전한 윤아의 인스타그램 글", "situation": "카페에서 음료를 기다리며 한 대사 패러디", "source_url": "https://v.daum.net/v/20190123173807883", "observed_on": "2019-01-23"}, {"text": "김주영 쓰앵님 변신한 'We all lie' 커버영상", "place": "뉴스엔 가요 기사 제목", "situation": "가수 바다가 드라마 인물로 꾸미고 주제곡을 부름", "source_url": "https://v.daum.net/v/20190128082539810", "observed_on": "2019-01-28"}, {"text": "'클래식 음악 쓰앵님' 도전", "place": "연합뉴스 공연 기사 제목", "situation": "김서형이 클래식 음악회 사회를 맡음", "source_url": "https://v.daum.net/v/20190215114601416", "observed_on": "2019-02-15"}, {"text": "'현실판 SKY캐슬' 월 50억도 '땡기는' 대치동 쓰앵님들", "place": "한국경제 팩트체크 제목", "situation": "고액 입시 컨설턴트를 가리킴", "source_url": "https://v.daum.net/v/20190305085501920", "observed_on": "2019-03-05"}, {"text": "쓰앵님(?) 맞네, 그 유명한 쓰앵님", "place": "동아닷컴이 전한 채널A 예능 속 MC 발언", "situation": "조카 입시를 책임지는 이모를 두고 감탄", "source_url": "https://v.daum.net/v/20240107112419879", "observed_on": "2024-01-07"}, {"text": "“쓰앵님 잊으세요”… ‘AI 컨설팅’으로 동네학원 선생님 돕는", "place": "디지털타임스 기업 기사 제목", "situation": "대치동이 아니라 동네학원 선생님을 돕는다는 AI 컨설팅 기업을 소개함", "source_url": "https://v.daum.net/v/20251023154423918", "observed_on": "2025-10-23"}, {"text": "사내 AI 해커톤서 ‘쓰앵님 팀' 대상 수상", "place": "지디넷코리아 기사 제목", "situation": "교육 기술 회사의 사내 팀 이름", "source_url": "https://v.daum.net/v/20260728213351520", "observed_on": "2026-07-28"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2018,
  source_work_year = 2018,
  meme_first_seen_year = 2019,
  korea_viral_year = 2019,
  content_reviewed_at = now()
where short_id = '64u6wftq';

update public.memes set
  summary = $q$엄마가 늙지 않고 지금 모습 그대로 곁에 있기를 바라는 마음을 식품 가공법에 빗댄 말$q$,
  description = $q$동결건조는 얼려서 수분을 없애 오래 보관하는 방법이다. 여기서는 소중한 사람을 지금 모습 그대로 간직하고 싶다는 뜻이다. 먹을 것에나 쓰는 말을 엄마에게 붙이니 처음 듣는 사람은 놀라고, 뜻을 알면 ‘늙지 마’라는 말이 된다. 광주일보는 직접 말하면 민망하고 진지하게 꺼내면 슬퍼질 마음을 장난스럽게 돌려 말한 표현에 가깝다고 풀었다. 대상이 늘 엄마인 것은 아니다. 배우의 모습이나 노래에 붙인 제목도 있다.$q$,
  origin = $q$캐릿(2026년 3월 11일)과 트렌드 뉴스레터 Trend A Word(2026년 2월 25일)는 2025년 9월 X에 올라온 글에서 시작됐다고 적었다. 캐릿이 옮긴 문장은 “엄마 동결건조 시키고 싶다”이다. 처음 쓴 글 자체는 확인하지 못했다.

2025년 12월 31일에는 TV리포트가 연기대상 레드카펫에 선 배우의 사진 기사 제목을 ‘동결건조 시키고 싶은 비주얼’이라고 달았다.

2026년 2월 뉴스레터는 딸이 메시지로 보낸 이 밈을 받은 어머니가 답장이 느리다는 뜻이냐고 되물은 캡처가 화제였다고 전했다. 캐릿은 스레드에 ‘자녀가 쓰는 이 말이 무슨 뜻이냐’고 묻는 글이 올라오면서 다시 주목받았다고 설명했다.

이후 3월 오마이뉴스 시민기자 글, 5월 광주일보 어버이날 기사, 6월 KBS 1라디오 방송과 코리아중앙데일리 지면에 차례로 등장했다. 중앙데일리는 영어 학습 기사에서 이 말을 ‘Freeze-dry mother’로 옮겼다.$q$,
  usage_note = $q$기록 7건 가운데 4건은 엄마나 가족을, 3건은 배우의 모습과 노래를 두고 한 말이다. ‘동결건조 시키고 싶은’ 뒤에 비주얼, 가족, 언니들처럼 지금 그대로 남겨 두고 싶은 대상을 붙인다. 7건 가운데 5건이 유튜브 영상 제목으로, 노래 모음 2건, 가족 브이로그 2건, 개인 영상 1건이다.$q$,
  caution = $q$광주일보에 실린 한 어머니는 딸이 가족 대화방에 보낸 이미지를 보고 뜻을 몰라 바로 답하지 못했다. 처음 보낼 때는 ‘오래 이대로 있어 달라’는 말을 함께 적는 편이 낫다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "동결건조 시키고 싶은 비주얼", "place": "TV리포트 사진 기사 제목", "situation": "레드카펫에 선 배우의 모습을 남기고 싶다는 칭찬", "source_url": "https://v.daum.net/v/20251231190149895", "observed_on": "2025-12-31"}, {"text": "딸은 나를 동결건조하겠다는데", "place": "오마이뉴스 시민기자 글", "situation": "딸의 말을 떠올리며 자기 엄마의 모습을 돌아봄", "source_url": "https://v.daum.net/v/20260305171726106", "observed_on": "2026-03-05"}, {"text": "동결건조 시키고 싶은 2~3세대 언니들 플리", "place": "유튜브 노래 모음 영상 제목", "situation": "그 시절 케이팝 여성 가수들의 노래를 간직하고 싶다", "source_url": "https://www.youtube.com/watch?v=zJBxxZmEIZE", "observed_on": "2026-06-27"}, {"text": "동결건조하고 싶은 여름 리메이크 명곡", "place": "KBS CoolFM 유튜브 플레이리스트 제목", "situation": "두고두고 듣고 싶은 여름 노래 소개", "source_url": "https://www.youtube.com/watch?v=xxj5txkkCUo", "observed_on": "2026-07-21"}, {"text": "엄마를 동결건조 하고싶다", "place": "유튜브 개인 브이로그 제목", "situation": "집안 여자들끼리 간 부산 여행 영상", "source_url": "https://www.youtube.com/watch?v=O0P_vy1bCyY", "observed_on": "2026-09-04"}, {"text": "동결건조 시키고 싶은 가족", "place": "유튜브 개인 브이로그 제목", "situation": "평범한 가족의 일상을 남기고 싶다", "source_url": "https://www.youtube.com/watch?v=oiUCCRR7_Qo", "observed_on": "2026-10-08"}, {"text": "엄마 동결건조 시키고 싶은 36살", "place": "유튜브 개인 영상 제목", "situation": "36살 자녀가 엄마를 두고 붙인 제목", "source_url": "https://www.youtube.com/watch?v=NsSBIdRT-lY", "observed_on": "2026-10-24"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = '68jvjktr';

update public.memes set
  summary = $q$2007년 원더걸스 ‘Tell Me’의 춤을 경찰과 수능 응원단까지 따라 춘 유행$q$,
  description = $q$원더걸스 ‘Tell Me(텔 미)’의 춤을 누구나 따라 추고 영상으로 찍어 올린 현상이다. 박진영이 곡과 안무를 만들었고, 미국 가수 스테이시 큐의 ‘Two of Hearts’를 샘플링했다. 당시 스타뉴스는 ‘테테테테 텔미’ 후렴과 ‘팔찌춤’, ‘찌르기춤’이 숱한 UCC를 낳았다고 전했다. 2024년 이후 기록에서도 올스타전, 송년행사, 야간 파티의 흥을 돋우는 춤으로 나온다.$q$,
  origin = $q$원더걸스 정규 1집 ‘The Wonder Years’는 2007년 9월 13일 나왔고 타이틀곡이 ‘Tell Me’였다. 10월 28일 SBS ‘인기가요’에서 처음 1위를 했고 11월 11일에도 1위를 했다.

춤이 퍼진 계기로 스포츠월드(세계일보)는 방송 무대보다 박진영의 영상을 꼽았다. 2007년 12월 9일 기사에 따르면 박진영은 그해 가을 미국에서 안무를 가르치는 동영상을 찍어 보냈고, 이 영상은 조회수 백만 건을 넘겼다. 음악 프로그램은 시청률이 낮고 화면이 얼굴 중심이라, 춤만 보여 준 영상이 나온 뒤에야 따라 추는 붐이 일었다는 설명이다.

수능일인 11월 15일 고사장 앞에서는 고교생 응원단과 대학생 선배들이 ‘텔미’ 가사를 바꿔 부르고 춤을 추며 수험생을 응원했다. 경기지방경찰청 기동 10중대는 대원들이 올린 춤 영상으로 ‘텔미 중대’라는 이름을 얻고 방송에도 나갔다. 대선 후보 진영도 로고송으로 쓰려 했다. 일간스포츠는 사용료가 3억 원까지 치솟았다는 뒷얘기를 전하며, JYP가 특정 후보만을 위해 쓰이는 것은 바람직하지 않다고 보고 허락하지 않았다고 보도했다.$q$,
  usage_note = $q$확인한 기록에서는 주로 여럿이 모인 자리에서 흥을 내는 춤으로 나온다. 기록 6건 가운데 5건은 수능 응원, 대선 후보 홍보 영상, 농구 올스타전, 시청 송년행사, 민속촌 야간 파티에서 실제로 춘 것이고, 1건은 이 춤으로 이름난 경찰 부대를 부르는 말이다.$q$,
  caution = $q$2007년에도 선거 로고송 사용은 허락되지 않았다고 보도됐다. 홍보나 선거에 음원을 쓰려면 권리자 허락이 필요하다. 당시 일반인이 찍힌 춤 영상을 다시 올릴 때는 초상권을 살핀다.$q$,
  usage_context = $q${"sns": "green", "work": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "텔미 수능만점이라고 수능대박이라고", "place": "스포츠칸 수능 응원 기사", "situation": "대학생들이 고사장을 찾아 개사곡과 춤으로 수험생 후배를 응원함", "source_url": "http://v.daum.net/v/20071115215212227", "observed_on": "2007-11-15"}, {"text": "유행가 '텔미'에 맞춰 춤도 춥니다", "place": "대선 후보 UCC 방송 기사", "situation": "대선 후보가 홍보 영상(UCC)에서 ‘텔미’에 맞춰 춤을 춤", "source_url": "http://v.daum.net/v/20071209033740535", "observed_on": "2007-12-09"}, {"text": "텔미(tell me) 기동 10중대", "place": "뉴시스 인터뷰 기사", "situation": "춤 영상으로 알려진 경찰 부대를 부르는 이름", "source_url": "http://v.daum.net/v/20071210194306761", "observed_on": "2007-12-10"}, {"text": "원더걸스 텔미에 맞춰 춤을 추며", "place": "여자프로농구 올스타전 기사", "situation": "선수가 첫 올스타전 출전을 춤으로 자축함", "source_url": "http://v.daum.net/v/20241222160907489", "observed_on": "2024-12-22"}, {"text": "텔미 춤부터 발라드까지", "place": "인천일보 현장 기사 제목", "situation": "시청 직원들이 송년행사 장기 자랑에서 춤을 춤", "source_url": "http://v.daum.net/v/20251222182602110", "observed_on": "2025-12-22"}, {"text": "귀신들이 텔미 춤을 추는 모습", "place": "뉴시스 민속촌 체험 기사 사진 설명", "situation": "귀신 분장 출연자와 관람객의 야간 파티", "source_url": "http://v.daum.net/v/20260808080335052", "observed_on": "2026-08-08"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2007,
  source_work_year = 2007,
  meme_first_seen_year = 2007,
  korea_viral_year = 2007,
  content_reviewed_at = now()
where short_id = '6jh86zgk';

update public.memes set
  summary = $q$존박이 맥도날드 매장에서 랩으로 주문한 영상. 가게와 메뉴를 바꿔 부르는 패러디가 이어졌다$q$,
  description = $q$햄버거 주문이라는 평범한 말을 차분한 이미지의 가수 존박이 진지하게 랩으로 하는 데서 웃음이 난다. 한국경제는 일부러 우스꽝스럽게 하지 않고 진지하게 준비한 랩이 의외로 그럴듯한 점을 웃음의 이유로 꼽았다. 형식이 간단해서 가게 이름과 메뉴만 바꾸면 새 노래가 된다. 실제로 다른 매장, 지역 특산물, 지자체 홍보로 옮겨 간 영상들이 나왔다.$q$,
  origin = $q$2026년 10월 23일 유튜브 채널 '존이냐박이냐'에 '맥도날드에서 랩으로 주문하는 존박(with 로꼬)'이 올라왔다. 존박과 곽진언이 로꼬에게 랩을 배운 뒤 매장에서 주문하는 내용이다. 전날 나온 신메뉴 '빅아치'를 알리려고 맥도날드와 함께 만든 영상이며, 우연히 광고가 된 개인 영상이 아니다. 일부 기사는 공개일을 24일로 적었지만 영상의 게시일은 23일이다.

한 시청자가 이 랩을 CM송으로 쓰고 '존(John)맛 세트'를 내라는 댓글을 남겼다. 맥도날드는 10월 28일 인스타그램에 “샤라웃 투 존박. 주문하신 광고 나왔습니다”라고 올리며 광고를 공개하고, 빅아치와 코카콜라, 오레오 맥플러리를 묶은 '존박 세트'를 소개했다.

이후 영상 밖으로 번졌다. 11월 2일에는 원작자 동의 없이 '요요티나'라는 명의의 음원이 해외 플랫폼에 등록됐고, 소속사 뮤직팜은 11일 이를 알리며 대응하겠다고 했다. TJ노래방 채널에도 '맥도날드 랩' 반주가 올라왔다. 충주시와 포천시는 각각 랩 주문 형식을 빌려 지역 먹거리를 홍보했다.$q$,
  usage_note = $q$주문이나 부탁, 홍보 문구를 랩으로 바꿔 보이는 틀로 쓴다. 기록 5건 가운데 2건은 충주시와 포천시의 먹거리 홍보이고, 나머지는 힙합풍 커버, 노래방 반주, 가게를 스타벅스로 바꾼 패러디다. 말로만 주고받는 관용구로 쓴 기록은 찾지 못했다.$q$,
  caution = $q$원본은 맥도날드와 함께 만든 광고성 콘텐츠다. 랩 음원을 허락 없이 음원 플랫폼에 올리는 일은 소속사가 대응하겠다고 밝힌 사안이니, 패러디와 무단 유통은 구분해야 한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "[♬] 존박, 곽진언 - 맥도날드 주문 랩 90s 힙합 커버", "place": "유튜브 커버 영상 제목", "situation": "원곡을 90년대 힙합풍으로 다시 부름", "source_url": "https://www.youtube.com/watch?v=Til5BjMKsPg", "observed_on": "2026-11-01"}, {"text": "랩으로 주문하기", "place": "충주시 공식 유튜브 영상 제목", "situation": "로컬푸드 직매장 '충주씨샵'을 알림", "source_url": "https://www.youtube.com/watch?v=21Qy2mi8m8w", "observed_on": "2026-11-10"}, {"text": "[TJ노래방] 맥도날드 랩 - 존박,곽진언", "place": "TJ노래방 공식 유튜브 영상 제목", "situation": "노래방에서 따라 부를 반주로 내놓음", "source_url": "https://www.youtube.com/watch?v=09hj83k_p1c", "observed_on": "2026-11-12"}, {"text": "맥도날드 대표님, 포천시가 랩으로 제안 좀 하겠습니다", "place": "포천시청 유튜브 영상 제목", "situation": "지역 농특산물로 새 메뉴를 만들자고 홍보", "source_url": "https://www.youtube.com/watch?v=C0hEUy9yiG8", "observed_on": "2026-11-14"}, {"text": "스타벅스에서 랩으로 주문하기 (존박 맥날 랩 패러디)", "place": "유튜브 패러디 영상 제목", "situation": "가게를 바꿔 다시 만듦", "source_url": "https://www.youtube.com/watch?v=joTeMfii02I", "observed_on": "2026-11-14"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = '6mshw7z9';

update public.memes set
  summary = $q$추억이 없는 박명수를 위해 멤버들이 1980년대 초등학생이 된 무한도전 특집$q$,
  description = $q$친구와 놀아 본 추억이 없는 박명수를 위해 멤버들이 열두 살 아이가 되어 함께 노는 특집이다. 박명수는 딱지치기, 오징어, 다방구, 쌀보리처럼 어릴 때 즐기지 못한 놀이를 다시 경험했다. 특집 이름은 옛 놀이 유행을 설명하는 칼럼과 1980년대 골목을 재현한 팝업스토어에 다시 쓰였다.$q$,
  origin = $q$MBC ‘무한도전’이 2011년 12월 3일 1편을, 12월 10일 마지막 이야기를 내보냈다. 방송 전 서울신문은 지우개 따먹기, 생일 케이크 촛불 끄기, ‘무궁화꽃이 피었습니다’를 예고했고, 10일 편에는 정준하네 집과 ‘오징어 게임’이 예고됐다.

한 번으로 끝난 이름은 아니다. 2013년 4월에는 무대를 교실로 옮긴 ‘명수는 12살’이 다시 나왔고 김광규가 담임교사, 김유정이 전학생으로 출연했다. 4월 20일 방송의 전국 시청률은 닐슨코리아 기준 14.1%였다. 2012년 6월 MBC는 ‘무한걸스’가 7월 1일 여고생 판 ‘숙이는 열일곱’을 방송한다고 밝혔고, 2017년 ‘무한도전-레전드’는 ‘캐릭터 쇼’ 부문 1위로 이 특집을 꼽았다.

2026년 12월 4일부터 13일까지는 부산 신세계 센텀시티에서 ‘무한도전 명수는 12살’ 팝업스토어가 열렸다. 1980년대 골목과 문방구, 준하네 집을 재현한 행사였다.$q$,
  usage_note = $q$확인한 기록은 기사 3건이다. 여고생 판으로 바꾼 예능 특집 예고, 어른이 다시 옛 놀이를 즐기는 유행을 이 특집에 견준 칼럼, 특집 이름을 그대로 단 팝업스토어 소식이다. 개인이 커뮤니티에서 이 특집을 꺼낸 글은 찾지 못했다.$q$,
  caution = $q$2011년 편과 2013년 편은 내용이 다르다. 골목놀이는 2011년, 교실과 첫사랑 이야기는 2013년이다. 방송 콘셉트이므로 장면을 박명수의 실제 유년기 사실로 옮기지 않는 편이 좋다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "무한걸스 '숙이는 열일곱', '명수는 12살' 극찬세례 이어갈까", "place": "뉴스엔 방송 기사 제목", "situation": "여고생 판 패러디 특집을 예고", "source_url": "http://v.daum.net/v/20120626173129964", "observed_on": "2012-06-26"}, {"text": "‘명수는 12살’ 특집을 보면서 추억에 잠겼다면", "place": "주간동아 칼럼", "situation": "이제는 옛 놀이를 직접 즐긴다는 유행 설명", "source_url": "http://v.daum.net/v/20261116070322538", "observed_on": "2026-11-16"}, {"text": "'무한도전', 내달 '명수는 12살' 팝업 부산서 개최", "place": "bnt뉴스 기사 제목", "situation": "특집 이름을 그대로 단 팝업스토어를 알림", "source_url": "http://v.daum.net/v/20261127095322330", "observed_on": "2026-11-27"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2011,
  source_work_year = 2011,
  meme_first_seen_year = 2011,
  korea_viral_year = 2011,
  content_reviewed_at = now()
where short_id = '6umhkq5y';

update public.memes set
  summary = $q$HoneyWorks 노래 ‘可愛くてごめん’에 맞춰 손키스와 사과 동작을 하는 일본발 챌린지$q$,
  description = $q$제목은 ‘귀여워서 미안해’지만 사과하는 노래가 아니다. 노래의 주인공은 애니메이션 ‘ヒロインたるもの！’에 나오는 ‘츄땅’으로, 좋아하는 아이돌을 응원하는 데 열심이고 남의 평가에 신경 쓰지 않는 여고생이다. ‘미안’은 내가 좋아하는 나를 당당히 내세우는 말에 가깝다. 챌린지는 가사에 맞춰 손키스를 날리고, 사과하고, 볼에 손을 대는 동작으로 한다. 리얼사운드에 따르면 츄땅은 원작에서 가장 큰 사건의 배후에 가까운 인물이라, 본래 인상이 좋다고 하기 어려운 캐릭터였다.$q$,
  origin = $q$HoneyWorks의 ‘고백실행위원회’ 시리즈 캐릭터 노래다. 가수 카피가 부른 판은 동인 CD에 실렸다. 2022년 11월 18일에는 유튜브에 세 판이 같은 시각에 올라왔다. 성우 하야미 사오리가 츄땅으로 부른 공식 MV, 카피 판, 아이돌 그룹 다카네노 나데시코의 공식 커버다. 다만 오리콘은 이 곡이 그해 10월 이미 유튜브 차트 100위 안에 들었다고 적어, 이날 처음 공개된 노래는 아니다.

틱톡의 춤 영상이 인기를 끌었고, 2023년 1월 13~19일 오리콘 유튜브 차트에서는 13주 만에 1위에 올랐다. 작곡가 shito는 2023년 3월 인터뷰에서 틱톡에서 유행하는 음악의 요소를 노리고 넣은 부분도 있다고 밝혔다.

한국에서 확인한 가장 이른 기록은 2022년 12월 24일 최예나·히토미·안유진이 함께 춘 영상이다. 2023년 2월 마케팅 매체 오픈애즈는 틱톡 해시태그 조회수가 1억 920만 회라고 적었다. 2023년 3월 31일에는 방탄소년단 지민이 KBS ‘뮤직뱅크’에서 이 챌린지를 해 보였다고 영어 매체 코리아부(Koreaboo)가 전했다.$q$,
  usage_note = $q$주로 춤 챌린지 이름으로 쓴다. 기록 6건 가운데 5건은 아이돌·방송·유튜브 채널의 춤 영상과 그 소개로, ‘미안해 아니고 미칠’처럼 제목을 바꾸거나 벌칙으로 추기도 했다. 1건은 직장인 게시판에서 노래 없이 문장만 제목으로 쓴 글로, 댓글은 시추(강아지)가 귀엽다고 받는다.$q$,
  caution = $q$‘귀여워서 미안’을 진짜 사과가 필요한 자리에 쓰면 잘못을 가볍게 넘기는 말로 들린다. 원곡과 커버, 개인이 올린 춤 영상은 저작권자가 서로 다르니 영상을 가져다 쓸 때 구분한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "예나x토미x유진 귀여워서 미안해", "place": "유튜브 쇼츠 제목", "situation": "아이돌 세 사람이 함께 춤을 춤", "source_url": "https://www.youtube.com/watch?v=ABbF4W2y7Hc", "observed_on": "2022-12-24"}, {"text": "형원 귀여워서 미안해 챌린지 full ver.", "place": "유튜브 영상 제목", "situation": "라디오 방송에서 한 챌린지 전체를 올림", "source_url": "https://www.youtube.com/watch?v=ICoYHm9m3wo", "observed_on": "2023-01-11"}, {"text": "예나가 너무 귀여워서 미안해..🫶🏻", "place": "오픈애즈가 옮긴 아이돌 틱톡 글", "situation": "자기 이름을 넣어 챌린지 영상을 소개함", "source_url": "https://www.openads.co.kr/content/contentDetail?contsId=10179", "observed_on": "2023-02-22"}, {"text": "귀여워서 미안해 아니고 귀여워서 미칠 챌린지", "place": "‘THE 윌벤쇼’ 유튜브 제목", "situation": "제목을 비틀어 출연자의 귀여움을 내세움", "source_url": "https://www.youtube.com/watch?v=0zGhsG8g4sI", "observed_on": "2023-03-17"}, {"text": "너무 귀여워서 미안해", "place": "블라인드 게시판 글 제목", "situation": "“이렇게 태어난걸 어떡해”라고만 적은 글에 시추가 귀엽다는 댓글이 달림", "source_url": "https://www.teamblind.com/kr/post/%EB%84%88%EB%AC%B4-%EA%B7%80%EC%97%AC%EC%9B%8C%EC%84%9C-%EB%AF%B8%EC%95%88%ED%95%B4-FfHNWTNy", "observed_on": "2023-08-13"}, {"text": "귀여워서 미안해 챌린지 풀버전", "place": "‘솔라시도’ 유튜브 쇼츠 제목", "situation": "벌칙으로 챌린지를 춤", "source_url": "https://www.youtube.com/shorts/IEZbJ6bGmBY", "observed_on": "2023-09-01"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2022,
  source_work_year = 2022,
  meme_first_seen_year = 2022,
  korea_viral_year = 2022,
  content_reviewed_at = now()
where short_id = '793w6xjv';

update public.memes set
  summary = $q$줄 서서 사는 과일 찹쌀떡 가게 이름. 집에서 따라 만든 것은 '짭정선'이라 부른다$q$,
  description = $q$한정선(韓貞仙)은 팥 대신 과일이나 요거트를 넣은 찹쌀떡 브랜드다. 2026년 가을 매장 앞 긴 대기 줄로 기사에 오르내렸다. 재미있는 대목은 이름의 변형이다. 줄이 길고 값이 비싸 집에서 비슷하게 만든 것을 '짭정선'이라 부르고, 유튜브 영상 제목에는 '집정선'과 '홈정선'도 나왔다. 첫 글자를 '짭'(가짜)이나 '집', '홈'으로 바꿔도 원래 가게를 알아듣는다는 점을 이용한 말이다.$q$,
  origin = $q$MTN 머니투데이방송은 2026년 10월 2일 한정선이 2023년 서울 성수본점으로 시작했다고 전했다. 이름을 이렇게 지은 까닭은 확인하지 못했다. 2026년 9월 3일에는 GS25 협업 요거트 찹쌀떡이 나왔고, 9월 15일 오후 신세계백화점 강남점 매장 앞에는 50여 명이 줄을 섰다. 머니투데이는 먹고 남은 포장 종이를 5만 원에 판다는 중고거래 글이 논란이 됐다고도 전했다.

10월에는 따라 만들기가 눈에 띄었다. 10월 15일 이코노미스트 기사에서 한 손님은 비싸고 대기가 길어 집에서 라이스페이퍼로 '짭정선'을 만들어 먹기도 한다고 말했다. 같은 날 서울경제는 코미디언 김지민이 줄이 길어 '짭정선'을 직접 만들었다고 올린 글을 전했다. 10월 23일에는 '집정선', 12월 1일에는 '홈정선'이라는 말을 쓴 유튜브 영상이 올라왔다.

11월 11일 한국경제는 두쫀쿠, 말랑이·왁뿌볼에 이은 떡 디저트 웨이팅의 예로 한정선을 들었다.$q$,
  usage_note = $q$첫 글자를 바꾸면 집에서 따라 만든 것을 가리킨다. 기록 5건 가운데 4건이 그런 경우로, '짭정선'이 2건이고 '집정선'과 '홈정선'이 1건씩이다. 나머지 1건은 가게 이름을 그대로 써서, 디저트 유행이 너무 빨리 바뀐다고 말한 기사 제목이다.$q$,
  caution = $q$실제 상호이므로 '짭정선'을 상품명으로 내걸지 않는 편이 안전하다. 2026년 10월 30일에는 GS25에서 팔린 '한정선 피스타치오 찹쌀떡' 중 10월 23일 제조분이 대장균군 기준 부적합으로 회수 대상이 됐다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "짭정선 직접 만들어봤어요. 한정선 줄이 너무 길어서", "place": "서울경제가 전한 연예인의 소셜미디어 글", "situation": "줄 대신 집에서 만들었다고 알림", "source_url": "https://m.sedaily.com/article/20101950", "observed_on": "2026-10-15"}, {"text": "‘짭정선’(가짜 한정선)을 만들어 먹기도 한다", "place": "이코노미스트 기사 속 손님의 말", "situation": "비싸고 대기가 길어 생긴 대안을 설명", "source_url": "https://economist.co.kr/article/view/ecn202610150011", "observed_on": "2026-10-15"}, {"text": "집정선 이 영상으로 종결!", "place": "유튜브 쇼츠 제목", "situation": "집에서 만드는 법을 소개", "source_url": "https://www.youtube.com/shorts/mc1QVcVAsTo", "observed_on": "2026-10-23"}, {"text": "한정선이 너무 맛있어서 홈정선 만들기", "place": "유튜브 영상 제목", "situation": "집에서 따라 만든 과정을 보여 줌", "source_url": "https://www.youtube.com/watch?v=n0uyp0vG1wQ", "observed_on": "2026-12-01"}, {"text": "\"한정선도 못 먹어봤는데\" 대세는 머랭롤?", "place": "머니투데이 기사 제목", "situation": "디저트 유행이 빨리 바뀐다는 말", "source_url": "https://www.mt.co.kr/society/2026/12/23/2026122216563941666", "observed_on": "2026-12-23"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2023,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = '7hgpw8mh';

update public.memes set
  summary = $q$AI 보컬을 쓴 머무르의 노래 제목으로, ‘어른’ 자리를 바꿔 지금 처지를 묻는 말이 됐다$q$,
  description = $q$어릴 때 상상한 어른과 지금의 나 사이를 묻는 말이다. 원래는 2026년 6월 나온 록 발라드풍 노래의 제목이다. 질문이 짧고 대답을 비워 둬서 ‘네니오’처럼 받아칠 수 있고, ‘어른’을 다른 낱말로 갈아 끼우면 풍자가 된다. 증권사는 주식 평균 매수가를 뜻하는 ‘평단’을 넣었고, 칼럼은 ‘코스피’를 넣었다. ‘평단’ 패러디에는 손실을 본 투자자의 어려움을 가볍게 다뤘다는 반응도 나왔다.$q$,
  origin = $q$머무르는 작곡가 두 사람의 팀 글로리웨이브가 이끄는 음악 프로젝트다. 가사는 사람이 쓰고 멜로디와 보컬은 생성형 AI 수노(Suno)로 만들었다. 노래 영상은 2026년 6월 23일 유튜브에 올랐고, 9월부터 입소문을 타 11월 13일 오후 5시 기준 멜론 톱100 1위에 올랐다.

11월 29일에는 SBS ‘인기가요’ 1위를 음원 성적만으로 차지해 AI 음악 논쟁이 커졌다. 12월 10일 나온 한 합작 앨범에 피처링으로 참여한 래퍼 저스디스는 ‘AI로 1등 하면 꿈꾸던 어른이겠냐’라고 랩을 했고, MHN스포츠는 머무르의 1위를 겨냥한 가사라고 전했다.

그사이 제목은 노래 밖으로 나갔다. 11월 말에는 경제 칼럼과 연예인 SNS에, 12월에는 증권사 홍보물과 밀양시 공무원 퇴임식 주제에 쓰였다.

저작권 상황도 바뀌었다. 머무르는 이 곡의 저작권료를 받지 못했는데, 한국음악저작권협회는 12월 22일 사람이 창작에 실질적으로 기여한 부분만 등록을 허용하기로 의결했다. 새 기준은 2027년 1월 4일부터 시행된다.$q$,
  usage_note = $q$제목을 그대로 던지거나 ‘어른’ 자리를 바꿔 지금 처지를 되묻는 말로 쓴다. 기록 7건은 그대로 던진 것이 2건, 낱말을 바꾼 것이 3건, 질문에 답하거나 받아친 것이 2건이다. 쓰는 곳은 연예인의 근황 글부터 경제 칼럼, 기업 홍보, 관공서 행사까지 넓다.$q$,
  caution = $q$LS증권이 ‘평단’을 넣은 게시물은 증시 하락 속에서 부적절하다는 투자자 반발을 샀다. 상대가 잃은 것이 있을 때는 조롱으로 들린다. AI 보컬 곡이므로 사람 가수의 노래처럼 소개하지 않는다.$q$,
  usage_context = $q${"sns": "green", "work": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "꿈꾸던 코스피가 되었나요", "place": "이투데이 칼럼 제목", "situation": "AI 반도체 호황 속 증시를 돌아봄", "source_url": "http://v.daum.net/v/20261127050103703", "observed_on": "2026-11-27"}, {"text": "#꿈꾸던어른이되었나요", "place": "가수 출신 방송인의 인스타그램(MK스포츠 보도)", "situation": "노을 그림에 해시태그 하나로 근황을 남김", "source_url": "http://v.daum.net/v/20261129093601640", "observed_on": "2026-11-29"}, {"text": "AI가 꿈꾸던 세상이 되었나요?", "place": "아이즈 칼럼 제목", "situation": "AI 시대를 되묻는 말로 바꿈", "source_url": "http://v.daum.net/v/20261202100204502", "observed_on": "2026-12-02"}, {"text": "꿈꾸던 어른? 네니오", "place": "배우 고아성 SNS(뉴스1 보도)", "situation": "질문을 스스로 받아 ‘네니오’라고 답함", "source_url": "http://v.daum.net/v/20261202172408512", "observed_on": "2026-12-02"}, {"text": "꿈꾸던 평단이 되었나요?", "place": "LS증권 인스타그램(문화일보 보도)", "situation": "주식 매수 평균가를 빗댄 패러디", "source_url": "http://v.daum.net/v/20261209103633041", "observed_on": "2026-12-09"}, {"text": "AI로 1등 하면 꿈꾸던 어른이겠냐", "place": "저스디스 랩 가사(MHN 보도)", "situation": "AI 곡의 1위를 비꼼", "source_url": "http://v.daum.net/v/20261211161503678", "observed_on": "2026-12-11"}, {"text": "‘꿈꾸던 어른이 되었나요?’ 밀양시 하반기 ‘졸업식’", "place": "부산일보 기사 제목", "situation": "퇴임식 주제로 내걺", "source_url": "http://v.daum.net/v/20261224151710134", "observed_on": "2026-12-24"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = '825zwnk4';

update public.memes set
  summary = $q$말실수로 호랑이를 부른 판소리 대목이 춤 홍보영상을 타고 패러디 틀이 됐다$q$,
  description = $q$노래의 내용부터 말실수 소동이다. 수궁가에서 별주부가 토끼를 '토생원'이라 부르려다 턱에 힘이 빠져 '호생원'이라 하는 바람에 호랑이가 내려온다. 이날치는 이 대목을 베이스와 드럼 위에 얹었고, 앰비규어스댄스컴퍼니의 춤이 붙었다. 이후 사람들은 춤을 따라 추거나, 제 고장과 직장을 배경으로 영상을 다시 찍었다. 한국지역난방공사의 패러디는 '한난이 내려온다'라는 제목으로 소개됐다.$q$,
  origin = $q$출발은 관광 홍보영상보다 앞선다. 2019년 9월 네이버 온스테이지에 이날치와 앰비규어스댄스컴퍼니의 '범 내려온다' 라이브 영상이 올라왔다. 2020년 5월 29일 1집 '수궁가'가 타이틀곡으로 이 노래를 실을 무렵 영상 조회수는 130만을 넘었다. 이 영상 댓글에는 "범이 너무 많이 내려왔네요" 같은 말장난이 달렸다.

2020년 7월 30일(한국 시간) 한국관광공사가 서울 편 'Feel the Rhythm of Korea'를 공개하면서 춤이 널리 퍼졌다. 10월에는 대전 동구 공무원들의 패러디가 올라왔고, 12월 문화체육관광부는 해외 젊은 세대가 이 춤을 따라 한다는 제목의 보도자료를 냈다.

2021년에는 도쿄올림픽 한국 선수촌 현수막 문구가 됐다. 함평군청 직원들과 국립국악고 무용반 학생들도 패러디 영상을 만들었다. 2022년 1월에는 한국지역난방공사의 패러디 홍보 영상이 '한난이 내려온다'라는 제목으로 기사에 실렸다. 이 영상들은 '패러디'로 소개됐고, '챌린지'라는 이름을 처음 붙인 곳은 확인하지 못했다.$q$,
  usage_note = $q$기록 6건 가운데 4건은 대전 동구, 함평군, 국립국악고, 한국지역난방공사가 패러디 영상을 새로 찍은 것이다. 나머지는 온스테이지 영상 댓글의 말장난과 도쿄올림픽 선수촌의 응원 현수막이다.$q$,
  caution = $q$조회수를 인기의 증거로만 말하면 곤란하다. 2021년 10월 정청래 의원은 광고로 재생된 횟수도 유튜브 조회수에 들어가 실제 시청인지 확인할 수 없다고 지적했다. 2021년 올림픽 현수막은 일본 누리꾼의 '반일' 시비를 부르기도 했다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "범 가죽 싸게 팝니다, 범이 너무 많이 내려왔네요", "place": "정책브리핑 칼럼이 옮긴 온스테이지 영상 댓글", "situation": "반복되는 가사를 두고 한 말장난", "source_url": "https://www.korea.kr/news/policyNewsView.do?newsId=148879225", "observed_on": "2020-10-29"}, {"text": "대전 동구 범 내려온다 패러디", "place": "유튜브 영상 제목", "situation": "공무원들이 동구 8경을 배경으로 다시 찍음", "source_url": "https://www.youtube.com/watch?v=AWLJnvABtVg", "observed_on": "2020-10-28"}, {"text": "'범 내려온다' 현수막이 새롭게 게시", "place": "YTN 기사", "situation": "도쿄올림픽 선수촌의 선수단 응원", "source_url": "https://www.ytn.co.kr/_ln/0134_202107201117015350", "observed_on": "2021-07-20"}, {"text": "끝! 끝! 끝판왕 범 내려온다. 함평", "place": "헤럴드경제가 전한 군청 패러디 영상 제목", "situation": "함평 관광 명소 홍보", "source_url": "https://mbiz.heraldcorp.com/article/2667398", "observed_on": "2021-08-09"}, {"text": "범 내려온다 X 국립국악고등학교(패러디)", "place": "유튜브 영상 제목", "situation": "무용반 학생들의 패러디", "source_url": "https://www.youtube.com/watch?v=iWw6DJ9VIP0", "observed_on": "2021-11-03"}, {"text": "한난이 내려온다", "place": "이데일리 기사 제목", "situation": "한국지역난방공사의 패러디 홍보를 소개", "source_url": "https://edaily.co.kr/News/Read?mediaCodeNo=257&newsId=01239846632199360", "observed_on": "2022-01-19"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2020,
  source_work_year = 2019,
  meme_first_seen_year = 2020,
  korea_viral_year = 2020,
  content_reviewed_at = now()
where short_id = '8kdqbymh';

update public.memes set
  summary = $q$2015년 위아더나잇의 노래에 ‘헌터X헌터’ 캐릭터 곤의 춤을 얹어 2024년 여름에 퍼진 챌린지$q$,
  description = $q$위아더나잇의 ‘티라미수 케익’ 후렴에 맞춰 두 팔을 머리 위로 올려 동그라미를 만들었다가 내리고 다리를 가볍게 흔드는 춤이다. 노래와 춤, 캐릭터는 저마다 나온 곳이 다르다. 되풀이되는 ‘티라미수 케익’은 ‘T라 미숙해’로도 들려, MBTI의 T에 빗댄 말장난이 함께 퍼졌다. 원곡을 만든 밴드 멤버는 곡을 쓸 당시 티라미수 케이크를 먹어 본 적이 없었다고 말했다.$q$,
  origin = $q$노래는 위아더나잇이 2015년 10월에 낸 곡이다. 일간스포츠에 따르면 춤은 젓가락 형제가 2014년에 낸 ‘Little Apple’ 안무에서 왔고, 3D 캐릭터 조작 프로그램 MMD에서 ‘헌터X헌터’의 곤이 여러 노래에 맞춰 추는 ‘Gon Dancing’으로 먼저 유행했다. 위픽레터는 2024년 5월 틱톡에 곤이 이 곡에 맞춰 춤추는 영상이 올라온 뒤 따라 추기가 퍼졌다고 적었다. 두 가지를 처음 합친 게시물은 확인하지 못했다.

7월에는 스브스뉴스가 원곡자를 찾아갔다. 밴드는 2022년 앨범을 끝으로 활동을 쉬며 다른 일을 하다가 곡이 터진 것을 알았다고 했다. 2018년 드라마 ‘투 제니’에서 이 노래를 불렀던 배우 김성철도 다시 불려 나와, 8월 16일 파리바게뜨의 티라미수 모델로 발탁됐다. 8월 21일 틱톡은 이 곡을 그해 한국 여름 노래 1위로 발표했고, 사용한 영상은 100만 개가 넘었다.$q$,
  usage_note = $q$짧은 춤을 따라 추는 영상의 제목과 배경 음악으로 쓰고, ‘T라 미숙해’라는 발음 말장난도 따라붙는다. 기록 3건(2024년 7~8월)은 모두 배우 김성철과 관련된 것으로, 챌린지 영상, 새로 부른 노래, 파리바게뜨 제품 모델 소식이다.$q$,
  caution = $q$원곡 발매를 2015년 4월로 적은 뉴시스 기사도 있지만 밴드의 공식 뮤직비디오 설명은 10월 15일이다. 원곡은 김성철이 아니라 위아더나잇의 곡이다. ‘T라 미숙해’는 상대를 미숙하다고 놀리는 소리로 들릴 수 있어 친한 사이에서 쓰는 편이 낫다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "티라미수 케익 밈 본인 등판 #김성철 의 챌린지를 공개합니다", "place": "싱글즈 유튜브 영상 제목", "situation": "김성철이 직접 챌린지를 하는 영상을 알림", "source_url": "https://www.youtube.com/watch?v=QdRCMFCzFYM", "observed_on": "2024-07-11"}, {"text": "김성철 - 티라미수 케익 2024 ver. 공개", "place": "에스콰이어 코리아 영상 기사 제목", "situation": "챌린지로 다시 뜬 노래를 배우가 새로 부름", "source_url": "https://www.esquirekorea.co.kr/article/1867709", "observed_on": "2024-07-13"}, {"text": "'티라미수 케익' 챌린지로 빵 뜬 김성철, 진짜 파리바게뜨 티라미수 케이크 모델 됐다", "place": "인사이트 기업 기사 제목", "situation": "유행을 제품 광고 모델 발탁으로 연결", "source_url": "https://www.insight.co.kr/news/476581", "observed_on": "2024-08-16"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2024,
  source_work_year = 2015,
  meme_first_seen_year = 2024,
  korea_viral_year = 2024,
  content_reviewed_at = now()
where short_id = 'a8txvsut';

update public.memes set
  summary = $q$뉴진스 'Hype Boy' 춤 챌린지와, 엉뚱한 물음에 "뉴진스의 하입보이요"라고 답하는 밈$q$,
  description = $q$웃음은 동문서답에서 난다. 길이나 행선지를 물었는데 상대는 지금 듣는 노래를 묻는 줄 아는 것처럼 “뉴진스의 하입보이요”라고 답하고, 곧바로 'Hype Boy' 춤을 추며 지나간다. 길거리에서 시민에게 무슨 노래를 듣는지 묻는 영상이 흔해진 데서 나온 비틀기다.$q$,
  origin = $q$'Hype Boy'는 2022년 8월 공개된 뉴진스의 데뷔곡 가운데 하나다. 같은 달 24일 댄서들이 올린 챌린지 영상이 안무를 희화화했다는 비판을 받아 삭제되고 사과가 이어졌다.

대답형 밈은 그 뒤에 퍼졌다. 2023년 1월 26일 뉴스레터 '트렌드 어 워드'는 홍대 가는 길을 물었더니 “뉴진스의 하입보이요”라고 답하고 춤을 춘 영상을 시작으로 꼽았다. 태릉입구에서 찍은 것으로 보이는 영상이 크게 퍼뜨렸지만 더 먼저 올린 계정이 있었던 것으로 추측된다고 적어, 첫 영상은 확정되지 않는다. 1월 30일 경향신문은 ‘지금 무슨 노래를 듣고 있느냐’고 묻는 콘텐츠에서 파생된 밈이라고 설명했다.

2023년 2월에는 오세훈 서울시장이 “시장님, 지금 어디 가세요?”라는 물음에 같은 답을 하는 영상을 올렸다. 9월 홍익대 축제의 뉴진스 무대에서도 이 밈이 호응 유도에 쓰였고, 10월 시상식 레드카펫에서는 멤버들이 직접 따라 했다.$q$,
  usage_note = $q$질문과 상관없이 “뉴진스의 하입보이요”라고 답하는 말이다. 기록 5건은 모두 2023년 것으로, 예능 클립, 애니메이션 패러디, 서울시장의 홍보 영상, 뉴진스의 홍익대 축제 무대, 시상식 레드카펫에서 멤버들이 직접 한 재연이다.$q$,
  caution = $q$2022년 8월에는 안무를 우스꽝스럽게 춘 챌린지가 희화화 비판을 받았다. 춤을 비틀 때는 곡이나 사람을 깎아내리는 쪽으로 가지 않게 한다. 확인한 기록은 2023년에 몰려 있어 지금 쓰면 지난 유행으로 들릴 수 있다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "홍대 가려면... 뉴진스의 하입보이요💃", "place": "JTBC 「아는 형님」 유튜브 클립 제목", "situation": "길을 묻자 엉뚱하게 답하고 춤을 춤", "source_url": "https://www.youtube.com/watch?v=OKjvdwUa1P0", "observed_on": "2023-01-28"}, {"text": "뉴진스의 하입보이요", "place": "유튜브 패러디 영상 제목", "situation": "막대 인간 애니메이션으로 밈을 비틂", "source_url": "https://www.youtube.com/watch?v=yU6ebBZCvDc", "observed_on": "2023-02-13"}, {"text": "뉴진스의 하입보이(Hype boy)요.", "place": "서울시장의 홍보 영상을 전한 아시아경제 기사", "situation": "서울시장이 어디 가느냐는 물음에 답하는 홍보 영상", "source_url": "https://v.daum.net/v/4SCJkN0gtb", "observed_on": "2023-02-17"}, {"text": "뉴진스의 하입보이요 밈 호응유도", "place": "홍익대 축제 직캠 영상 제목", "situation": "뉴진스의 축제 무대에서 관객 반응을 끌어냄", "source_url": "https://www.youtube.com/watch?v=UG9H-7rhgyk", "observed_on": "2023-09-15"}, {"text": "뉴진스 하입보이요~", "place": "iMBC 연예 사진 기사", "situation": "레드카펫에서 멤버들이 밈을 무반주로 재연", "source_url": "https://enews.imbc.com/News/ViewAmp/396942", "observed_on": "2023-10-11"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2022,
  source_work_year = 2022,
  korea_viral_year = 2023,
  content_reviewed_at = now()
where short_id = 'a9zmnefq';

update public.memes set
  summary = $q$2000년 드라마 「가을동화」에서 원빈이 맡은 태석이 사랑을 돈으로 사겠다며 던진 말$q$,
  description = $q$사랑을 돈으로 사겠다며 값을 부르라고 몰아붙이는 말이다. 극에서는 은서의 마음을 얻지 못한 태석이 내뱉는다. 지금은 이 대사를 그대로 패러디하거나, 무언가의 값을 묻는 제목에 재벌 2세의 말투를 얹는 식으로 쓴다. 확인한 기록에서는 돈을 주고 빌리는 부모·애인 역할이나 한 나라의 물가에 값을 물었다.$q$,
  origin = $q$KBS2 드라마 「가을동화」는 2000년 9월 18일부터 11월 7일까지 16부작으로 방송했다. 원빈이 연기한 한태석이 송혜교가 연기한 은서에게 “사랑? 웃기지 마. 이젠 돈으로 사겠어”라고 말한 뒤 값을 묻는다. KBS 공식 클립은 이 장면을 12회로 표시한다.

명대사로 꼽히는 대목인데도 옮겨 적은 말은 제각각이다. KBS 클립 제목과 더팩트는 “얼마면 돼”, 텐아시아는 “얼마면 되니?”, 보그 코리아는 “얼마면 되는데?”로 적었다. SBS 취재파일은 “얼마면 될까? 얼마면 되겠냐?”, 디지틀조선일보도 비슷하게 “얼마면 될까? 얼마면 되겠냐!”라고 옮겼다. 어느 표기가 방송 대사 그대로인지는 확인하지 못했다.

2015년에는 「가을동화」의 주연이던 송승헌이 중국 영화 「제3의 사랑」 예고편에서 상대 배우에게 비슷한 대사를 해 패러디로 소개됐다. 2024년에는 홍석천이 동명이인인 라이즈 원빈에게 이 대사를 건넸는데, 2002년생인 원빈은 알아듣지 못했다.$q$,
  usage_note = $q$기록 5건 가운데 2건은 배우와 작품을 떠올리게 하는 패러디이고, 1건은 재벌 2세 배역을 알리는 데 썼다. 나머지 2건은 역할 대행 서비스와 호주 물가를 다룬 글의 제목으로, 돈을 내고 무엇을 사는 이야기에 대사를 빌렸다.$q$,
  caution = $q$드라마를 모르는 상대에게는 돈으로 누르는 말로만 들릴 수 있다. 2024년 기록에서도 2002년생 가수는 이 대사를 알아듣지 못했다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "\"얼마면 돼?\" 송승헌, ♥유역비에 원빈 명대사 패러디", "place": "스포츠조선 기사 제목(다음 뉴스)", "situation": "영화 예고편 속 대사를 옛 드라마에 빗댐", "source_url": "https://v.daum.net/v/d2vuh4ucbb", "observed_on": "2015-09-17"}, {"text": "그 애틋한 느낌 \"얼마면 되겠니?\"", "place": "SBS 취재파일 제목", "situation": "부모·애인 역할을 돈 주고 빌리는 대행 서비스 취재", "source_url": "https://news.sbs.co.kr/news/endPage.do?news_id=N1003234814", "observed_on": "2015-10-27"}, {"text": "원빈아, 얼마면 돼. 이젠 돈으로 사겠다", "place": "「홍석천의 보석함」 발언을 옮긴 TV리포트 기사", "situation": "같은 이름의 아이돌에게 건넨 팬심 표현", "source_url": "https://news.nate.com/view/20240423n36042", "observed_on": "2024-04-23"}, {"text": "강하늘도 외쳤다 \"얼마면 돼?\"", "place": "한국경제 연예 기사 제목", "situation": "드라마 「당신의 맛」의 재벌 2세 배역이 같은 대사를 한다고 알림", "source_url": "https://plus.hankyung.com/apps/newsinside.view?aid=2025041491814&category=&sns=y", "observed_on": "2025-04-16"}, {"text": "호주 너 얼마면 돼? 생활물가", "place": "뉴스핌 체험 연재 제목", "situation": "현지 외식비와 생활비를 따져 봄", "source_url": "https://www.newspim.com/news/view/20260502000063", "observed_on": "2026-05-02"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2000,
  source_work_year = 2000,
  korea_viral_year = 2000,
  content_reviewed_at = now()
where short_id = 'acm59har';

update public.memes set
  summary = $q$2017년 「쇼미더머니6」 팀 배틀에서 우원재가 13세 조우찬에게 던진 랩 한 줄$q$,
  description = $q$울어도 괜찮다고 달래는 척하다가, 그 이유로 산타가 없다는 사실을 내놓는 랩이다. 캐럴 「울면 안 돼」를 뒤집은 셈이라 상대가 초등학생이라는 점을 욕설 없이 찔렀다. 그 뒤로는 크리스마스나 산타를 다룬 글과 영상에서 이 한 줄을 그대로 옮기거나 부르는 이름만 바꿔 쓴다.$q$,
  origin = $q$2017년 8월 11일 방송한 Mnet 「쇼미더머니6」의 팀 배틀에서 나왔다. 우원재·에이솔이 다이나믹 듀오 팀의 조우찬·넉살을 상대했고, 우원재가 13세 조우찬을 겨냥했다. 조우찬은 “원재야”라고 부르며 받아쳤고, 배틀은 다이나믹 듀오 팀이 이겼다. 진 쪽인데도 다음 날 여러 매체가 이 한 줄을 제목에 올렸다.

당시 기사마다 받아 적은 문장이 다르다. 서울경제와 전자신문은 “우찬아 걱정 마 울어도 돼. 사실 산타는 없거든”, 스포츠경향은 “우찬아 울지마 사실 산타는 없거든”, 텐아시아는 “많이 울어도 돼. 어차피 산타는 없거든”으로 적었다. 흔히 인용되는 것은 ‘걱정 마 울어도 돼’ 쪽이다.

2018년 크리스마스 전날 조우찬은 인스타그램에 “산타는 우리 주변 어디에도 있어요”라고 적었다. 2025년 10월에는 W코리아 영상에서 두 사람이 다시 만났고, 조우찬은 산타의 상징이 됐으니 고맙다는 농담을 했다.$q$,
  usage_note = $q$기록 5건 가운데 4건은 산타나 크리스마스 이야기에 붙었고, 1건은 두 사람의 재회 소식이다. 물류 광고와 플레이리스트는 ‘우찬아’를 ‘얘들아’로 바꿔 불특정한 상대에게 말을 건다.$q$,
  caution = $q$원래는 어린 상대를 겨냥한 디스다. 산타를 믿는 아이가 듣거나 볼 수 있는 자리에서는 농담이 아니라 비밀 폭로가 된다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "우찬아 걱정 마, 울어도 돼. 사실 산타는 없거든!", "place": "대학내일 에디터 글", "situation": "산타 이야기를 이제 동화로 들려주자는 글의 마무리", "source_url": "https://univ20.com/81233", "observed_on": "2017-12-20"}, {"text": "얘들아 걱정마 울어도 돼 사실 산타는 없거든", "place": "POWER MOVIE 유튜브 광고 영상 설명", "situation": "삼성SDS 첼로 스퀘어 물류 홍보의 첫 문장", "source_url": "https://www.youtube.com/watch?v=dyoL8taNeck", "observed_on": "2021-11-04"}, {"text": "크리스마스 기념 산타는 없거든", "place": "유튜브 1시간 반복 영상 제목", "situation": "크리스마스에 맞춰 그 장면을 다시 듣기", "source_url": "https://www.youtube.com/watch?v=NCy2dIzKq_Q", "observed_on": "2021-12-24"}, {"text": "우찬아 걱정 마 울어도 돼. 사실 산타는 없거든", "place": "마이데일리 기사가 전한 W코리아 인스타그램 글", "situation": "8년 만의 재회 영상을 옛 가사로 소개", "source_url": "https://news.nate.com/view/20251016n32003", "observed_on": "2025-10-16"}, {"text": "얘들아 울어도 돼 사실 산타는 없거든", "place": "유튜브 크리스마스 플레이리스트 제목", "situation": "연말 노래 모음에 장난스러운 제목을 붙임", "source_url": "https://www.youtube.com/watch?v=H7pfRcLeSJ8", "observed_on": "2026-12-03"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2017,
  source_work_year = 2017,
  meme_first_seen_year = 2017,
  korea_viral_year = 2017,
  content_reviewed_at = now()
where short_id = 'aufsna4z';

update public.memes set
  summary = $q$골을 넣고 손의 반지에 입을 맞추는 안정환의 동작. 2002년 월드컵 전부터 화제였다$q$,
  description = $q$반지에 입을 맞추는 동작 하나로 안정환을 가리킨다. 이탈리아전 골든골 뒤의 장면이 널리 알려졌지만, 당시 기사를 보면 그전부터 안정환의 상징으로 불렸다. 허프포스트코리아는 그 시절 반지 키스가 신드롬이었고 안정환이 ‘반지의 제왕’으로 불렸다고 적었다. 나중에는 본인이 방송에서 연어를 소재로 한 ‘연어반지키스’처럼 비틀어 보이기도 했다.$q$,
  origin = $q$반지 키스라고 하면 2002년 6월 18일 이탈리아전 골든골을 떠올리기 쉽지만, 당시 기사에는 더 앞선 기록이 있다. 다만 반지 키스를 처음 한 경기가 언제인지는 확인하지 못했다. 2002년 5월 16일 스코틀랜드와의 평가전에서 안정환은 2골을 넣었고, 서울신문은 5월 31일 기사에서 이 경기의 반지 키스 세리머니가 눈길을 끌어 이를 본뜬 액세서리가 그날부터 팔린다고 전했다. 같은 날 경향신문은 안정환이 히바우두와 라울의 동작을 '패러디'한 것이라고 적었다. 라울은 결혼반지에 입을 맞추던 선수다.

6월 11일 서울신문은 반지 키스를 안정환의 '트레이드 마크'라고 불렀다. 그리고 6월 18일 이탈리아전 골든골 뒤 왼손 약지의 반지에 다시 입을 맞췄고, 이 장면이 신드롬이 됐다. 6월 19일 서울신문에는 '반지의 제왕'이라는 별명이 이미 나온다. 당시 기사는 결혼반지라고 썼지만, 안정환은 2022년 인터뷰에서 결혼반지가 아니라 연애 때 주고받은 커플링이었다고 밝혔다.$q$,
  usage_note = $q$기록 6건은 모두 안정환 본인을 두고 한 것이다. 2건은 본인이 방송에서 장면을 다시 하거나 비튼 것이고, 3건은 방송과 기사에서 농담이나 화젯거리로 꺼낸 것이며, 1건은 2002년에 나온 세리머니 반지 상품이다.$q$,
  caution = $q$이탈리아전이 첫 반지 키스였다는 말은 당시 기사와 어긋난다. 반지도 결혼반지로 알려졌지만 본인은 연애 때 커플링이었다고 말했다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "'안정환 반지' 오늘 첫선", "place": "서울신문 캠프 단신", "situation": "세리머니 속 반지를 본뜬 액세서리 판매를 알림", "source_url": "https://www.seoul.co.kr/news/2002/05/31/20020531006004", "observed_on": "2002-05-31"}, {"text": "반지 세리머니까지 재현", "place": "이투데이 방송 기사 제목", "situation": "예능 고산축구에서 안정환이 골든골 장면을 다시 함", "source_url": "https://www.etoday.co.kr/news/view/758182", "observed_on": "2013-07-06"}, {"text": "연어반지키스", "place": "엑스포츠뉴스 방송 기사", "situation": "연어 동아리 홍보영상에서 곰 탈을 쓰고 세리머니를 비틂", "source_url": "https://www.xportsnews.com/article/1054823", "observed_on": "2018-12-16"}, {"text": "안정환은 모르고 반지키스한 놈(?)은 아시는", "place": "2015년 방송분을 다시 올린 KBS 유튜브 클립 제목", "situation": "이름 대신 반지 키스로 사람을 떠올리는 농담", "source_url": "https://www.youtube.com/watch?v=-T7oOEmV-WY", "observed_on": "2020-12-04"}, {"text": "앗! 안정환을 반지 세리머니 🔥디스🔥하는 박항서?!", "place": "JTBC 유튜브 클립 제목", "situation": "옛 스승이 세리머니를 놀림거리로 삼음", "source_url": "https://www.youtube.com/watch?v=nJcBcMjwaDk", "observed_on": "2024-02-23"}, {"text": "신부 입장하면서 반지키스 할 것", "place": "OSEN 방송 기사 제목", "situation": "딸의 결혼식 때도 하겠느냐는 물음에 답한 것을 전함", "source_url": "https://www.osen.co.kr/article/G1112281342", "observed_on": "2024-02-24"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2002,
  source_work_year = 2002,
  meme_first_seen_year = 2002,
  korea_viral_year = 2002,
  content_reviewed_at = now()
where short_id = 'bbncxqzh';

update public.memes set
  summary = $q$2016 리우올림픽 펜싱 결승에서 지고 있던 박상영이 되뇐 혼잣말. 15-14 역전 금메달로 이어졌다$q$,
  description = $q$2016 리우올림픽 펜싱 남자 에페 개인 결승에서 박상영이 스스로에게 거듭 한 말이다. 중계에 잡힌 장면은 9-13으로 뒤진 마지막 3라운드 직전 휴식 시간이다. 그 뒤 10-14까지 몰렸다가 연속 5점으로 15-14 금메달을 땄다. 말한 대로 결과가 따라온 장면이라, 그 뒤로 수험생이나 취업 준비생을 응원하는 말로도 쓰였다.$q$,
  origin = $q$2016년 8월 9일(현지 시간) 리우데자네이루에서 나왔다. 상대는 세계 3위 임레 게저(헝가리), 박상영은 21위였다. 한국 시간 8월 10일 위키트리는 "그래 할 수 있다. 할 수 있다"라고 되뇌는 입모양이 방송에 잡혔다고 적었다.

박상영은 8월 19일 SBS에서 마지막 기회라는 생각에 혼잣말로 중얼거린 것 같다고 말했다. 함께 들린 큰 외침은 여자 사브르 유상주 코치의 것이라고 했다. 유 코치는 2018년 7월, 카메라에 자기 소리가 들어간 것 같고 관중석의 한 아저씨를 따라 외친 것이라고 설명했다. 혼잣말과 주변의 외침이 겹친 장면이었던 셈이다.

급히 지어낸 말도 아니었다. 그는 올림픽 전부터 훈련 때 이 말을 입에 달고 다녔고, 법원 소식지 인터뷰(2017)는 중학교 때부터 훈련일지에 적어 온 마음가짐이라고 소개했다.$q$,
  usage_note = $q$기록 5건 가운데 2건은 선수에게 직접 외쳐 달라고 부탁한 일이고, 나머지는 수험생 응원, 게임 광고 제목, 2026년 다른 선수의 역전 금메달과의 비교가 1건씩이다.$q$,
  caution = $q$본인을 만나 외쳐 달라고 하는 것은 부담이 될 수 있다. 박상영은 2021년 영상에서 화장실에서까지 요청받은 일을 털어놓았다. 10-14는 역전 직전 점수이고, 중계에 잡힌 혼잣말 장면은 9-13 때다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "펜싱 박상영 선수의 주문(할 수 있다)이 고3 아이들에게도 통하길", "place": "한국교육신문 교사 기고", "situation": "수능을 앞둔 학생 응원", "source_url": "https://www.hangyo.com/news/article.html?no=72035", "observed_on": "2016-08-15"}, {"text": "'할수있다' 해달라던 그 취준생 합격했을까", "place": "노컷뉴스 라디오 인터뷰 기사 제목", "situation": "취업 준비생이 선수에게 응원을 부탁한 일", "source_url": "https://www.nocutnews.co.kr/news/4709458", "observed_on": "2016-12-30"}, {"text": "지금부터 할 수 있다", "place": "아주경제가 전한 게임 광고 영상 제목", "situation": "박상영이 출연한 코믹 광고", "source_url": "https://www.ajunews.com/view/20180212152218455", "observed_on": "2018-02-12"}, {"text": "‘할 수 있다’ 한 번 외쳐달라고", "place": "세계일보 기사 속 선수의 회고", "situation": "알아본 사람이 화장실에서 외침을 청함", "source_url": "https://m.segye.com/view/20211103516567", "observed_on": "2021-11-03"}, {"text": "박상영 '할수있다' 이후 최고 감동", "place": "스포츠한국 기사 제목", "situation": "최가온의 역전 금메달을 견줌", "source_url": "https://sports.news.nate.com/view/20260213n05290", "observed_on": "2026-02-13"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2016,
  meme_first_seen_year = 2016,
  korea_viral_year = 2016,
  content_reviewed_at = now()
where short_id = 'bjj96x3t';

update public.memes set
  summary = $q$아쉬운 일도 결국 나에게 행운이라고 해석하는, 아이브 장원영에게서 온 말$q$,
  description = $q$‘원영적 사고’는 벌어진 일을 행운으로 이어지는 과정으로 읽는 태도다. ‘럭키비키’는 운이 좋다는 럭키(Lucky)에 장원영의 영어 이름 비키(Vicky)를 붙인 말이다. 빵이 다 팔렸는데 오히려 갓 나온 빵을 받게 됐다고 말하는 식으로, 손해처럼 보이는 상황을 뒤집는 데서 웃음이 난다. 장원영은 2025년 tvN ‘유 퀴즈’에서 일상의 소소한 행복을 찾고 감사하는 것이라고 뜻을 풀었다.$q$,
  origin = $q$일간스포츠는 2023년 9월 아이브 공식 유튜브에 올라온 스페인 브이로그를 원조로 꼽았다. 빵집에서 앞사람이 사려던 빵을 다 사 간 덕에 갓 나온 빵을 받게 됐다며 “역시 행운의 여신은 나의 편이야”라고 한 장면이다.

널리 따라 하는 문장은 2024년 3월에 나왔다. 한 팬이 X에 긍정적 사고, 부정적 사고, 원영적 사고를 나란히 놓고 물이 딱 반 남은 상황을 “완전 럭키비키잖아”로 맺는 글을 썼다. 물 반 컵 문장은 장원영의 발언이 아니라 이 팬의 글이다. 일간스포츠는 이 글이 아이브의 컴백을 앞두고 다시 주목받으며 유행이 시작됐다고 전했다.

‘럭키비키’라는 표현은 팬이 지은 말이 아니다. 일간스포츠에 따르면 장원영이 전부터 팬들과 대화하는 소통 플랫폼에서 자신을 그렇게 여러 번 불렀다. 2025년 1월 15일 방송에서 장원영은 그 빵집에서 “럭키한 비키잖아”라고 말했고, 이 일을 팬들에게 들려준 뒤 모두가 쓰는 밈이 됐다고 돌아봤다.$q$,
  usage_note = $q$기록 6건 가운데 2건은 저출산과 노벨과학상을 다룬 칼럼으로, 비관 대신 희망을 갖자는 뜻으로 ‘원영적 사고’를 꺼냈다. 수능 응원과 교육 과정 후기에서는 운이 좋다는 뜻의 ‘럭키비키’로 쓰였고, 나머지 2건은 아이 태명과 찹쌀떡 상품 이름이다.$q$,
  caution = $q$‘비키’는 장원영의 영어 이름이라 상품명에 쓰면 문제가 될 수 있다. 2024년 11월 배스킨라빈스는 장원영 쪽에 양해를 구하지 않고 ‘럭키비키모찌’를 내놓았다가 사전 확인이 부족했다며 사과하고 판매를 멈췄다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "저출산에도 '원영적 사고'가 필요하다", "place": "노컷뉴스 칼럼 제목", "situation": "저출산을 비관만 하지 말자는 주장", "source_url": "http://v.daum.net/v/20240520050300492", "observed_on": "2024-05-20"}, {"text": "`원영적 사고`와 노벨과학상", "place": "디지털타임스 칼럼 제목", "situation": "한국의 노벨과학상 수상을 희망적으로 기대", "source_url": "http://v.daum.net/v/20241028182059480", "observed_on": "2024-10-28"}, {"text": "럭키비키모찌", "place": "농민신문 기사가 전한 배스킨라빈스 신제품 이름", "situation": "유행어를 찹쌀떡 상품명에 사용", "source_url": "http://v.daum.net/v/20241112150011313", "observed_on": "2024-11-12"}, {"text": "\"수능도 럭키비키하게\"", "place": "이데일리 가요 기사 제목", "situation": "가수들이 수험생에게 보낸 응원을 전함", "source_url": "http://v.daum.net/v/20241114070030183", "observed_on": "2024-11-14"}, {"text": "“딸 태명은 ‘럭키비키’, 국경 없이 자랐으면”", "place": "여성동아 인터뷰 제목", "situation": "방송인 럭키가 태어날 딸에게 붙인 태명", "source_url": "http://v.daum.net/v/20251215090213753", "observed_on": "2025-12-15"}, {"text": "“SSAFY 만나 제 인생은 럭키비키죠”", "place": "조선일보 기사 제목", "situation": "교육 과정을 거친 뒤의 변화를 행운으로 표현", "source_url": "http://v.daum.net/v/20260429174902729", "observed_on": "2026-04-29"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2023,
  source_work_year = 2023,
  meme_first_seen_year = 2023,
  korea_viral_year = 2024,
  content_reviewed_at = now()
where short_id = 'bnhvbgk6';

update public.memes set
  summary = $q$‘먼작귀’로도 불리는 나가노의 캐릭터가 2026년 극장판으로 국내 개봉 애니메이션 1위에 오른 일$q$,
  description = $q$‘치이카와’는 일본 작가 나가노의 만화와 그 주인공을 가리킨다. 원제는 ‘뭔가 작고 귀여운 녀석’이라는 뜻이고, 국내에서는 이를 줄인 ‘먼작귀’라는 이름으로도 알려졌다. 매체들은 인기의 까닭으로 겉모습과 속사정의 차이를 꼽는다. 하얗고 동글동글한 치이카와와 친구들이 풀을 뽑아 돈을 벌고, 시험에 떨어져 좌절하고, 위험에 맞선다. YTN은 귀여워서 보기 시작한 어른들이 자기 얘기로 받아들인다고 소개했다.$q$,
  origin = $q$나가노는 2020년 X(옛 트위터)에서 연재를 시작했고, 2022년부터 짧은 애니메이션이 방영됐다. YTN은 캐릭터의 출발을 9년 전 SNS에 올린 그림 한 장이라고 소개했다.

2026년 9월 30일 ‘극장판 치이카와: 인어 섬의 비밀’이 국내 개봉했다. 이튿날인 10월 1일에는 치이카와, 하치와레, 우사기가 Mnet ‘엠카운트다운’ 특별 무대에 나왔다. 관객은 10월 26일까지 226만여 명, 11월 17일 오전까지 295만5230명이었다. 이때 ‘토이 스토리5’를 제치고 2026년 국내 개봉 애니메이션 1위가 됐다. 11월 22일 KBS는 6주 연속 주말 박스오피스 1위를 전했다. CGV 집계로는 11월 17일까지 20대가 39.0%, 20·30대 합계가 60%였다.$q$,
  usage_note = $q$공부하고 일하며 버티는 처지를 치이카와에 겹쳐 보는 이야기가 2026년 보도에 여러 번 나온다. 다만 이 이름을 비유로 직접 써먹은 공개 기록은 확인하지 못해 사용 예는 싣지 않는다.$q$,
  caution = $q$2020년에 연재를 시작한 작품이므로 2026년에 생긴 캐릭터처럼 말하면 틀린다. 귀여운 그림체와 달리 어둡고 현실적인 이야기도 있다. 극장판은 전체관람가지만, 섬뜩한 세이렌이 등장하며 분위기가 단숨에 바뀐다.$q$,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2020,
  source_work_year = 2020,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'c6bu6up2';

update public.memes set
  summary = $q$2014년 영국남자가 런던에서 불닭볶음면을 먹은 영상에서 퍼진 매운맛 도전$q$,
  description = $q$불닭볶음면을 먹고 매운맛을 견디는 모습을 찍어 올리는 도전이다. 2014년 영국남자 영상에서는 한국 구독자들이 보낸 라면을 영국 친구들이 런던 명소 앞에서 맛봤다. 영국남자 쪽은 이것이 전 세계적인 챌린지가 될 줄 몰랐다고 2021년에 밝혔다.$q$,
  origin = $q$'영국남자' 채널은 2014년 2월 10일(한국 시간) '런던의 불닭볶음면 도전!! // FIRE NOODLE CHALLENGE!!'를 올렸다. 영상 설명에 따르면 직전 편에서 구독자 선물을 열었는데 불닭볶음면을 먹어 보라는 사람이 아주 많았다. 진행자 조쉬는 2019년 에릭남과 나눈 대담에서 런던 명소 앞에서 각자 한 그릇을 비우기로 하고 이름을 'Fire Noodles Challenge'라 붙였다고 돌아봤다.

라면은 2012년 4월에 나왔고 처음에는 너무 맵다는 평을 들었다. 도전 영상은 2016년에도 해외와 한국어 개인 채널에서 이어졌다.

2024년 6월 덴마크는 불닭 3종을 회수했고, 덴마크 국립식품연구소는 챌린지에 참여한 어린이·청소년의 중독 사례를 언급했다. 7월 중순 2종은 회수가 풀렸다. 2026년 10월에는 한 시간 동안 틱톡에 올라온 라면 먹는 영상 수로 불닭 브랜드가 기네스 기록에 올랐다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 2016년 개인 영상 제목으로, ‘Fire Noodle Challenge’라는 영어 이름을 그대로 달았다. 1건은 영국남자 채널이 2021년에 다시 한 도전이고, 1건은 2026년 기네스 기록에 도전하며 붙인 해시태그다.$q$,
  caution = $q$억지로 먹이는 내기에는 맞지 않는다. 덴마크 당국은 어린이나 일부 성인의 건강에 해가 될 수 있다고 했다. 2024년에 회수된 3종 가운데 7월에 풀린 것은 2종이다.$q$,
  usage_context = $q${"sns": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "The Fire Noodle Challenge!", "place": "해외 개인 유튜브 영상 제목", "situation": "두 사람이 매운 라면 먹기를 겨룸", "source_url": "https://www.youtube.com/watch?v=f-7-gGNwNHI", "observed_on": "2016-03-15"}, {"text": "CRAZY FIRE NOODLE CHALLENGE!!", "place": "해외 개인 유튜브 영상 제목", "situation": "세상에서 가장 맵다며 도전", "source_url": "https://www.youtube.com/watch?v=QFWaLx97_BE", "observed_on": "2016-06-04"}, {"text": "미국 불닭볶음면 도전!!! Korean Fire Noodle Challenge!!!", "place": "한국어 유튜브 영상 제목", "situation": "미국 친구들과 먹어 봄", "source_url": "https://www.youtube.com/watch?v=xe14ZOLF4Vk", "observed_on": "2016-08-25"}, {"text": "전세계적으로 하는 바이럴 챌린지", "place": "영국남자 유튜브 영상 설명", "situation": "7년 만에 고등학생들과 다시 시도", "source_url": "https://www.youtube.com/watch?v=0Pu--Gf98xY", "observed_on": "2021-08-25"}, {"text": "#BuldakRecord", "place": "기네스 세계기록 뉴스", "situation": "틱톡에 먹는 영상을 올려 기록에 도전", "source_url": "https://www.guinnessworldrecords.com/news/commercial/2026/10/buldak-breaks-record-after-hundreds-of-spicy-ramen-lovers-post-videos-eating-dish", "observed_on": "2026-10-07"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2014,
  source_work_year = 2012,
  meme_first_seen_year = 2014,
  content_reviewed_at = now()
where short_id = 'cg9uvyv5';

update public.memes set
  summary = $q$공감 대신 사실이나 해결책부터 말하는 사람에게 MBTI의 T형이냐고 되묻는 말$q$,
  description = $q$T는 MBTI에서 사고형을 뜻한다. 내 기분을 알아주길 바란 말에 상대가 사실 관계를 따지거나 해결책을 내놓을 때 “너 T야?” 하고 받아친다. 성격 검사 용어 한 글자가 ‘왜 공감을 안 해 주냐’는 핀잔을 대신한다. 손가락이나 틴트, 마늘 같은 물건으로 T 모양을 만들기도 하고, “너 T발 C야”처럼 순서를 비틀어 말하기도 한다.$q$,
  origin = $q$유튜브 채널 ‘밈고리즘’의 페이크 다큐 ‘폭스클럽’ 1화 ‘여자들의 헌팅 준비 과정’에서 나왔다. 뉴시스에 따르면 눈웃음을 자랑하는 한지원의 말을 허미진이 곧이곧대로 받아들이자 한지원이 “언니 T야?”라고 짜증 섞어 물었다.

1화 날짜는 매체에 따라 다르다. 뉴시스는 2023년 2월 17일로 적었지만, 유튜브 영상의 게시일과 채널이 직접 쓴 글은 2023년 2월 27일이다.

그해 여름에는 화장품 브랜드 퓌가 폭스클럽을 내세워 신제품을 알렸고, 8월 한겨레21은 이 말을 예로 들며 MBTI가 ‘토착화’ 시기에 들어섰다고 짚었다. 2025년에는 같은 제목의 트로트 신곡과, 이 말을 끌어온 삼양그룹 기업광고가 나왔다. ‘폭스클럽’은 2026년 7월 19일 218화를 끝으로 막을 내렸다.$q$,
  usage_note = $q$기록 6건 가운데 4건은 화장품 협업, 웹예능, 트로트 신곡, 기업광고처럼 무언가를 알리는 데 유행어를 내세웠다. 나머지는 아이가 노래로 만들어 가족을 놀린 글과, 예리하게 따지는 출연자를 가리킨 예능 기사 제목이 1건씩이다.$q$,
  caution = $q$T형은 공감을 못 한다는 단정이 깔린 말이다. 2023년 뉴시스는 T형에게 상처가 될 수 있다고 적었고, 2026년 국제신문은 책을 소개하는 글에서 이 말로 한 사람의 성격을 확정 짓다시피 하는 것이 문제라고 짚었다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "“너 T야?” 레오제이x폭스클럽 만남 성사", "place": "데일리안 기업 신제품 기사 제목", "situation": "화장품 브랜드가 유행어를 내세워 협업을 알림", "source_url": "http://v.daum.net/v/20230704105302155", "observed_on": "2023-07-04"}, {"text": "딩고, 오늘(7일) '어택 2023' 리부트 시리즈 론칭...\"너 T야?\"", "place": "텐아시아 웹예능 기사 제목", "situation": "유행어 주인공의 출연을 알리는 문구", "source_url": "http://v.daum.net/v/20230907201201322", "observed_on": "2023-09-07"}, {"text": "\"너 T야?\" 노래 만들어 놀리는 아들에게 엄마가 한 말", "place": "오마이뉴스 시민기자 글 제목", "situation": "아이가 가족의 성격유형을 빗대 놀림", "source_url": "http://v.daum.net/v/20240428105400628", "observed_on": "2024-04-28"}, {"text": "‘현역가왕2’ 최수호, 신곡 ‘너 T야’로 4위", "place": "bnt뉴스 방송 기사 제목", "situation": "유행어를 제목과 가사 주제로 한 트로트 신곡", "source_url": "http://v.daum.net/v/20250219071402560", "observed_on": "2025-02-19"}, {"text": "“너 T야?”, “스페셜T다”", "place": "이데일리 기업광고 기사 제목", "situation": "T를 ‘스페셜티’와 엮어 소재 사업을 알림", "source_url": "http://v.daum.net/v/20251029090849384", "observed_on": "2025-10-29"}, {"text": "\"손태진, 너 T야?\"…강형욱도 놀란 예리함", "place": "MBC연예 예능 기사 제목", "situation": "출연자의 냉철하고 예리한 말을 강조", "source_url": "http://v.daum.net/v/20260408072101240", "observed_on": "2026-04-08"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2023,
  source_work_year = 2023,
  meme_first_seen_year = 2023,
  korea_viral_year = 2023,
  content_reviewed_at = now()
where short_id = 'chmhpbjd';

update public.memes set
  summary = $q$'타잔이 10원짜리 팬티를 입고'로 시작해 값이 10원씩 오르는 노래$q$,
  description = $q$개그맨 최성훈이 MBC '오늘은 좋은 날'에서 '빛나리' 캐릭터와 함께 알린 노래다. '타잔이 10원짜리 팬티를 입고 20원짜리 칼을 차고'로 시작해, 소절이 바뀔 때마다 금액이 10원씩 올라간다. 금액만 올리면 얼마든지 이어 부를 수 있다. '빛나리'는 최성훈이 데뷔 초 쓰고 나온 대머리 가발 때문에 붙은 별명이다.$q$,
  origin = $q$최성훈은 1992년 MBC 특채 개그맨으로 들어갔고, 2013년 스포츠서울에 따르면 데뷔 첫해에 '오늘은 좋은 날'의 코너 '내일은 빛나리'로 이름을 알렸다. '타잔송'은 당시 초등학생 사이에서 크게 유행했다.

최성훈은 2026년 11월 12일 방송된 MBN '특종세상'에서 전성기에는 어린이날 같은 대목 행사에 헬기를 타고 다닐 정도였다고 돌아봤다. 이후 사업에 뛰어들며 방송을 떠났고, 2013년에는 발모제품 사업가로 인터뷰했다. 노래를 최성훈이 직접 지었는지, 그전부터 아이들이 부르던 노래였는지는 확인하지 못했다.$q$,
  usage_note = $q$기록 3건은 모두 노래의 첫 소절을 빌려 다른 이야기로 넘어간다. 어린이 경제신문은 10원의 값어치를 설명했고, 커뮤니티 글은 아프리카 밀림 체험담을 꺼냈고, 개발자 블로그는 끝없이 되풀이되는 구조를 반복문 문제로 바꿨다.$q$,
  caution = $q$속옷 이야기가 들어간 아이들 노래라 격식 있는 자리에는 어울리지 않는다. 그전부터 불리던 노래였는지 확인되지 않아, 최성훈이 지은 노래라고 말하기는 어렵다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "“타잔이 10원짜리 팬티를 입고, 20원짜리 칼을 차고 노래를 한다. 아~아!”", "place": "어린이 경제신문 기사 첫 문장", "situation": "10원짜리 동전의 값어치 변화를 아이들에게 설명하려고", "source_url": "https://www.econoi.com/news/articleView.html?idxno=15239", "observed_on": "2012-10-24"}, {"text": "타잔이 10원짜리 팬티를 입고 20원짜리 칼을 차고", "place": "클리앙 게시글", "situation": "아프리카 밀림 체험담에서 타잔 이야기를 꺼내며", "source_url": "https://www.clien.net/service/board/lecture/15346734", "observed_on": "2020-09-03"}, {"text": "타잔이 100만원 짜리 팬티 입는데 걸리는 시간은?", "place": "개발자 블로그(velog) 글 제목", "situation": "노래의 반복을 코드로 짜고 걸리는 시간을 계산하려고", "source_url": "https://velog.io/@dolahee/%ED%83%80%EC%9E%94%EC%9D%B4-100%EB%A7%8C%EC%9B%90-%EC%A7%9C%EB%A6%AC-%ED%8C%AC%ED%8B%B0-%EC%9E%85%EB%8A%94%EB%8D%B0-%EA%B1%B8%EB%A6%AC%EB%8A%94-%EC%8B%9C%EA%B0%84%EC%9D%80", "observed_on": "2025-08-28"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 1992,
  source_work_year = 1992,
  content_reviewed_at = now()
where short_id = 'dj24zx6c';

update public.memes set
  summary = $q$천연 라텍스 덩어리를 손으로 짜는 영상과, 댓글로 익힘 정도를 매기는 놀이$q$,
  description = $q$고무나무에서 받은 흰 라텍스 덩어리를 손으로 쥐어짜 물을 빼는 영상이다. 댓글창도 볼거리로 꼽힌다. 한국 이용자들은 외국 계정의 영상에 모여 음식처럼 ‘완익(완전히 익은)’, ‘덜익(덜 익은)’을 가리고, 짜는 속도나 깨끗함을 점수로 매긴다. 인사이트는 모차렐라 치즈 같은 모양과 ‘쪼르륵’ 소리가 ASMR 효과를 낸다고 소개했다.$q$,
  origin = $q$맨 처음 영상이나 계정은 확인하지 못했다. ‘천연 고무 짜기’라는 제목의 한국어 유튜브 영상은 2025년 1월 1일에 이미 올라와 있었다.

유행은 2025년에 두 번 솟았다. 한국경제가 10월 29일 전한 구글 트렌드 분석을 보면 ‘고무짜기’ 검색 관심도는 8월 15일 처음 100을 찍고 잠잠해졌다가, 10월에 ‘고무 짜는 릴스’가 83까지 올랐다. 같은 기사는 6월에 공개된 아시아 최대 고무 농장 생산 공정 영상이 190만 회를 넘겼고, 일부 릴스는 2000만 회에 이르렀다고 적었다.

10월 29일 뉴닉에 실린 마케팅 매체 소마코의 글은 이 영상을 흉내 낼 만한 형식으로 소개하면서, 크리에이터들이 슬라임으로 고무짜기를 따라 한다고 적었다. 11월 2일에는 ‘안 익은 고무짜기’라는 영상이 올라왔고, 11월 21일에는 EBS ‘세계테마기행’ 채널이 태국의 고무 채취 영상을 ‘한국인이 사랑하는’ 고무 짜기라고 소개했다. 이듬해에는 ‘고무짜기 슬라임’이라는 이름을 단 영상도 나왔다.$q$,
  usage_note = $q$기록 7건 가운데 4건은 슬라임이나 ‘안 익은’, ‘덜익은’ 같은 말을 붙여 바꾼 제목이고, 그중 3건은 라텍스가 아니라 슬라임을 만지는 영상이다. 나머지 3건은 좋아하는 영상 추천, ASMR, 방송 영상 소개다.$q$,
  caution = $q$‘완익’, ‘덜익’은 이 영상의 댓글 문화를 아는 사람에게만 통한다. 설명 없이 쓰면 음식 이야기로 들릴 수 있다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "제 최애 고무짜기 영상을 소개합니다", "place": "개인 유튜브 영상 제목", "situation": "좋아하는 영상을 골라 보여 줌", "source_url": "https://www.youtube.com/watch?v=7zf6yT7YLms", "observed_on": "2025-10-22"}, {"text": "안 익은 고무짜기", "place": "개인 유튜브 영상 제목", "situation": "익힘 표현을 제목에 붙임", "source_url": "https://www.youtube.com/watch?v=cE_qa3gqFWo", "observed_on": "2025-11-02"}, {"text": "[ASMR] 중독되는 천연 고무 짜기", "place": "ASMR 유튜브 영상 제목", "situation": "소리를 즐기는 영상", "source_url": "https://www.youtube.com/watch?v=QGakkpWUgiE", "observed_on": "2025-11-02"}, {"text": "한국인이 사랑하는 천연고무 짜기 영상", "place": "EBS 세계테마기행 유튜브 영상 제목", "situation": "태국 고무 채취 장면을 유행에 맞춰 소개", "source_url": "https://www.youtube.com/watch?v=yPaXQ-SKwtk", "observed_on": "2025-11-21"}, {"text": "문구점 고무짜기 슬라임의 변신", "place": "슬라임 유튜브 영상 제목", "situation": "문구점 장난감을 가리키는 이름", "source_url": "https://www.youtube.com/watch?v=tPL7JwyFBlY", "observed_on": "2026-01-22"}, {"text": "덜익은 고무짜기 무편집 영상 공유", "place": "슬라임 유튜브 영상 제목", "situation": "익힘 표현을 슬라임 질감에 씀", "source_url": "https://www.youtube.com/watch?v=tYltgUGpke0", "observed_on": "2026-01-28"}, {"text": "[Slime ASMR] 고무짜기 슬라임", "place": "슬라임 유튜브 영상 제목", "situation": "슬라임 제품의 이름처럼 씀", "source_url": "https://www.youtube.com/watch?v=86PUQ4BPDms", "observed_on": "2026-10-06"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2025,
  korea_viral_year = 2025,
  content_reviewed_at = now()
where short_id = 'epzwegpc';

update public.memes set
  summary = $q$당류를 빼고 감미료를 넣은 ‘제로’ 음료·소주가 번진 흐름. 제로슈거는 제로칼로리가 아니다$q$,
  description = $q$설탕 같은 당류 대신 감미료로 단맛을 내고 ‘제로슈거’를 앞세우는 식품이 번진 흐름을 말한다. 음료에서 시작해 아이스크림, 과자, 간편식으로 넓어졌고 소주도 잇따라 나왔다. 이름의 ‘제로’는 당류를 가리키지 열량이 아니다. 2023년 1월 보도 기준으로 ‘처음처럼 새로’ 한 병은 326㎉였고, 하이트진로가 제로슈거로 바꾼 진로는 330㎉에서 320㎉로 10㎉ 줄었다.$q$,
  origin = $q$탄산음료가 먼저 컸다. 유로모니터 자료를 인용한 2023년 4월 데일리시사닷컴 기사에 따르면 국내 제로 탄산음료 시장은 2016년 903억 원에서 2021년 2189억 원이 됐고, 2022년에는 3000억 원 이상으로 추산됐다.

무가당 소주는 무학과 대선주조가 먼저 내놓았다. 2022년 9월 롯데칠성음료가 ‘처음처럼 새로’를 내고 2023년 1월 하이트진로가 진로를 제로슈거로 바꾸면서 경쟁이 커졌다. ‘새로’는 출시 7개월 만에 1억 병을 넘겼고, 2026년 12월 매일경제에 따르면 그해 10월 누적 13억 병을 넘어섰다.

표시 규칙도 따라 바뀌었다. 당류가 100㎖에 0.5g 미만이면 ‘제로 슈거’라고 쓸 수 있는데, 감미료를 쓴 제품이 이를 강조할 때는 2026년부터 감미료 함유 사실과 열량을 함께 적어야 한다고 강남구 소식지와 정책브리핑이 안내했다. 2026년 12월에는 미국에서 알룰로스를 넣은 ‘제로 슈거’ 표시를 둘러싼 소송이 잇따른다는 기사가 나왔다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 소주와 숙취해소제 기사 제목에서 당류를 뺀 제품을 가리키는 말이고, 1건은 표시를 둘러싼 미국 소송 보도다. 나머지 1건은 설탕을 뺀 요리 대결에 붙은 이름 ‘제로 슈거 대국’이다.$q$,
  caution = $q$‘제로’라고 해서 열량이 0이거나 많이 먹어도 된다는 뜻은 아니다. 표시 기준 안의 당류가 들어 있을 수 있으니, 라벨의 열량과 감미료 주의사항을 확인한다. 판매량과 열량 수치는 보도 시점의 값이다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "“소주 한잔 몇 칼로리?”…제로슈거 소주 경쟁 뜨겁다", "place": "헤럴드경제 기사 제목", "situation": "새 제품들의 열량 경쟁을 전함", "source_url": "https://biz.heraldcorp.com/article/3042155", "observed_on": "2023-01-16"}, {"text": "설탕 없는 ‘제로 슈거 대국’", "place": "강원도민일보 칼럼이 전한 「냉장고를 부탁해」의 요리 주제", "situation": "설탕이 든 음식을 먹지 않는 이세돌에게 맞춘 요리 대결", "source_url": "http://v.daum.net/v/20260413000842672", "observed_on": "2026-04-13"}, {"text": "“제로 슈거 믿었는데” 미 법원 “설탕 맞다”", "place": "경향신문 국제 기사 제목", "situation": "알룰로스 표시 소송을 전함", "source_url": "http://v.daum.net/v/20261201104850686", "observed_on": "2026-12-01"}, {"text": "MZ, '컨디션' 제로 슈거·초코맛에 반했다", "place": "인사이트코리아 기사 제목", "situation": "숙취해소제의 새 맛 반응을 알림", "source_url": "https://cp.news.search.daum.net/p/185488602", "observed_on": "2026-12-11"}, {"text": "제로 슈거 소주 대표주자로", "place": "매일경제 기사 제목", "situation": "‘새로’의 누적 판매 기록을 전함", "source_url": "http://v.daum.net/v/20261216160917522", "observed_on": "2026-12-16"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2022,
  korea_viral_year = 2022,
  content_reviewed_at = now()
where short_id = 'fedrc4zu';

update public.memes set
  summary = $q$베스티의 2013년 곡 ‘연애의 조건’에 맞춰 손동작을 따라 하는 2026년 숏폼 챌린지$q$,
  description = $q$걸그룹 베스티의 ‘연애의 조건(Love Options)’에 맞춰 손 안무를 따라 하는 챌린지다. 노래는 “저 별로 바라는 거 없어요”라고 해 놓고 이상형의 조건을 하나씩 늘어놓는다. 후배 가수의 챌린지, 팬미팅, 치어리더 무대로 번졌고, ‘○○의 조건’이라는 제목 말장난에도 쓰였다. 투어스의 커버 무대 뒤에는 사원증을 목에 걸고 따라 하는 변형이 생겼다.$q$,
  origin = $q$원곡은 2013년 10월에 나왔다. 다시 퍼진 출발점은 기사마다 다르게 적는다. 더팩트는 5월부터 숏폼에서 주목받았고 7월 말 하츠투하츠 ‘Lemon Tang’ 무대에 이 노래를 입힌 영상이 크게 화제가 됐다고 썼다. 트렌드어워드는 7월 초 중화권에서 먼저 유행했고, 7월 말 중국 배우 겸 가수 쥐징이의 손동작 영상에서 챌린지가 본격화됐다고 정리했다. 한 사람의 영상 하나로 시작했다고 말하기는 어렵다.

9월 28일 멜론 TOP100에서 64위를 기록했고, 10월에는 베스티가 해체 8년 만에 재결합을 알렸다. 12월 18일 공개된 ‘뮤직뱅크’에서 데뷔 뒤 처음 1위를 했고, 스포츠경향은 12월 23일 멜론 TOP100 2위까지 올랐다고 전했다. 일간스포츠는 12월 22일까지 이 음원을 쓴 게시물을 틱톡 466만 6000건을 포함해 514만 6000건이라고 전했다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 팬미팅, 배구 경기 응원, 연말 방송에서 이 노래로 춤추거나 무대를 꾸민 영상이다. 나머지 2건은 ‘트렌드의 조건’, ‘역주행의 조건’처럼 제목의 앞말만 바꿔 단 뉴스레터와 기사다.$q$,
  caution = $q$2026년 신곡이 아니라 2013년 곡의 역주행이다. 챌린지의 ‘원조’는 매체마다 다르게 적어 영상 하나를 꼽기 어렵다. ‘사원증 챌린지’는 투어스 커버를 따라 한 변형이라 원곡 챌린지와 구분한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "트렌드의 조건: 저 별로 바라는 거 없어요", "place": "챌린지를 소개한 트렌드 뉴스레터 제목", "situation": "‘연애의 조건’을 ‘트렌드의 조건’으로 바꿔 달고 가사를 붙임", "source_url": "https://maily.so/trendaword/posts/8mo56yqnr9p", "observed_on": "2026-09-16"}, {"text": "‘연애의 조건’이 증명한 ‘역주행의 조건’", "place": "역주행을 분석한 더팩트 기사 제목", "situation": "곡이 다시 뜬 까닭을 ‘조건’으로 풀어 씀", "source_url": "https://news.tf.co.kr/read/ogmeta/2372804.htm", "observed_on": "2026-10-06"}, {"text": "261129 에스파(aespa)윈터(WINTER)- 연애의 조건", "place": "팬이 올린 팬미팅 직캠 제목", "situation": "팬미팅에서 선보인 챌린지를 공유함", "source_url": "https://www.youtube.com/watch?v=DFW6k3BrxJs", "observed_on": "2026-12-05"}, {"text": "연애의조건 LOVE OPTIONS", "place": "배구 경기 치어리더 영상 제목", "situation": "경기장 응원 무대로 선보임", "source_url": "https://www.youtube.com/watch?v=wSwrT5ntIrk", "observed_on": "2026-12-13"}, {"text": "연애의 조건 (Love Options) - BESTie (베스티) X 전현무", "place": "KBS 「가요대축제」 공식 영상 제목", "situation": "원곡 가수가 전현무와 함께 무대에 오름", "source_url": "https://www.youtube.com/watch?v=THJKxDbLYYw", "observed_on": "2026-12-18"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = 2013,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'g2ubgtj4';

update public.memes set
  summary = $q$SS501 세 멤버의 ‘U R Man’ 후렴 ‘I’m your man’이 들리는 대로 굳은 별명$q$,
  description = $q$‘암욜맨’은 노래 제목이 아니라 후렴의 영어 ‘I’m your man’이 귀에 들리는 대로 적은 말이다. 실제 제목은 ‘U R Man’이어서, 2015년 iMBC연예는 ‘암욜맨’으로 검색한 많은 사람이 당황했다고 적었다. 후렴이 되풀이돼 한번 들으면 머릿속에서 빠지지 않는다는 농담이 따라붙는다. 그래서 이 별명은 곡 자체보다 ‘수능 금지곡’ 이야기와 함께 나온다.$q$,
  origin = $q$2008년 11월 SS501의 허영생, 김규종, 김형준이 프로젝트 그룹으로 낸 스페셜 미니 앨범의 곡이다. 벅스는 발매일을 11월 21일로, 예스24는 11월 24일로 적었고 앨범 소개글도 ‘11월 24일 발매’라고 안내했다. 소개글에 따르면 팀 이름은 따로 짓지 않고 SS501 그대로 썼다.

후렴이 들리는 대로 ‘암욜맨’이라는 별칭이 붙었고, 수험생이 피해야 할 노래 목록에 오르내렸다. 2015년 11월 부산일보가 전한 한 온라인 사이트 조사에서는 샤이니 ‘링딩동’에 이어 2위였다. 2019년 11월에는 위키트리의 ‘수능 금지곡’ TOP 8 첫 번째 자리에 올랐고, 2026년 11월 톱스타뉴스는 이 곡을 ‘링딩동’과 함께 수능 금지곡의 원형으로 꼽았다. 누가 언제 ‘암욜맨’을 처음 썼는지는 확인하지 못했다.$q$,
  usage_note = $q$기록 4건은 모두 매체 글이고, 한번 들으면 맴도는 중독성을 가리킨다. 2015년과 2019년의 3건은 시험 기간이나 수능을 앞두고 피할 노래로 꼽았고, 2026년의 1건은 새 노래가 그 계보를 잇는지 묻는 기준으로 삼았다.$q$,
  caution = $q$‘수능 금지곡’은 공식 지정이 아니라 중독성을 두고 하는 농담이다. 순위도 매체와 조사마다 달라 ‘부동의 1위’라고 단정하지 않는다. SS501 다섯 명이 아니라 세 명이 부른 곡이라는 점도 헷갈리기 쉽다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "암욜맨 암욜맨 그대여", "place": "iMBC연예 음악 연재 기사", "situation": "시험 기간에 들으면 후렴이 자동 재생된다고 경고", "source_url": "https://enews.imbc.com/News/RetrieveNewsInfo/154985", "observed_on": "2015-10-06"}, {"text": "‘진진자라’-‘암욜맨’-‘링딩동’-‘아모르파티’ 중독성있는 후크송", "place": "톱스타뉴스 기사 제목", "situation": "수능을 앞두고 중독성 강한 노래를 나열", "source_url": "https://www.topstarnews.net/news/articleView.html?idxno=691825", "observed_on": "2019-11-07"}, {"text": "암욜맨 대체 몇 년째.. 다라닷닷 오늘도", "place": "위키트리 수능 금지곡 목록 기사", "situation": "해마다 같은 후렴이 거론되는 것을 한탄", "source_url": "https://www.wikitree.co.kr/articles/478979", "observed_on": "2019-11-11"}, {"text": "'링딩동·암욜맨' 계보 잇나", "place": "톱스타뉴스 기사 제목", "situation": "새 노래가 수능 금지곡 자리를 이을지 물음", "source_url": "https://www.topstarnews.net/news/articleView.html?idxno=16276953", "observed_on": "2026-11-15"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2008,
  source_work_year = 2008,
  content_reviewed_at = now()
where short_id = 'g9jsxkfb';

update public.memes set
  summary = $q$러시아의 두 어린 가수가 2024년 10월에 낸 노래. ‘시그마 보이’ 후렴이 한국어 영상 제목에도 옮겨 붙었다$q$,
  description = $q$‘시그마’와 ‘보이’가 반복되는 후렴이 핵심인 러시아어 팝송이다. 시그마 남성은 남의 시선에 매이지 않는 외톨이형을 가리키는 인터넷 말이지만, 이 노래를 그 이론의 주제가로 보면 어긋난다. 공동 작곡가는 모두에게 인기 있는 아주 멋진 남자아이와 그보다 더 멋져야 하는 여자아이들에 관한 노래를 원했다고 말했다. 가사를 쓴 공동 작업자는 시그마 밈을 몰랐다고 했다. 메두자는 후렴의 ‘시그마’와 ‘보이’가 영어에서 온 말이라 외국인도 번역 없이 뜻을 알아들었다고 적었다.$q$,
  origin = $q$2024년 10월 4일 유튜브에 곡이 올라왔다. 부른 사람은 메두자 보도 당시 11세이던 벳시(본명 스베틀라나 체르티셰바)와 12세이던 마리아 얀콥스카야다. 벳시의 아버지인 작곡가 미하일 체르티셰프가 음악가 무카와 함께 곡과 가사를 만들었다. 후렴을 잘라 쓴 틱톡·인스타그램 음원과 두 가수의 춤이 퍼졌고, 메두자는 2025년 1월 세계 차트에 오르기 전에 이미 독일과 한국 등에서 유행했다고 전했다.

한국어 유튜브에는 2024년 12월 ‘외국에서 유행하는’이라는 설명을 단 1시간 반복 영상과 계산기 연주가, 2025년 1월에는 한국어판이 올라왔다.

2025년 1월에는 빌보드 핫 댄스/팝 송 차트 7위에 올랐다. 같은 무렵 유럽의회에서 독일 의원 넬라 릴이 이 곡이 가부장적이고 친러시아적인 세계관을 퍼뜨린다고 주장했고, 러시아 하원 의원은 유럽 정치인들이 이제 러시아 아이들을 두려워한다고 맞받았다. 러시아 정교회 계열 보수 단체 소로크 소로코프는 가사가 아이에게 맞지 않는다며 검찰 검토를 요청했다. 공식 뮤직비디오는 인기가 퍼진 뒤인 2025년 4월에 공개됐다.$q$,
  usage_note = $q$기록 7건 가운데 6건은 유튜브 영상 제목이다. 1시간 반복, 계산기와 리코더 연주, 한국어판, 강아지 리믹스, 상황극처럼 후렴이나 이름을 재료로 삼았다. 나머지 1건은 가만히 앉아 있는 영상을 올리는 일본 크리에이터의 별명을 전한 글이다.$q$,
  caution = $q$어린 가수가 부른 곡이라 외모나 연애를 붙인 농담은 피한다. 유럽의회에서는 친러시아 선전이라는 주장이, 러시아 보수 단체에서는 가사가 아이에게 맞지 않는다는 주장이 나왔고 작곡가는 보수 단체의 비판을 반박했다. 어느 쪽도 확인된 사실이 아니라 주장이다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "외국에서 유행하는 '시그마 보이' 원본 1시간", "place": "유튜브 영상 제목", "situation": "후렴을 1시간 반복해 들려줌", "source_url": "https://www.youtube.com/watch?v=TG7rHoU8bHE", "observed_on": "2024-12-05"}, {"text": "Calculator Cover 시그마보이 밈 계산기 커버", "place": "유튜브 영상 제목", "situation": "계산기 소리로 연주", "source_url": "https://www.youtube.com/watch?v=SQLhwdls5-g", "observed_on": "2024-12-17"}, {"text": "Sigma Boy (Korean version) 시그마 보이", "place": "유튜브 영상 제목", "situation": "한국어판을 만들어 올림", "source_url": "https://www.youtube.com/watch?v=FjluR4TP0Uc", "observed_on": "2025-01-18"}, {"text": "Sigma Boy (시그마 보이) Betsy, Мария Янковская 악보 리코더 연주", "place": "유튜브 영상 제목", "situation": "리코더로 따라 불 수 있게 악보를 붙임", "source_url": "https://www.youtube.com/watch?v=jXuEEbBk8Qk", "observed_on": "2025-03-21"}, {"text": "‘타임랩스 보이’ 또는 ‘시그마 보이’로 통한다", "place": "VISLA 매거진 기사", "situation": "가만히 앉아 있는 챌린지를 하는 크리에이터의 별명", "source_url": "https://visla.kr/article/etc/300645/", "observed_on": "2025-04-22"}, {"text": "외국에서 유행하던 시그마 보이 강아지 리믹스", "place": "유튜브 영상 제목", "situation": "강아지 리믹스로 바꿈", "source_url": "https://www.youtube.com/watch?v=e-3_v5m9o6k", "observed_on": "2025-06-15"}, {"text": "시그마보이가 모든 음식을 초밥을 만들어버린다", "place": "유튜브 영상 제목", "situation": "상황극의 등장인물 이름으로 씀", "source_url": "https://www.youtube.com/watch?v=01lyyQK96gI", "observed_on": "2025-08-30"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2024,
  source_work_year = 2024,
  meme_first_seen_year = 2024,
  korea_viral_year = 2024,
  content_reviewed_at = now()
where short_id = 'gq2zdefh';

update public.memes set
  summary = $q$‘골목식당’에서 불성실한 태도로 분노를 산 가게가 달라진 이야기. ‘빌런’의 기준처럼 불렸다$q$,
  description = $q$2018년 SBS ‘백종원의 골목식당’ 포방터시장 편에 나온 가게 이야기다. 어머니가 주방을 도맡고 아들은 일에 서툰 모습이 방송돼 큰 비난을 받았고, 12월 27일 SBS ‘가로채!널’에서는 달라진 모습이 나왔다. ‘홍탁집’이라는 이름은 두 갈래로 기사에 나온다. 하나는 시청자를 화나게 한 ‘빌런’으로, 다음 골목의 피자집을 여기에 견준 2019년 1월 기사 제목 2건을 확인했다. 다른 하나는 사람이 바뀐 이야기로, 뒤의 근황 기사들이 이쪽을 다뤘다.$q$,
  origin = $q$2018년 11월 7일 방송의 포방터시장 첫 편에서 처음 나왔다. 11월 21일에는 일주일 연습 뒤의 시험에서 질책을 받자 아들이 “안 해”라며 가게를 뛰쳐나갔고, 어머니가 달래 다시 닭을 손질했다. 12월 12일 마지막 편에서는 닭 요리집이 된 가게가 점검을 받았다. 아들은 1년 안에 나태해지면 백종원이 쓴 비용의 5배를 갚겠다는 각서를 썼다.

해가 바뀐 뒤에는 다른 가게를 ‘홍탁집’에 견준 기사가 나왔다. 2019년 1월 2일 청파동 편의 피자집이 비난을 받자 이튿날 아시아경제는 “홍탁집 넘으니 피자집”, 스포츠조선은 “홍탁집은 천사였네”라는 제목을 달았다.

뒤의 기록도 있다. 2019년 7월 점검 때 백종원은 그날 아침에도 출근 보고 문자가 왔다고 말했고 주방은 통과했다. 2025년 11월 기사에 따르면 상호는 ‘어머니와 아들’로 바뀌었고 3년 연속 블루리본에 선정됐다.$q$,
  usage_note = $q$다른 가게를 ‘홍탁집’에 견준 기록 2건은 모두 2019년 1월 3일 방송 기사 제목이다. 새로 비난받은 피자집이 더하다고 말하는 기준으로 썼다. 방송 밖의 일상에 빗댄 기록은 찾지 못했다.$q$,
  caution = $q$실제로 장사하는 사람의 이야기다. 게으른 사람을 부르는 별명으로 쓰면 2018년의 한 장면을 지금의 사람에게 덮어씌우게 된다. 가게 상호와 상황은 그 뒤 달라졌다.$q$,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[{"text": "홍탁집 넘으니 피자집…시청자 분노 유발", "place": "아시아경제 기사 제목", "situation": "새로 비난받는 가게를 홍탁집과 견줌", "source_url": "https://www.asiae.co.kr/article/2019010316393836064", "observed_on": "2019-01-03"}, {"text": "\"홍탁집은 천사였네\"..'골목식당' 피자집에 역대 빌런史 재조명", "place": "스포츠조선 기사 제목", "situation": "더한 사례가 나와 홍탁집이 다시 보인다는 뜻", "source_url": "https://v.daum.net/v/aFDa5zrBsQ", "observed_on": "2019-01-03"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2018,
  source_work_year = 2018,
  meme_first_seen_year = 2018,
  korea_viral_year = 2018,
  content_reviewed_at = now()
where short_id = 'h49br6xs';

update public.memes set
  summary = $q$2003년 MBC 드라마 ‘다모’ 1회에서 종사관 황보윤이 다친 채옥에게 건넨 대사$q$,
  description = $q$상대의 아픔이 곧 내 아픔이라는 말이다. ‘사랑한다’는 말 없이 마음을 드러낸 대사로 기억된다. 확인한 기록에서는 연인 사이를 벗어나 공감을 말하는 책·칼럼과 선수 부상을 다룬 기사의 제목에 붙었다. iMBC가 옮긴 대사는 두 사람이 주고받는 말이다. 황보윤이 “아프냐”라고 묻고 채옥이 “예...”라고 답한 뒤에야 “...나도 아프다”가 나온다. 흔히 인용하는 ‘아프냐, 나도 아프다’는 가운데 대답을 뺀 형태다.$q$,
  origin = $q$2003년 7월 28일 첫 방송한 MBC 드라마 ‘다모’의 1회 대사다. 황보윤(이서진)이 채옥(하지원)의 다친 팔을 치료하는 장면에서 나온다. iMBC가 옮긴 대사에는 바로 뒤에 “넌 내 수하이기 전에 누이나 다름 없다. 날 아프게 하지 마라”가 이어진다.

첫 방송 2주 만에 시청자 게시판 글이 13만 건을 넘었다. 2003년 8월 씨네21은 회가 끝날 때마다 게시판에 명대사가 올라왔고 사람들이 이를 패러디했다고 전했다. 같은 호 인터뷰에서 정형수 작가는 이 대사가 힘을 준 부분이 아니라 분위기에 맞게 자연스럽게 흘러나온 말이라고 밝혔다. 그해 레이디경향은 네티즌 사이에서 가장 대표적으로 유행하는 대사로 꼽았다.

2026년 11월 6일에는 SBS ‘비서진’ 10회에서 이서진과 하지원이 싱가포르 뒤풀이 자리에서 이 장면을 다시 연기했다.$q$,
  usage_note = $q$기록 7건 가운데 3건은 남의 아픔에 공감하자는 책·칼럼 제목이고, 2건은 선수 부상을 다룬 야구 기사 제목이다. 나머지는 예능 속 장난 1건과 ‘내가 더 아프다’로 뒷말을 바꾼 칼럼 제목 1건이다.$q$,
  caution = $q$원래는 다친 사람을 치료하며 건넨 말이다. 상대가 실제로 크게 아프거나 힘든 때에 장난조로 던지면 가볍게 들릴 수 있다. 원작 대사를 따질 때는 ‘예...’라는 대답과 뒤에 이어지는 말까지 함께 봐야 한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "“아프냐, 나도 아프다”", "place": "코메디닷컴 신간 기사", "situation": "척추 전문의가 낸 산문집의 제목으로 씀", "source_url": "https://kormedi.com/1203434/", "observed_on": "2012-04-17"}, {"text": "아프냐, 나도 아프다", "place": "매일신문 칼럼 제목", "situation": "공감 능력이 대인관계에 중요하다고 말함", "source_url": "https://www.imaeil.com/page/view/2013061107364516585", "observed_on": "2013-06-11"}, {"text": "“아프냐, 나도 아프다”", "place": "제주일보 기고 제목", "situation": "상대의 아픔을 안으려는 마음을 말함", "source_url": "https://www.jejunews.com/news/articleView.html?idxno=1742446", "observed_on": "2014-07-24"}, {"text": "“아프냐! 내가 더 아프다!”", "place": "한국대학신문 칼럼 제목", "situation": "제목은 뒷말을 바꿨고 본문은 원래 대사를 힘 있는 문구의 예로 듦", "source_url": "https://news.unn.net/news/articleView.html?idxno=513384", "observed_on": "2021-08-09"}, {"text": "“아프냐, 나도 아프다”", "place": "스포츠동아 예능 ‘서진이네’ 기사", "situation": "추궁받던 출연자가 아무 말로 던지는 장난", "source_url": "https://m.news.nate.com/view/20230414n07013", "observed_on": "2023-04-14"}, {"text": "\"아프냐 나도 아프다\"…외국인 투수에 속 썩는 프로야구", "place": "서울신문 야구 기사 제목", "situation": "여러 구단이 투수 부상으로 고민함", "source_url": "https://sports.news.nate.com/view/20260407n28644", "observed_on": "2026-04-07"}, {"text": "\"아프냐, 나도 아프다\"…41세 절친들의 양보 없는 반지 전쟁", "place": "마이데일리 야구 기사 제목", "situation": "맞붙은 투수가 부상 중인 친구의 몸을 걱정함", "source_url": "https://sports.news.nate.com/view/20261108n04941", "observed_on": "2026-11-08"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2003,
  source_work_year = 2003,
  meme_first_seen_year = 2003,
  korea_viral_year = 2003,
  content_reviewed_at = now()
where short_id = 'h4w6zhbr';

update public.memes set
  summary = $q$2004년 6월 20일 SBS '파리의 연인' 4회에서 한기주가 태영을 데리고 나가며 한 대사$q$,
  description = $q$남의 눈앞에서 상대를 ‘애기’라고 부르며 내 편으로 데리고 나가는 말이다. 곤경에 빠진 태영을 구하려고 한기주(박신양)가 연인인 척하며 던졌다. 설레는 말로 받아들이는 쪽과 낯간지럽다는 쪽이 함께 있다. 박신양 본인도 뒤쪽이었다. 확인한 2023~2026년 기록에서는 개그 코너와 드라마의 패러디, 연애 예능, 부부의 애교에 이 말이 다시 나왔다.$q$,
  origin = $q$2004년 6월 20일 방송된 SBS 주말드라마 ‘파리의 연인’ 4회에서 나왔다. 흔히 ‘애기야, 가자’만 떼어 말하지만 당시 잡지는 앞 문장까지 적었다. 레이디경향은 “우리 애기 놀랜 거 안 보여요? 애기야 가자!”, 주간경향은 ‘놀랜’ 대신 ‘놀란’으로 옮겼다.

반응은 빨랐다. 7월 1일 서울신문은 이미 유행이라고 전하며, 학교 친구끼리 이름 대신 ‘애기야’라고 부른다는 네티즌의 말을 실었다. 같은 해 12월 서울신문은 이 대사가 인터넷 사이트 네티즌 투표에서 올해 최고의 유행어로 뽑히기도 했다고 썼다.

배우의 회고는 조금 다르다. 2024년 2월 공개된 tvN ‘유 퀴즈 온 더 블럭’ 예고 영상에서 박신양은 이 대사를 두고 “사람들이 날 제정신으로 보겠나”라고 말했고, 2026년 3월 MBN ‘김주하의 데이앤나잇’에서는 왜 좋아하는지 아직도 모르겠다고 말했다. 상대역 김정은은 2026년 6월 MBC ‘라디오스타’를 앞두고 공개된 내용에서 그 장면에 자기 대사는 없었다고 설명했다.$q$,
  usage_note = $q$기록 5건 가운데 4건은 방송 속 사용이다. 개그 코너와 다른 드라마의 패러디, 음악 예능의 재현, 연애 예능의 최종 선택에서 나왔다. 나머지 1건은 부부가 외출하며 나눈 애교다. 기사 제목에 드라마 이름을 적은 것은 개그 코너 1건이고 나머지 4건은 대사만 올렸다.$q$,
  caution = $q$한기주 흉내로 알아들을 사이에서 쓰는 편이 안전하다. 상대를 ‘애기’라고 부르는 말이라 직장이나 처음 만난 사이에서는 낮춰 부르거나 들이대는 것으로 들릴 수 있다. 원작 배우조차 닭살이 돋는다고 했다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "\"애기야, 가자\" ('나솔사계')", "place": "TV리포트 예능 기사 제목", "situation": "최종 커플이 정해진 순간의 한마디", "source_url": "https://v.daum.net/v/20260730234009980", "observed_on": "2026-07-30"}, {"text": "‘파리의 연인’ 오마주 “애기야 가자”(개콘)", "place": "뉴스엔 방송 예고 기사 제목", "situation": "개그 코너에서 연상연하 커플 설정으로 패러디", "source_url": "https://v.daum.net/v/20260607081853292", "observed_on": "2026-06-07"}, {"text": "박보검, \"애기야 가자\" 완벽 재현", "place": "MBC연예 음악 예능 기사 제목", "situation": "조성모의 제안으로 대사를 흉내 냄", "source_url": "https://v.daum.net/v/20250510111452359", "observed_on": "2025-05-10"}, {"text": "그 상황에 맞게 내가 할 수 있는 '애기야 가자'를 하자", "place": "마이데일리가 전한 배우 엄태구의 말", "situation": "드라마 '놀아주는 여자'에서 장면을 오마주함", "source_url": "https://v.daum.net/v/20240902165050499", "observed_on": "2024-09-02"}, {"text": "류필립과 꿀 뚝뚝…“애기야 가자”", "place": "스포츠경향 연예 기사 제목", "situation": "부부가 외출하며 주고받은 애교", "source_url": "https://v.daum.net/v/20230512154250615", "observed_on": "2023-05-12"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2004,
  source_work_year = 2004,
  meme_first_seen_year = 2004,
  korea_viral_year = 2004,
  content_reviewed_at = now()
where short_id = 'hfm8tfmd';

update public.memes set
  summary = $q$‘스물다섯 스물하나’ 대사에 리도어 노래를 붙여, 좋은 순간이나 끝이 안 나는 순간을 보여 주는 밈$q$,
  description = $q$“나 왜 이 순간이 영원할 것 같지?”라는 물음에 “영원할 건가 보다”라고 답하는 드라마 대사 뒤로 리도어의 ‘영원은 그렇듯’이 흐르는 형식이다. 간직하고 싶은 장면에 붙이면 뭉클하고, 빨리 끝났으면 하는 일에 붙이면 체념이 된다. ‘순간’ 자리에 시험 기간·출근길·추위처럼 끝나지 않는 것을 넣어 반어로 웃긴다.$q$,
  origin = $q$대사는 2022년 tvN 드라마 ‘스물다섯 스물하나’의 것이다. 나희도(김태리)가 묻고 백이진(남주혁)이 답한다. 고구마팜은 한 창작자가 이 내레이션에 ‘영원은 그렇듯’을 깔고 불꽃놀이처럼 빛나는 순간을 올린 뒤, 시험 기간·출근길처럼 끝나지 않는 순간 쪽으로 번졌다고 정리했다. 처음 만든 이의 게시물과 날짜는 확인하지 못했다.

고구마팜은 2026년 10월 밈으로 소개했지만, 같은 대사 문장을 제목으로 달고 ‘영원은 그렇듯’ 해시태그를 단 팬 영상은 7월 28일에도 올라와 있다. 10월 19일에는 트렌드어워드가, 11월 6일에는 HS애드가 유행 밈으로 다뤘고, HS애드는 국내에서는 ‘끝날 것 같지 않은 순간’ 쪽이 주로 만들어진다고 썼다.

대사의 첫 말도 ‘나 왜’(HS애드·고구마팜)와 ‘난 왜’(트렌드어워드 본문)로 갈려 적힌다.$q$,
  usage_note = $q$기록 5건 가운데 4건은 끝나지 않는 추위·요리·싸움·게임을 빗댄 반어이고, 1건은 아이돌 팬 영상이다. ‘나 왜 이 ○○이 영원할 것 같지?’처럼 빈칸을 바꿔 쓴다. 고구마팜에 따르면 SSG 랜더스는 시즌을 되돌아보는 영상에 썼다.$q$,
  caution = $q$같은 문장이 ‘계속됐으면’과 ‘제발 끝났으면’ 양쪽으로 읽히니 화면이나 덧붙인 말로 어느 쪽인지 보여 준다. 대사는 드라마, 노래는 리도어로 출처가 다르다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "나 왜 이 순간이 영원할 것 같지? 영원할 건가 보다", "place": "아이돌 팬 영상 제목", "situation": "좋아하는 가수의 영상에 대사를 붙임", "source_url": "https://www.youtube.com/watch?v=xOu2GSjabOo", "observed_on": "2026-07-28"}, {"text": "나 왜 이 추위가 영원할 거 같지?", "place": "투썸플레이스 X 게시물(고구마팜 소개)", "situation": "핫음료 쿠폰 이벤트", "source_url": "https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/", "observed_on": "2026-10-27"}, {"text": "영원할 건가 보다...⭐", "place": "JTBC 「냉장고를 부탁해」 클립 제목", "situation": "끝날 줄 모르는 15분 요리를 놀림", "source_url": "https://www.youtube.com/watch?v=90Qsyr3T474", "observed_on": "2026-11-06"}, {"text": "나 왜 이 싸움이 영원할 것 같지?💦 영원할 건가 보다...", "place": "두산 베어스 공식 채널 영상 제목", "situation": "선수들의 인형 뽑기 대결이 길어짐", "source_url": "https://www.youtube.com/watch?v=mJtrCkapGSY", "observed_on": "2026-11-13"}, {"text": "나 왜 이 게임이 영원할 것 같지? 영원할 건가 보다...", "place": "ENA 예능 클립 제목", "situation": "보드게임이 끝나지 않음", "source_url": "https://www.youtube.com/watch?v=Zz3QsOnekLQ", "observed_on": "2026-12-25"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = 2022,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'jnvtdwtz';

update public.memes set
  summary = $q$오오츠카 아이의 2003년 노래 ‘사쿠란보’에 맞춰 귀여운 동작을 따라 추는 유행$q$,
  description = $q$일본 가수 오오츠카 아이의 ‘사쿠란보(さくらんぼ)’에 맞춰 춤추는 영상 유행이다. 국내 인터넷 방송에서는 별풍선을 받으면 엄지손가락만 펴고 귀여운 표정을 짓는 ‘사쿠란보 리액션’으로 퍼졌다. 2020년의 방송 리액션으로 끝나지 않고, 2026년에는 최예나가 한국어 가사로 리메이크해 다시 챌린지가 붙었다.$q$,
  origin = $q$원곡은 2003년에 나왔다. 비즈니스 인사이더 재팬은 2021년 1월 기사에서 유행의 경로를 이렇게 짚었다. 2017년 일본 개그 콤비 ‘냥코스타’가 이 곡으로 개그를 했고, 2018년 2월 배우 이종석이 그 개그를 흉내 낸 틱톡을 올렸다. 2019년 4월에는 김준수가 일본 콘서트에서 이 곡을 불렀고, 같은 달 1일 공식 채널에 커버 영상도 올라왔다.

2020년에는 김준수의 동작을 따라 하는 춤이 아프리카TV BJ들의 리액션이 됐다. 같은 해 12월 유튜브 뮤직 한국 차트 10위에 올랐고, 오오츠카 아이도 한국에서 유행 중이라는 말을 여러 번 들었다며 ‘감사합니다’라고 적었다.

2026년 11월 17일에는 최예나가 리메이크 음원을 냈고, 뮤직비디오에 나온 일본 그룹 큐티스트리트와 챌린지를 함께 찍었다.$q$,
  usage_note = $q$기록 5건 가운데 4건은 2020년 11월부터 2021년 3월 사이에 몰려 있고, 나머지 1건은 2026년 리메이크 홍보다. 인터넷 방송인과 개인은 챌린지 영상을 올렸고, 일본 그룹은 틱톡 해시태그로, 국내 아이돌은 라이브 영상으로 이 곡을 다뤘다.$q$,
  caution = $q$유행의 출발을 한 사람으로 말하면 틀리기 쉽다. 일본 개그, 배우의 틱톡, 가수의 커버, 방송 리액션이 차례로 겹쳤다. 원곡 ‘사쿠란보’와 2026년 최예나의 리메이크도 구분해서 적는다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "‘사쿠란보’ 추면 저도 인싸시켜주나요?", "place": "인터넷 방송인 유튜브 영상 제목", "situation": "유행하는 춤을 따라 추며 끼고 싶다고 말함", "source_url": "https://www.youtube.com/watch?v=Jx3xSs9_W9o", "observed_on": "2020-11-18"}, {"text": "#さくらんぼチャレンジ", "place": "일본 그룹 JO1의 틱톡(비즈니스 인사이더 재팬 보도)", "situation": "일본 아이돌이 해시태그를 달고 참여함", "source_url": "https://www.businessinsider.jp/article/228349", "observed_on": "2021-01-22"}, {"text": "아기상어 사쿠란보 챌린지", "place": "개인 유튜브 영상 제목", "situation": "뒤늦게 챌린지에 참여하며 춤을 춤", "source_url": "https://www.youtube.com/watch?v=ksl22S0RgPY", "observed_on": "2021-02-06"}, {"text": "유정연 사쿠란보", "place": "TWICE 공식 채널 영상 제목", "situation": "아이돌 라이브에서 이 곡을 선보임", "source_url": "https://www.youtube.com/watch?v=pblksDSHWwY", "observed_on": "2021-03-22"}, {"text": "‘사쿠란보’ 챌린지를 촬영한 데 이어", "place": "마이데일리 연예 기사", "situation": "리메이크곡 홍보로 두 팀이 함께 챌린지를 찍음", "source_url": "https://www.mydaily.co.kr/page/view/2026113017455484443", "observed_on": "2026-11-30"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2020,
  source_work_year = 2003,
  meme_first_seen_year = 2018,
  korea_viral_year = 2020,
  content_reviewed_at = now()
where short_id = 'm8nj7cm6';

update public.memes set
  summary = $q$「대장금」 어린 장금이의 “홍시 맛이 나서 홍시라 생각한 것이온데”에서 온 말$q$,
  description = $q$‘그렇게 느껴져서 그렇다고 했을 뿐’이라는 말이다. 장면 속 어린 장금이는 고기에서 난 맛을 답의 근거로 댄다. 확인한 기록 가운데 칼럼 2건과 교육일기 1건은 당연해 보이는 일을 두고 이유를 추궁받는 상황에 이 대사를 가져왔다.$q$,
  origin = $q$MBC 드라마 「대장금」은 2003년 9월 15일 첫 방송을 했다. 정상궁이 음식에 든 재료를 묻자 어린 장금이가 홍시라고 답한다. 어찌 홍시라 생각했느냐는 되물음에 장금이는 고기를 씹을 때 홍시 맛이 났다며 “그냥 홍시 맛이 나서 홍시라 생각한 것이온데”라고 말한다. 정상궁은 생각으로 알아내라 한 자신이 어리석었다고 한다. 이 장면이 몇 회인지는 공식 자료로 확인하지 못했다.

2005년 11월 경향신문은 이 장면으로 기사를 열며 그 음식이 홍시죽순채라고 소개했고, 호텔 한식당들이 ‘대장금’ 요리를 내놓던 상황을 전했다. 이 기사가 옮긴 말은 “홍시 맛이 나서 홍시라 했는데, 왜 홍시냐고 물으시면…”이다. 뒤에 인용한 글에서도 ‘생각한 것이온데’는 ‘하였는데’, ‘라는 것인데’, ‘한 것인데’로 바뀐다.$q$,
  usage_note = $q$기록 5건 가운데 2건은 뻔한 일을 캐묻는 쪽을 탓하는 칼럼이고, 1건은 답이 뻔해 보이는 시험 문항을 두고 따지는 학생들이 이해되지 않는다는 교사의 글이다. 나머지 2건은 말투를 빌린 패러디로, 드라마 「동이」의 어린 연잉군 소개와 성심당의 홍시롤 판매 소식에 쓰였다.$q$,
  caution = $q$상대가 근거를 진지하게 묻는 자리에서 쓰면 설명을 피하는 말이 된다. 2023년 교육일기에서도 글쓴이는 답이 뻔하다고 보고 이 대사를 떠올렸지만, 그 시험 문항은 결국 복수 정답으로 처리됐다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "홍시 맛이 나서 홍시라 하였는데 어째서 홍시냐 하시면 그냥", "place": "텐아시아 「동이」 인물 소개 글", "situation": "드라마 속 어린 연잉군의 천진한 말투를 흉내 냄", "source_url": "https://www.tenasia.co.kr/article/2020012292214", "observed_on": "2010-09-15"}, {"text": "어찌 홍시라 생각했느냐 하시면 그냥 홍시 맛이 나서", "place": "더팩트 기자 칼럼 첫머리", "situation": "답례로 보낸 귤 상자에 다른 것이 들었느냐는 의혹 제기를 비판함", "source_url": "https://news.tf.co.kr/read/ptoday/1737942.htm", "observed_on": "2018-11-12"}, {"text": "홍시 맛이 나서 홍시라는 것인데", "place": "교육언론[창] 교육일기 제목", "situation": "답이 뻔해 보이는 시험 문항을 학생들이 따지는 것이 이해되지 않는다고 함", "source_url": "https://www.educhang.co.kr/news/articleView.html?idxno=1646", "observed_on": "2023-12-17"}, {"text": "홍시 맛이 나서 홍시라고 한 것인데", "place": "아주경제 데스크 칼럼", "situation": "억울한 추궁의 예로 들며 은행권을 향한 독과점 비판에 반박함", "source_url": "https://www.ajunews.com/view/20240216085722252", "observed_on": "2024-02-19"}, {"text": "홍시 맛이 나서 홍시라 하였는데, 어찌 홍시롤이라 하느냐 물으신다면", "place": "성심당 홍시롤 판매 소식(다음 카페가 옮긴 인스타그램 글)", "situation": "새로 파는 홍시롤을 알림", "source_url": "https://m.cafe.daum.net/subdued20club/ReHf/5773954", "observed_on": "2026-11-05"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2003,
  source_work_year = 2003,
  content_reviewed_at = now()
where short_id = 'm9qmrhxz';

update public.memes set
  summary = $q$H.O.T. 1집 후속곡. 털장갑·털모자 차림과 따라 추는 안무로 거듭 재현되는 곡$q$,
  description = $q$'캔디'는 H.O.T.가 1996년 낸 1집의 수록곡이다. 밈으로서 가리키는 것은 노래만이 아니라 그때의 차림과 춤이다. 알록달록한 옷과 털장갑, 털모자 차림이 그 시절을 떠올리게 하는 표시로 쓰인다. 후배 그룹의 커버와 리메이크, H.O.T. 자신이 찍은 광고까지 이 차림이 되풀이됐다.$q$,
  origin = $q$H.O.T.는 1996년 9월 7일 데뷔했다. 1집의 타이틀곡은 학교 폭력을 다룬 '전사의 후예'였고 '캔디'는 그 뒤를 이은 후속곡이다. 음악평론가 임희윤은 2026년 노컷뉴스 30주년 기획에서 이 곡을 장용진이 작사·작곡했다고 짚었다.

옷에도 뒷이야기가 있다. 장우혁은 2013년 1월 tvN 특강 프로그램에서, 원투의 송호범이 속했던 팀의 귀여운 무대 콘셉트를 보고 스타일리스트에게 '캔디' 의상도 비슷한 느낌으로 해 달라고 했다고 밝혔다(Soompi 영문 보도). 활동 때 낀 털장갑과 털모자는 H.O.T.를 대표하는 차림이 됐다.

2018년 10월 잠실 재결합 콘서트에서 다섯 멤버는 그 시절 의상을 재현해 입고 춤을 췄다. 뉴시스는 이 곡의 춤을 '카레이서 춤'과 '망치 춤'이라고 불렀다. 2022년 12월에는 NCT DREAM이 리메이크했고, 2026년 2월에는 H.O.T.가 G마켓 광고에서 옛 옷과 분장을 다시 했다.$q$,
  usage_note = $q$기록 3건은 모두 그때의 춤과 옷을 다시 꺼낸 것이다. 2018년 신인 걸그룹의 커버 영상, 2022년 NCT DREAM의 겨울 리메이크, 2026년 H.O.T. 자신의 광고다. 일상 대화에서 문장처럼 쓴 기록은 찾지 못했다.$q$,
  caution = $q$'캔디'는 1집 타이틀곡이 아니라 후속곡이다. 타이틀곡은 '전사의 후예'였다. '카레이서 춤'과 '망치 춤'은 뉴시스가 쓴 이름이다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "H.O.T.의 ‘캔디’ 안무를 재현했다", "place": "텐아시아 기사", "situation": "신인 걸그룹이 1990년대 뮤직비디오 콘셉트의 커버 영상을 냄", "source_url": "https://www.tenasia.co.kr/article/2018030868714", "observed_on": "2018-03-08"}, {"text": "H.O.T '캔디' 리메이크", "place": "iMBC 연예 기사 제목", "situation": "NCT DREAM이 겨울 스페셜 앨범의 타이틀곡으로 예고", "source_url": "https://enews.imbc.com/News/ViewAmp/367017", "observed_on": "2022-12-02"}, {"text": "recreating their old costumes and makeup", "place": "코리아타임스 영문 기획 기사", "situation": "2026년 2월 광고에서 '캔디' 등의 옛 의상과 분장을 다시 한 일을 전함", "source_url": "https://www.koreatimes.co.kr/entertainment/k-pop/20260908/hot-at-30-how-5-teenagers-helped-build-k-pop", "observed_on": "2026-09-08"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 1996,
  source_work_year = 1996,
  korea_viral_year = 1996,
  content_reviewed_at = now()
where short_id = 'mzgvq8xt';

update public.memes set
  summary = $q$'대~한민국'을 길게 외치고 '짝짝짝 짝짝' 박수를 붙이는 대표팀 응원 구호$q$,
  description = $q$'대~한민국'을 먼저 외치고 박수 다섯 번을 치는 응원이다. 당시 글은 이 박수를 '짝짝짝 짝짝'으로 적었다. 다섯 번을 고르게 치는 것이 아니라 셋과 둘로 나뉜다는 점이 핵심이다. 국가대표 경기를 응원할 때 쓰며, 글에서는 구호만 적어도 거리응원이나 관중석의 함성을 가리키는 말이 된다.$q$,
  origin = $q$누가 언제 처음 만들었는지는 확인하지 못했다. 확인한 가장 이른 기록은 2002년 한일 월드컵 직전의 글이다. 2002년 5월 4일 서울신문에 '붉은 악마' 고문이 쓴 칼럼 '박수 다섯번의 힘'이 실렸다. 글쓴이는 그전까지 경기장에서 '대!한!민!국!'으로 딱딱 끊어 외치는 사람이 많아 아쉬웠는데, 기업 광고 '박수 다섯 번!'이 나간 뒤 '대∼한민국'으로 리듬이 맞기 시작했다고 썼다.

같은 해 6월 16일 서울신문은 SK텔레콤이 월드컵 공식 후원사가 아니어서 '월드컵'이라는 단어를 쓸 수 없었고, 대신 붉은악마의 응원법을 소개하는 광고를 만들었다고 전했다. 영화배우 한석규와 붉은악마가 나온 'Speed 011' 광고다. 기사는 이후 '대∼한민국' 구호가 전 국민의 애창곡이 됐다고 적었다.

월드컵 직후인 7월에는 김지하 시인이 3박과 2박으로 된 이 박자를 태극기의 원리와 연결해 풀이했다는 칼럼도 나왔다. 2004년 아테네 올림픽 때 서울신문 칼럼은 이 구호가 2002년 4강을 계기로 외국인 귀에도 낯설지 않게 됐다고 했고, 2006년 독일 월드컵 때는 라이프치히 경기장의 유럽 팬들이 따라 외쳤다.$q$,
  usage_note = $q$기록 4건은 모두 대표팀이 뛰는 국제대회 응원을 전한 글이다. 2004년 올림픽과 2006·2022·2026년 월드컵까지 이어졌고, 제목이나 본문에 구호를 그대로 적었다.$q$,
  caution = $q$확인한 기록에는 스포츠 응원 밖의 뜻으로 바꿔 쓴 사례가 없었다. 박수를 다섯 번 고르게 치면 원래 박자와 달라지니 '짝짝짝 짝짝'으로 끊어 친다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "‘대∼한민국 짝짝 짝 짝짝!’", "place": "서울신문 칼럼 첫 문장", "situation": "아테네 올림픽 축구 첫 경기 응원 열기를 말하려고", "source_url": "https://www.seoul.co.kr/news/editOpinion/2004/08/13/20040813014003", "observed_on": "2004-08-13"}, {"text": "유럽도 “대~한민국” 한목소리", "place": "스포츠경향 현장 기사 제목", "situation": "독일 월드컵에서 유럽 팬들이 응원에 가세한 장면", "source_url": "https://sports.khan.co.kr/article/200606191116383", "observed_on": "2006-06-19"}, {"text": "“대~한민국” 함성 뒤덮인 광화문 광장", "place": "서울신문 기사 제목", "situation": "카타르 월드컵 때 다시 열린 거리응원을 알리려고", "source_url": "https://m.seoul.co.kr/news/2022/11/24/20221124500260", "observed_on": "2022-11-24"}, {"text": "\"대~한민국 짝짝짝 짝짝\"", "place": "뉴시스 현장 기사", "situation": "북중미 월드컵 체코전 광화문 응원에서 시민이 따라 부른 말", "source_url": "https://www.newsis.com/view/NISX20260612_0003666878", "observed_on": "2026-06-12"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  meme_first_seen_year = 2002,
  korea_viral_year = 2002,
  content_reviewed_at = now()
where short_id = 'n2jxctj2';

update public.memes set
  summary = $q$옆에 선 친구 대신 딴 이름을 댄 사람이 화면이 꺼졌다 켜지면 혼난 모습으로 나오는 숏폼 상황극$q$,
  description = $q$두 사람이 나란히 서서 “친한 친구 이름 대기!”를 외치고 차례로 이름을 댄다. 한 명은 바로 옆 사람 이름만 말하는데 다른 한 명은 계속 딴 이름을 부른다. 화면이 잠깐 어두워졌다가, 딴 이름을 댄 사람이 크게 혼난 듯한 모습으로 나타난다. ‘내 이름을 말하라’고 직접 요구하지 않는데도 압박이 느껴지고, 보여 주지 않은 몇 초를 상상하게 되는 것이 웃음거리다.$q$,
  origin = $q$처음 만든 사람은 확인하지 못했다. 트렌드 뉴스레터 Trend A Word는 2026년 10월 14일 호에서 이 형식이 예전부터 유행하던 것이라고 적으며, 그해 5월에 올라온 쌍둥이 유튜버 뚜아뚜지의 쇼츠와 7월에 올라온 해외 틱톡 영상을 앞선 사례로 들었다. 같은 글에 따르면 NCT 127 도영이 올린 영상은 일주일 만에 667만 뷰를 기록했고, 이후 여러 아이돌이 따라 했다.

걸그룹 공식 유튜브 채널에는 10월부터 12월까지 참여 영상이 이어서 올라왔다. STAYC 공식 채널이 2026년 10월 13일(한국 시간), 리센느 공식 채널이 11월 15일, 베이비몬스터와 트리플에스 공식 채널이 12월 4일에 올렸고, 트리플에스는 12월 8일에도 다른 멤버 조합의 영상을 냈다.$q$,
  usage_note = $q$기록 4건은 모두 걸그룹 공식 채널의 챌린지 쇼츠다. STAYC만 제목을 ‘친한 친구 이름 대기’로 달았고 나머지 3건은 ‘베스트 프렌드 이름 대기’라고 적었다. 영상을 찾을 때는 두 이름을 모두 넣어 보는 편이 낫다.$q$,
  caution = $q$질투를 부풀린 상황극이다. 혼나는 장면을 실제 폭력처럼 찍거나, 진짜 서운함이 있는 친구 사이를 드러내는 데 쓰면 장난으로 읽히기 어렵다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "친한 친구 이름 대기", "place": "STAYC 공식 유튜브 쇼츠 제목", "situation": "멤버 두 사람의 챌린지 참여", "source_url": "https://www.youtube.com/watch?v=JO-EOAQM4qc", "observed_on": "2026-10-13"}, {"text": "베스트프렌드 이름 대기", "place": "리센느 공식 유튜브 쇼츠 제목", "situation": "멤버 원이가 나오는 챌린지 영상", "source_url": "https://www.youtube.com/watch?v=WVYtWUGGZBU", "observed_on": "2026-11-15"}, {"text": "베스트 프렌드 이름 대기", "place": "베이비몬스터 공식 유튜브 쇼츠 제목", "situation": "멤버 루카·아현의 챌린지 참여", "source_url": "https://www.youtube.com/watch?v=geOOB_XQkbA", "observed_on": "2026-12-04"}, {"text": "베스트 프렌드 이름 대기", "place": "트리플에스 공식 유튜브 쇼츠 제목", "situation": "멤버 서연·니엔의 챌린지 참여", "source_url": "https://www.youtube.com/watch?v=fBIMqkobca0", "observed_on": "2026-12-04"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'n3gkrzah';

update public.memes set
  summary = $q$'졌으면 인정해'라는 영어 'Take the L'이 게임 자동번역을 거쳐 춤 유행어가 된 말$q$,
  description = $q$영어 표현 'Take the L'은 '패배를 받아들여라'라는 놀림이다. L은 loss(lose)를 뜻한다. 이 말이 로블록스 게임 안에서 'L을 가져가'라는 어색한 번역으로 나타났고, 그 번역체를 외치며 현실에서 춤추는 영상이 웃음거리가 됐다. 손가락으로 L 자를 만들어 이마에 대는 동작이 따라붙는다. 뜻을 모르고 들으면 '애를 가져가'로 들리기도 한다.$q$,
  origin = $q$동작의 뿌리는 게임 '포트나이트'의 감정 표현 'Take the L'이다. 2018년에는 축구선수 앙투안 그리즈만이 골 세리머니로 따라 해 더 알려졌다.

한국말 'L을 가져가'는 로블록스 쪽에서 나왔다. 크리에이터 권루트는 2026년 12월 뉴스프리존 인터뷰에서, 로블록스 안에서 'Take the L'이 자동번역돼 'L을 가져가'로 뜬 것을 보고 현실에서 추면 웃기겠다고 생각해 영상을 올렸다고 말했다. 번아웃이 와 한 달 반을 쉰 뒤였다고 한다. 뉴스레터 마케팅레시피는 2026년 4월 25일 올린 'RIVALS' 춤 따라 하기 영상을 시작점으로 꼽고, 8월부터 틱톡과 숏폼에서 번졌다고 적었다. 10월에는 배우 박한별이 챌린지 영상을 올렸고, 11월에는 한국환경공단의 패러디 게시물이 이 뉴스레터에 소개됐다. 12월 인터뷰 기사는 학교 운동회에서도 아이들이 챌린지를 즐길 정도라고 전했다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 줄넘기 단체, 댄스 채널, 배우가 춤 챌린지로 따라 한 것이다. 나머지 2건은 말을 바꾼 것으로, 합성 영상은 ‘L을가져가이저’로, 한국환경공단은 '외출할 때 다회용기 가져가'로 고쳐 썼다. 진 사람을 놀리는 본래 뜻으로 쓴 기록은 찾지 못했다.$q$,
  caution = $q$원래는 진 사람을 약 올리는 말이라 속상해하는 상대에게 쓰면 놀림이 된다. 권루트도 공공장소에서 크게 소리 지르는 식의 민폐는 하지 않는다고 선을 그었다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "L을가져가이저", "place": "유튜브 합성 음악(음MAD) 영상 제목", "situation": "‘mesmerizer’ 해시태그를 단 합성 영상에서 두 이름을 합침", "source_url": "https://www.youtube.com/watch?v=_wAOimQdZxE", "observed_on": "2026-09-25"}, {"text": "L을가져가~#권루트챌린지", "place": "세계줄넘기총연맹 유튜브 쇼츠 제목", "situation": "줄넘기 단체가 챌린지를 따라 한 영상을 올림", "source_url": "https://www.youtube.com/watch?v=-9EJSNHu9uw", "observed_on": "2026-10-07"}, {"text": "애? 에? 엘? L 을 가져가", "place": "댄스 채널 ‘춤과제레미’ 유튜브 쇼츠 제목", "situation": "소래포구축제 해시태그를 단 춤 영상에서, 잘못 듣기 쉬운 첫소리를 농담으로 삼음", "source_url": "https://www.youtube.com/watch?v=8QmJoyq8WQY", "observed_on": "2026-10-16"}, {"text": "'L을 가져가' 챌린지", "place": "엑스포츠뉴스 연예 기사", "situation": "배우 박한별이 제주 바닷가에서 춤을 따라 춘 영상을 올렸다고 전하며", "source_url": "https://www.xportsnews.com/article/2208088", "observed_on": "2026-10-16"}, {"text": "외출할 때 다회용기 가져가", "place": "한국환경공단 인스타그램 게시물(마케팅레시피가 소개)", "situation": "다회용기 사용을 권하려고 유행어를 바꿔 씀", "source_url": "https://maily.so/marketingrecipe/posts/2nznjqdmrp5", "observed_on": "2026-11-12"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2018,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'nwrkxzua';

update public.memes set
  summary = $q$이탈리아어 AI 음성과 함께 퍼진, 운동화 신은 세 발 상어 캐릭터의 이름$q$,
  description = $q$뜻이 있는 말이 아니라 리듬으로 부르는 이름이다. 운동화를 신은 세 발 상어라는 말이 안 되는 생김새와 이탈리아어 AI 음성이 붙어 웃음이 된다. 이런 AI 합성 캐릭터 무리를 ‘이탈리안 브레인롯’이라 부른다. 이용자들은 캐릭터끼리 누가 더 센지 따지고, 서로 합쳐 긴 이름의 새 캐릭터를 만들며 논다.$q$,
  origin = $q$확인한 가장 이른 기록은 2025년 1월 틱톡 영상이다. 소리와 상어 그림 가운데 무엇이 먼저였는지는 남은 기록만으로 가리기 어렵다. 밈 사전 노운유어밈은 음성을 처음 올린 계정이 2025년 초 틱톡에서 차단됐고, 1월 8일 무렵에는 다른 이용자들의 영상에 그 소리가 쓰였다고 적었다. CBC 키즈 뉴스가 초기 사례로 든 1월 8일 영상 속 상어는 비둘기 다리를 하고 해변에 서 있었다. 지금 익숙한 나이키 운동화 상어 그림은 1월 13일 또 다른 계정의 게시물로 기록돼 있다. 그 전날에는 장난감이 그 소리를 내는 듯한 영상이 올라왔다.

한국에서 확인한 제작물은 봄부터다. 2025년 4월 마인크래프트 건축 강좌, 5월 종이접기 영상이 올라왔고, 6월에는 넵튠의 게임 ‘무한의 계단’이 한정판 캐릭터로 내놓았다. 9월 한국일보 칼럼은 남대문시장에서 이 상어 키링을 본 이야기를 적었다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 마인크래프트 집짓기와 종이접기 영상의 만들기 소재이고, 1건은 게임 이벤트가 나눠 준 캐릭터다. 나머지 1건은 저품질 AI 콘텐츠를 뜻하는 ‘슬롭’이 올해의 단어로 뽑혔다는 기사 제목이다.$q$,
  caution = $q$처음 퍼진 이탈리아어 음성에는 신과 알라를 향한 욕설이 들어 있다. 아이가 따라 부르는 자리나 학교, 종교를 가진 사람이 있는 곳에서는 음원을 그대로 틀지 말고 캐릭터 이름만 쓰는 편이 낫다.$q$,
  usage_context = $q${"sns": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "‘트랄랄레로 트랄랄라’로 연 2025년", "place": "경향신문 기사 제목", "situation": "한 해의 시작을 대표하는 AI 밈으로 내세움", "source_url": "https://v.daum.net/v/20251216161832352", "observed_on": "2025-12-16"}, {"text": "'트랄랄레로 트랄랄라' 캐릭터 제공", "place": "이데일리 게임 기사 제목", "situation": "게임사가 이벤트 보상 캐릭터로 사용", "source_url": "https://v.daum.net/v/20250613103647745", "observed_on": "2025-06-13"}, {"text": "Italian Brainrot Tralalero Tralala 상어 운동화 접기", "place": "랑쌤미술 유튜브 영상 제목", "situation": "종이접기 소재", "source_url": "https://www.youtube.com/watch?v=OWPmw1LqHp4", "observed_on": "2025-05-13"}, {"text": "트랄랄레로 트랄랄라 종이접기 튜토리얼", "place": "접지용사 유튜브 영상 제목", "situation": "색종이 만들기 소재", "source_url": "https://www.youtube.com/watch?v=VllTMEX55ls", "observed_on": "2025-05-04"}, {"text": "마인크래프트 트랄랄레로 트랄랄라 모양 집짓기", "place": "만두민 유튜브 영상 제목", "situation": "게임 속 건축 소재", "source_url": "https://www.youtube.com/watch?v=MH_QgeR1uOE", "observed_on": "2025-04-26"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2025,
  content_reviewed_at = now()
where short_id = 'py3fd5gq';

update public.memes set
  summary = $q$신날 때 외치는 감탄사. 2000년대에 쓰던 말이 2026년 ‘야르하다’로 돌아왔다$q$,
  description = $q$기분이 좋거나 일이 마음에 들 때 ‘앗싸’, ‘나이스’처럼 외치는 말이다. 2026년에는 ‘-하다’를 붙여 ‘야르하다’, ‘야르한’처럼 좋은 대상을 꾸미는 말로도 쓴다. 야구 호수비든 새로 나온 떡볶이든 마음에 들면 붙는다. 같은 해 4월에는 ‘야르송’이 ‘수능금지곡’이라는 제목을 달고 올라왔다.$q$,
  origin = $q$누가 처음 썼는지는 정해지지 않았다. 배우 봉태규는 2003년 영화 ‘바람난 가족’에서 애드리브로 썼다며 대중매체에서는 자신이 원조라고 주장한다. 2026년 8월 웹 예능 ‘비밀보장’ 예고 기사에도 같은 주장이 실렸다. 기사들이 옮긴 옛 기록으로는 2006년 1월 네이버 오픈사전 등재, 2008년 MBC ‘무한도전’ 창작동요제 특집에서 정형돈이 외친 장면, 2009년 대중문화사전 수록이 있다.

2026년 4월 19일 유튜브에 ‘야르송 [수능금지곡]’이 올라왔고, 6월에는 알람 앱 알라미가 이 노래를 알람음으로 옮겼다. 7월과 9월에는 KBO와 SSG 랜더스의 영상 제목에도 ‘야르’가 붙었다.

9월 말에는 2009년 ‘꽃보다 남자’ 메이킹 영상에서 이민정이 “야르는 알지?”라고 묻는 장면이 다시 돌며 옛말이라는 사실이 화제가 됐다. 이민정은 10월 21일 자기 유튜브에서 20년 전 다 같이 쓰던 말이라 원조라고 불리면 친구들에게 미안하다고 했다.$q$,
  usage_note = $q$기록 6건 가운데 4건은 ‘야르한 호수비’, ‘야르하다’처럼 좋은 것을 꾸미거나 평하는 말이다. KBO, SSG 랜더스, 런닝맨 공식 채널과 신상 음식 영상 제목에 나왔다. 나머지는 게임 기사 제목의 감탄사 1건과 ‘야르송’ 알람 홍보 1건이다.$q$,
  caution = $q$새 유행어로 아는 사람과 학창 시절 말로 아는 사람이 함께 있다. 누가 원조라고 단정하면 틀리기 쉽다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "야르한 올스타다 야르렁 같이 보자", "place": "KBO 공식 유튜브 영상 제목", "situation": "올스타전 하이라이트를 신나게 소개", "source_url": "https://www.youtube.com/watch?v=sTfR47vhr7k", "observed_on": "2026-07-20"}, {"text": "야르한 호수비와 야르한 적시타", "place": "SSG랜더스 공식 유튜브 영상 제목", "situation": "좋은 수비와 타격을 칭찬", "source_url": "https://www.youtube.com/watch?v=S9btjK8uBeE", "observed_on": "2026-09-02"}, {"text": "야르한추격이다야르렁숨어봐라", "place": "SBS '런닝맨' 공식 채널 영상 제목", "situation": "예능 추격 장면을 꾸밈", "source_url": "https://www.youtube.com/watch?v=lmcGgvDAHVQ", "observed_on": "2026-08-13"}, {"text": "야르송 알람", "place": "알람 앱 알라미 유튜브 영상 제목", "situation": "유행 노래를 자사 알람음으로 홍보", "source_url": "https://www.youtube.com/watch?v=c2AbasThk3A", "observed_on": "2026-06-18"}, {"text": "카카오게임즈~ 날! \"야르\"", "place": "이코노믹리뷰 게임 기사 제목", "situation": "5월 게임 이벤트의 들뜬 분위기", "source_url": "https://cp.news.search.daum.net/p/177357661", "observed_on": "2026-05-06"}, {"text": "엽떡 더 착한 맛 야르하다", "place": "유튜브 신상 리뷰 영상 제목", "situation": "새로 나온 음식을 좋게 평함", "source_url": "https://www.youtube.com/watch?v=if2Oh6JZ1w4", "observed_on": "2026-09-20"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  meme_first_seen_year = 2006,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'qpgnpt7m';

update public.memes set
  summary = $q$이어폰을 두고 왔다는 친구에게 주변 사람이 직접 노래를 불러 주는 숏폼 상황극$q$,
  description = $q$이어폰을 두고 온 사람 앞에서 친구나 일행이 음악 앱을 대신해 직접 노래를 불러 주는 상황극이다. 도와주겠다는 마음은 진짜인데, 도움받는 사람이 원한 것과는 거리가 있다는 데서 웃음이 난다. 유튜브의 한 모음 영상 설명은 친구들이 재생목록을 통째로 대신해 주기로 한 것이라고 풀었고, 사람들 앞에서 음정이 빗나간 채 부르는 노래와 과장된 공연을 웃음거리로 꼽았다.$q$,
  origin = $q$처음 올린 사람은 찾지 못했다. 확인한 가장 이른 기록은 2026년 5월 19일 유튜브에 올라온 ‘I Forgot My Airpods I Got You’ 상위 5개 모음이다. 모음 영상이 나왔으니 형식 자체는 그전부터 돌았다고 볼 수 있다. 5월 28일에도 같은 형식의 순위 영상이 올라왔고, 5월 30일에는 비행기를 타기 전에 이어폰이 없다는 것을 안 커플의 영상이 게시됐다.

6월에는 밴드 데이브레이크가 “에어팟 안 가져 왔을 때”라는 제목으로, 그룹 에이티즈가 6월 29일 영어 제목 “When you forgot your Airpods”로 공식 채널에 올렸다. 8월에는 엔하이픈이, 10월에는 그룹 JX가 공연 안내 영상에 같은 상황을 제목으로 달았다.

인스타공백닷컴은 해외 틱톡의 POV 형식에서 유래했고 2026년 여름 휴가철에 다시 유행했다고 설명하지만, 그보다 앞선 시작 시점은 확인하지 못했다.$q$,
  usage_note = $q$기록 8건은 모두 영상 제목이고, 6건이 ‘POV’를 앞에 붙여 그 상황의 당사자가 된 것처럼 적었다. 4건은 데이브레이크, 에이티즈, 엔하이픈, JX처럼 가수 채널이고, 나머지는 커플 채널, 하와이 폐기물 수거 업체, RedeemerU, 개인 채널이다. 영상 내용이 아니라 제목과 게시일만 확인했다.$q$,
  caution = $q$조용해야 하는 버스나 도서관에서 그대로 따라 하면 주변에 소음이 된다. 바로 옆에서 노래를 부르는 장난은 상대가 받아 줄 사이인지 먼저 살핀다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "POV: You forgot your AirPods before a long flight", "place": "커플 채널 쇼츠 제목", "situation": "긴 비행을 앞두고 이어폰이 없는 상황극", "source_url": "https://www.youtube.com/watch?v=16OBjP7l1XM", "observed_on": "2026-05-30"}, {"text": "POV. 에어팟 안 가져 왔을 때", "place": "밴드 데이브레이크 공식 채널 쇼츠 제목", "situation": "밴드가 상황극 형식으로 올린 영상", "source_url": "https://www.youtube.com/watch?v=Ux42Nk7BjtQ", "observed_on": "2026-06-08"}, {"text": "POV : When you forgot your Airpods", "place": "그룹 에이티즈 공식 채널 쇼츠 제목", "situation": "아이돌이 참여한 상황극", "source_url": "https://www.youtube.com/watch?v=o9WGjm-RcR4", "observed_on": "2026-06-29"}, {"text": "I forgot my earphones", "place": "그룹 엔하이픈 채널 쇼츠 제목", "situation": "이어폰을 잊은 상황을 곡 홍보 태그와 함께 올림", "source_url": "https://www.youtube.com/watch?v=n7rNK5tT9RM", "observed_on": "2026-08-21"}, {"text": "POV: when you forget your AirPods…", "place": "하와이 폐기물 수거 업체 채널 쇼츠 제목", "situation": "업체 태그를 달아 같은 제목 틀을 씀", "source_url": "https://www.youtube.com/watch?v=2o2VDohESx4", "observed_on": "2026-09-21"}, {"text": "POV : 에어팟 안 가져왔을 때", "place": "그룹 JX 채널 쇼츠 제목", "situation": "공연 안내와 함께 올린 상황극", "source_url": "https://www.youtube.com/watch?v=gGqPx-kxqPg", "observed_on": "2026-10-05"}, {"text": "POV: You Forgot Your AirPods", "place": "RedeemerU 채널 쇼츠 제목", "situation": "친구가 배경음악을 대신해 주는 공부 시간 상황", "source_url": "https://www.youtube.com/watch?v=TFf_PIpSJpo", "observed_on": "2026-10-07"}, {"text": "When you forgot your AirPods", "place": "개인 채널 쇼츠 제목", "situation": "같은 영어 문구를 제목으로 씀", "source_url": "https://www.youtube.com/watch?v=EV6DMhKrcnk", "observed_on": "2026-11-19"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'qwgxkeva';

update public.memes set
  summary = $q$블랙핑크 지수가 무대 전 함성을 부탁한 ‘Louder’를 들리는 대로 적은 말$q$,
  description = $q$영어 Louder(더 크게)를 귀에 들린 대로 옮긴 말이다. 뜻은 원래 말 그대로 ‘더 크게’인데, 웃긴 지점은 소리에 있다. 스타뉴스는 ‘라우더’보다 ‘라우럴’에 가깝게 들리는 발음과, 화려한 무대와 달리 담담하게 던진 말투가 웃음을 자아냈다고 전했다. 뉴스레터 트렌드어워드는 무표정으로 ‘라우럴.’ 한마디만 던지는 용례를 들었다. 곡 제목은 ‘ADDICTED’이고 ‘라우럴’은 노래 이름이 아니다.$q$,
  origin = $q$2026년 11월 8일 SBS ‘인기가요’에서 블랙핑크 지수가 ‘ADDICTED’ 무대를 시작하기 전에 관객에게 외친 말이다. 같은 날 팬들의 긴 환호 뒤에 “지수: 라우럴”이라고 적은 영상 글이 올라왔다.

지수도 바로 받았다. 11월 10일 퍼진 SNS 스토리 캡처에는 무대 사진 옆 말풍선에 ‘ㄹㅏ우럴’이 적혀 있었다. 첫 글자를 자음과 모음으로 풀어 쓴 표기다. 11월 18일에는 ‘소리가 작다’는 글과 함께 같은 무대 사진을 올렸다.

방송사 SBS의 계정과 넷플릭스 코리아도 가세했다. 넷플릭스는 여름에 유행한 ‘라을라’(하품할 때 나는 소리를 흉내 낸 말)에 빗대 “라을라의 시대가 가고 라우럴의 시대가 왔다”고 적었다. 12월 22일 이투데이는 2026년 유행어를 정리한 기사 부제에 ‘라우럴’을 올렸다.$q$,
  usage_note = $q$기록 5건 가운데 3건은 넷플릭스, SBSNOW 계정, 유튜브 쇼츠가 지수나 프로그램을 알리는 말로 썼다. 나머지는 함성과 짧은 한마디를 대비한 영상 글 1건과, 지수가 무대 사진에 직접 붙인 말풍선 1건이다. 5건 모두 지수와 관련된 글이다.$q$,
  caution = $q$유래를 모르면 노래 제목으로 오해하기 쉽다. 지수의 스토리 캡처가 퍼졌을 때도 ‘라우럴’이 무슨 뜻인지 묻는 댓글이 있었다. 발음을 조롱하는 말로는 쓰지 않는 편이 낫다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "지수: 라우럴", "place": "SNS 영상 글(OSEN 기사)", "situation": "함성과 짧은 대답을 대비시킴", "source_url": "https://www.koreadaily.com/article/20261110154828138", "observed_on": "2026-11-10"}, {"text": "ㄹㅏ우럴", "place": "지수 SNS 스토리(위키트리 기사)", "situation": "본인이 무대 사진에 말풍선으로 붙임", "source_url": "https://www.wikitree.co.kr/articles/1173997", "observed_on": "2026-11-12"}, {"text": "1일 1라우럴하러 오세요", "place": "넷플릭스 코리아 게시물(머니투데이 기사)", "situation": "프로그램을 보러 오라는 홍보", "source_url": "https://www.mt.co.kr/entertainment/2026/11/13/2026111315321533678", "observed_on": "2026-11-13"}, {"text": "지수 왔다 얘들아 소리 지르자 라우럴", "place": "SBSNOW 계정 글(마이데일리 기사)", "situation": "함성을 끌어내는 구호", "source_url": "https://www.mydaily.co.kr/page/view/2026111317565332309", "observed_on": "2026-11-14"}, {"text": "알바생 지수 왔다 라우럴!", "place": "유튜브 쇼츠 제목", "situation": "예능에 출연한 지수를 알리는 감탄사", "source_url": "https://www.youtube.com/shorts/iEoPfgl2UXA", "observed_on": "2026-11-26"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'qzn5gs9f';

update public.memes set
  summary = $q$개그콘서트 ‘봉숭아학당’ 경비 아저씨 장동민이 어떤 일이든 만만하게 말하던 유행어$q$,
  description = $q$‘그까이꺼’는 ‘그까짓 거’의 충청도식 말투다. 경비 아저씨는 앵커도 디자이너도 한의사도 “대충” 하면 되는 일이라고 큰소리쳤다. 대단해 보이는 직업과 일도 한마디로 별것 아니게 만드는 허풍이다. 2005년 4월 레이디경향은 국회의원과 수능을 소재로 한 풍자도 소개했다.$q$,
  origin = $q$KBS 2TV ‘개그콘서트’의 ‘봉숭아학당’에서 장동민이 연기한 경비 아저씨의 말이다. 장동민은 2004년 KBS 공채 19기로 들어왔고, 2006년 4월 9일 방송을 끝으로 이 역을 그만뒀다. 당시 연합뉴스는 2004년 10월 이후 1년 반 만이라고 적었다. KBS 공식 채널에는 2005년 10월 16일 311회 분량이 ‘그까이거 대~충~!’이라는 제목으로 올라와 있다.

장동민은 2005년과 2011년에 이 말이 아버지의 말버릇에서 왔다고 했다. 다만 예로 든 문장은 때마다 다르다. 2005년 4월 잡지에서는 고등학생 때 들은 “공부 그까이꺼 대충 하고 자라”였고, 같은 해 12월 신문에서는 광고 이야기였으며, 2011년 방송에서는 비빔밥 이야기였다. 12월 인터뷰에 따르면 그가 친구들에게 “의사 그까이꺼 대충하면 되지”라고 한 말이 재미있다는 반응을 얻어 코너에 쓰게 됐다.

2005년 12월 24일 KBS 연예대상에서 그는 코미디 부문 우수상을 받았다. 2017년 ‘개그콘서트’ 900회 특집으로 ‘봉숭아학당’이 다시 열렸을 때도 경비 아저씨로 나왔다.$q$,
  usage_note = $q$기록 7건 가운데 4건은 스포츠 기사 제목이다. 멀티골, 까다로운 골프 코스, 거친 판정, 큰 벌금을 별것 아니라는 듯 말할 때 썼다. 나머지는 땅 살 돈을 모으자는 칼럼 제목, AI 연재 이름, 대충 넘기려는 태도를 경고한 북핵 칼럼이다.$q$,
  caution = $q$남의 직업이나 고생에 붙이면 그 일을 얕잡는 말로 들릴 수 있다. 표기는 ‘그까이꺼’와 ‘그까이거’가 함께 쓰인다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "'그까이꺼' 사버릴까요?", "place": "한겨레21 칼럼 제목", "situation": "우토로 땅을 살 돈을 모으자고 제안", "source_url": "http://v.daum.net/v/20050520061522977", "observed_on": "2005-05-20"}, {"text": "손흥민 멀티골 '그까이꺼~뭐~'", "place": "한국경제TV 기사 제목", "situation": "선수가 두 골을 거뜬히 넣었다고 표현", "source_url": "http://v.daum.net/v/20150918225608235", "observed_on": "2015-09-18"}, {"text": "'링크스 코스? 그까이꺼' 태극낭자", "place": "뉴시스 골프 기사 제목", "situation": "까다로운 코스에서도 우승을 노림", "source_url": "http://v.daum.net/v/20170802073010625", "observed_on": "2017-08-02"}, {"text": "“비핵화 그까이꺼 대충…”", "place": "동아일보 칼럼", "situation": "대충 넘기려는 태도는 통하지 않는다는 경고", "source_url": "http://v.daum.net/v/20180324030119279", "observed_on": "2018-03-24"}, {"text": "[김영욱의 `AI 그까이꺼`]", "place": "디지털타임스 연재 칼럼 이름", "situation": "인공지능 서비스를 직접 써 보는 연재의 이름", "source_url": "http://v.daum.net/v/20240304160117852", "observed_on": "2024-03-04"}, {"text": "'하드콜? 그까이꺼, 뚫으면 되지'", "place": "스포츠조선 농구 기사 제목", "situation": "거친 판정 기준을 빠른 공격으로 넘겠다는 대처", "source_url": "http://v.daum.net/v/20241024060410056", "observed_on": "2024-10-24"}, {"text": "'7천만원 벌금? 그까이꺼!'", "place": "마니아타임즈 NBA 기사 제목", "situation": "큰 벌금도 고액 연봉자에게는 가볍다는 뜻", "source_url": "http://v.daum.net/v/20241126065344272", "observed_on": "2024-11-26"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2004,
  source_work_year = 2004,
  meme_first_seen_year = 2004,
  korea_viral_year = 2005,
  content_reviewed_at = now()
where short_id = 'ra86attn';

update public.memes set
  summary = $q$‘곧 감’을 ‘곶감’으로 바꾼 “미안, 이제 곶감”에 맞춰 짧게 춤추는 2026년 가을 숏폼$q$,
  description = $q$“곧 간다”를 줄인 ‘곧 감’은 소리 내면 말린 감 ‘곶감’처럼 들린다. 약속에 늦은 사람이 사과하다 말고 과일 이름을 내미는 것이 웃음거리다. 이 말에 맞춰 짧은 춤을 추면 곶감 챌린지가 된다. 뉴스레터 Trend A Word는 늦어서 미안하지만 곧 가겠다는 뜻을 곶감에 빗댄 말이라고 풀었다.$q$,
  origin = $q$크리에이터 왜요쌤의 유튜브 채널에 2026년 10월 26일 ‘곶감 챌린지’ 쇼츠가 올라왔다. 확인한 영상 가운데 가장 이르다. 바로 다음 날에는 리믹스를 하면 찾아가 구독하겠다는 제목의 영상을 올려 참여를 불렀다. Trend A Word에 따르면 그해 초 ‘윤정아’ 챌린지로 화제가 된 채널이다.

11월 9일 엔믹스 공식 채널이 릴리와 지우의 영상을 ‘미안 이제 곶감’이라는 제목으로 올렸고, 11월 19일에는 같은 뉴스레터가 유행을 다뤘다.

12월에는 진짜 곶감과 만났다. 12월 5일 왜요쌤 채널에 ‘곶감 축제 이제 곶감’이라는 제목으로 2027 상주곶감축제를 알리는 영상이 올라왔다. 데일리한국은 12월 24일 기사에서 SNS를 활용한 곶감챌린지 영상의 누적 조회수가 21일 기준 28만 회를 넘었다고 전했다.$q$,
  usage_note = $q$기록 4건 가운데 3건은 엔믹스와 버튜버 두 채널의 챌린지 참여이고, 1건은 상주곶감축제 홍보다. 참여 영상은 ‘미안 이제 곶감’을 제목에 쓰고, 축제 영상은 ‘미안’을 빼고 ‘이제 곶감’만 남겼다.$q$,
  caution = $q$‘곧 감’은 도착 시각을 알려 주지 않는다. 이미 오래 기다린 사람에게는 사과나 도착 예정 시각 없이 이 말만 보내지 않는 편이 낫다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "미안 이제 곶감", "place": "엔믹스 공식 유튜브 쇼츠 제목", "situation": "릴리·지우의 챌린지 참여", "source_url": "https://www.youtube.com/watch?v=wk_KNLjprSg", "observed_on": "2026-11-09"}, {"text": "미안 이제 곶감", "place": "버튜버 유즈하쿠로 유튜브 쇼츠 제목", "situation": "챌린지 커버 영상", "source_url": "https://www.youtube.com/watch?v=fi2QaqoeGEE", "observed_on": "2026-11-11"}, {"text": "곶감 축제 이제 곶감", "place": "왜요쌤 유튜브 쇼츠 제목", "situation": "2027 상주곶감축제에 오라는 홍보", "source_url": "https://www.youtube.com/watch?v=_JfIeFfPTPI", "observed_on": "2026-12-05"}, {"text": "타비도 미안 이제 곶감!", "place": "버튜버 아라하시 타비 유튜브 쇼츠 제목", "situation": "챌린지 참여", "source_url": "https://www.youtube.com/watch?v=-3sZ5yXAP0Q", "observed_on": "2026-12-07"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'rqjcm7af';

update public.memes set
  summary = $q$1997년 농심 생생우동 광고에서 김현주가 국물을 마시고 한 말$q$,
  description = $q$뜨거운 국물을 마시고 맛을 더 설명하지 않고 ‘끝내준다’ 한마디로 감탄하는 말이다. 기사들은 ‘끝~내줘요’처럼 ‘끝’을 길게 늘여 적기도 한다. 국물만 있으면 어묵, 짬뽕, 된장국 어디에나 붙는다. ‘국물’ 자리를 바꾼 ‘연기가 끝내줘요’도 있지만, 확인한 2건은 모두 광고에 나온 김현주를 두고 한 말이다.$q$,
  origin = $q$농심 생생우동 TV 광고에서 나왔다. 농심기획 유튜브 채널에는 ‘생생우동 1997 11 09’라는 제목의 광고 영상이 있다. 이 날짜가 첫 방영일인지는 확인하지 못했지만, 2015년 스포츠조선과 2024년 매일경제도 김현주의 광고를 1997년으로 적었다. 비즈워치에 따르면 김현주는 그때 무명 탤런트였고 이 광고로 얼굴을 널리 알렸다.

2001년 12월 경남신문은 우동 조리법 기사를 열며 이 말을 ‘유명한 CF 카피’라고 불렀다. 비즈워치는 사람들이 맛있는 국물을 마시면 장소를 가리지 않고 “국물이, 국물이 끝~내줘요” 하고 외쳤고, 생생우동 광고에도 이 말이 계속 실렸다고 전했다. 2003년에는 조여정이 새 모델이 됐다.

정작 김현주는 한동안 이 말이 반갑지 않았다. 2024년 10월 유튜브 ‘살롱드립2’에서 해 달라는 요청이 많을 때는 불편했지만, 지나고 보니 더 즐기지 못한 것이 아쉽다고 말했다.$q$,
  usage_note = $q$기록 7건 가운데 5건은 우동, 짬뽕, 된장국, 어묵, 겨울 축제 음식의 국물 맛을 내세운다. 나머지 2건은 ‘연기가 끝내줘요’로 바꾼 말이다. 2011년 예능에서는 나이를 숨긴 것을 놀린 농담이었고, 2026년 기사 제목에서는 배우 김현주의 연기를 칭찬했다.$q$,
  caution = $q$배우 본인이 요청이 잦을 때는 불편했다고 밝힌 말이다. 김현주를 만나도 따라 해 달라고 조르지 않는 편이 좋다. 광고 영상과 장면을 가져다 쓸 때는 저작권과 초상권을 확인한다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "『국물이... 끝~내줘요!』", "place": "경남신문 생활 기사", "situation": "우동 조리법을 소개하며 첫 문장에 인용함", "source_url": "https://knnews.co.kr/news/articleView.php?idxno=314192", "observed_on": "2001-12-13"}, {"text": "\"연기가 끝내줘요\"", "place": "예능 방송을 전한 뉴스엔 기사", "situation": "유세윤이 나이를 숨긴 것을 ‘연기’라고 부르며 김현주를 놀림", "source_url": "http://v.daum.net/v/20110602083111510", "observed_on": "2011-06-02"}, {"text": "이연복 '완소짬뽕', 국물이 끝~내줘요", "place": "조선비즈 기사 제목", "situation": "방송에 나온 짬뽕 맛을 내세움", "source_url": "http://v.daum.net/v/20150331140518305", "observed_on": "2015-03-31"}, {"text": "\"뜨끈한 국물이 끝내줘요~\" 바지락된장국", "place": "머니투데이 요리 기사 제목", "situation": "집에서 끓이는 된장국을 권함", "source_url": "http://v.daum.net/v/20181018141402531", "observed_on": "2018-10-18"}, {"text": "고현정, 간식차 어묵 먹방…\"국물이 끝내줘요\"", "place": "뉴시스 연예 기사 제목", "situation": "촬영장 간식차 어묵을 맛보는 모습을 전함", "source_url": "http://v.daum.net/v/20241018041014783", "observed_on": "2024-10-18"}, {"text": "[시선★피플] “연기가 끝내줘요”", "place": "시선뉴스 인물 기사 제목", "situation": "배우 김현주의 연기를 칭찬함", "source_url": "https://cp.news.search.daum.net/p/183766044", "observed_on": "2026-11-02"}, {"text": "“빨간 국물, 국물이 끝내줘요”", "place": "매일경제 축제 소개 기사 제목", "situation": "겨울 음식 축제를 알림", "source_url": "http://v.daum.net/v/20261129172117369", "observed_on": "2026-11-29"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 1997,
  source_work_year = 1997,
  content_reviewed_at = now()
where short_id = 'rst6agpj';

update public.memes set
  summary = $q$공항에서 외국인 관광객이 번역 화면으로 바나나맛우유 양보를 청했다는 사연에서 나온 말$q$,
  description = $q$너는 언제든 먹을 수 있으니 이번 것은 내게 달라는 부탁이다. 반박하기 어려운 논리를 번역기 문장으로 곧장 내민 점이 웃음거리가 됐고, 부탁을 받은 사람이 흔쾌히 우유를 건네면서 훈훈한 이야기가 됐다. 기사 제목으로 알려진 문장은 사연에 나온 화면 문장과 조금 다르다. 기사마다 ‘먹잖아요’, ‘마시잖아’, ‘넌 언제든 먹잖아’로 조금씩 다르게 적었다.$q$,
  origin = $q$2026년 10월 24일, 한 시민이 SNS에서 인천공항 편의점의 바나나맛우유 사진 게시물을 보고 예전 일을 댓글로 적었다. 그곳에서 ‘뚱바’(단지 모양 바나나맛우유)를 사려는데 한 외국인 관광객이 툭툭 건드린 뒤 휴대전화를 보여 줬다는 내용이다. 머니투데이가 옮긴 화면 문장은 “너는 한국인이니까 언제든 먹을 수 있으니 나에게 양보해 줄래?”다. 연합뉴스는 해외에 살아 단지 모양 우유를 자주 접하기 어렵다는 관광객의 부탁이었다고 전했다.

댓글은 ‘좋아요’ 약 1만2000개를 받았고, 빙그레가 작성자를 찾아 ‘명예 앰배서더’ 상장과 기념품을 보냈다. 상장에는 “외국인의 과감한 요청에 기꺼이 양보하는 투철한 희생정신”이라는 문구가 들어갔다. 확인한 보도는 11월 13일부터이고, KBS는 11월 15일에 소개했다.

11월 16일 빙그레는 바나나맛우유를 양보하거나 선물한 사연을 30일까지 공식 인스타그램 댓글로 받아 10명을 뽑는 행사를 시작한다고 밝혔다.$q$,
  usage_note = $q$다른 물건이나 상황에 바꿔 쓴 공개 기록은 아직 찾지 못했다. 확인한 것은 사연을 전한 기사와 영상, 빙그레의 답례와 사연 공모뿐이라, 널리 굳은 유행어라고 말하기는 이르다.$q$,
  caution = $q$이 말은 부탁하는 쪽의 말이다. 사연은 상대가 흔쾌히 받아 준 덕에 좋게 끝났으므로, 양보를 당연한 것처럼 요구하면 뜻이 달라진다. 댓글 작성자는 일반인이니 신상을 찾거나 옮기지 않는다.$q$,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'tj5rze52';

update public.memes set
  summary = $q$2011년 성탄절, 런닝맨 멤버 7명이 서로 다른 초능력을 받고 겨룬 74회$q$,
  description = $q$이름표 뜯기 예능에 ‘초능력’이라는 규칙을 얹은 회차를 가리킨다. 공간을 지배하고, 시간을 되돌리고, 앞일을 내다보는 식의 능력이 하나씩 주어져 반전이 거듭되는 추격전이 됐다. OSEN은 ‘공간을 지배하는 자!’ 같은 주문이 손발을 오그라들게 했다고 적었다. TheTVDB에 적힌 회차 제목은 ‘메리메리 크리스마스 특집’이고, ‘초능력자 편’은 내용을 따서 부르는 이름이다.$q$,
  origin = $q$2011년 12월 25일 SBS ‘런닝맨’ 74회로 방송됐다. 방송 소개문에는 7명에게 7가지 초능력을 주고 ‘제2대 최강자’를 가린다고 적혀 있다. OSEN에 따르면 앞선 1대 최강자전에서 이긴 개리가 2대에서도 우승해 크리스마스 선물로 유럽 여행권을 받았다.

같은 설정은 다시 돌아왔다. 2017년 1월 29일에는 ‘라스트 최강자전’이 방송돼 하하가 ‘시간 지배자’로 나왔다. 2020년 6월 26일 옛 예능을 올리는 SBS 유튜브 채널이 74회 영상을 ‘초능력 대전 2011 오리지널’이라는 제목으로 올렸고, 이틀 뒤인 6월 28일 본방송은 10주년을 기념해 시청자가 다시 보고 싶은 특집으로 고른 초능력자전을 내보냈다.$q$,
  usage_note = $q$멤버마다 다른 능력을 주고 겨루는 이 형식을 2016년 OSEN은 ‘초능력 레이스’, 2020년 파이낸셜뉴스는 ‘초능력자전’이라고 적었다. 찾은 자료는 방송을 돌아보거나 결과를 전한 기사와 다시 올린 영상뿐이고, 다른 일에 빗대 쓴 기록은 확인하지 못해 사용 예는 싣지 않는다.$q$,
  caution = $q$초능력 회차는 여러 번이라 ‘초능력 특집’만으로는 어느 편인지 갈린다. 74회를 뜻하면 2011년 크리스마스 편이라고 밝힌다. 2017년과 2020년에도 같은 설정의 편이 있어 장면을 섞어 말하기 쉽다.$q$,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2011,
  source_work_year = 2011,
  content_reviewed_at = now()
where short_id = 'u5w3wz3t';

update public.memes set
  summary = $q$2026년 10월 테슬라 로드스터의 공중회전 시연을 브랜드와 누리꾼이 흉내 낸 유행$q$,
  description = $q$경사로를 타고 솟아 한 바퀴 도는 로드스터의 장면에 다른 것을 끼워 넣는 놀이다. 차 자리에 피자, 밥솥, 장독대, 게이밍 마우스를 올려 ‘우리 것도 난다’고 말한다. 누리꾼은 생성형 AI로 꽉 막힌 도로, 주차, 배달 같은 생활 장면을 날려 보냈다. 반대로 네 바퀴를 땅에 둔다고 받아친 자동차 회사도 있었다. 웃음은 먼 미래의 기술을 퇴근길과 톨게이트 요금 같은 지금의 사정에 붙이는 데서 나온다.$q$,
  origin = $q$테슬라는 2026년 10월 15일(현지시각) 미국 텍사스주 맥그레거의 스페이스X 시험장에서 2세대 로드스터를 공개했다. 트랙 끝에서 떨어져 나와 몸을 뒤집어 착지하고, 두 번째 시연에서는 차 5대를 뛰어넘었다. 국내 보도에 따르면 시연은 통제된 시험장에서 사람이 타지 않은 채 했고, 양산은 2028년부터 계획돼 있다.

바로 다음 날부터 브랜드 게시물이 나왔다. 맥도날드 체코는 16일(현지시각) 뒤집힌 트랙 끝에 매달린 드라이브스루 가상 사진을 올렸다. 이케아 대만도 수건으로 세운 트랙에 장난감 차를 올린 사진을 게시했고, MBC는 이케아의 밥솥 광고도 소개했다.

재경일보에 따르면 국내에서는 18일부터 합성 콘텐츠가 잇따랐다. 온라인 커뮤니티에는 교통사고 전문 채널 ‘한문철TV’ 제보 형식의 이미지가 올라왔고, 배달, 광역버스, 톨게이트를 소재로 한 것도 나왔다. 전남광주통합특별시는 장독대가 김치를 뿜으며 경사로를 오르는 광주김치축제 홍보 영상을 냈다.$q$,
  usage_note = $q$기록 7건 가운데 4건은 맥도날드 체코, 이케아 대만, MINI, 볼보의 게시물이고, 볼보는 거꾸로 네 바퀴를 땅에 두겠다고 맞받았다. 나머지 3건은 국내에서 나온 김치축제 홍보 영상, 막힌 도로 위를 나는 가상 영상, ‘차가 하늘을 날면 받아 주겠다’는 문자를 지어낸 연애 농담이다.$q$,
  caution = $q$누리꾼의 비행 장면은 대부분 AI로 만든 가상 영상이다. 실제 주행처럼 퍼뜨리지 않는다. 공개된 시연은 시험장 안의 무인 시연이어서 도로에서 날 수 있다는 근거가 아니다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "곧 이뤄질 듯", "place": "맥도날드 체코 인스타그램(세계일보 보도)", "situation": "뒤집힌 드라이브스루 가상 사진에 붙임", "source_url": "https://www.segye.com/newsView/20261018512762", "observed_on": "2026-10-18"}, {"text": "All vehicles have undergone safety testing", "place": "이케아 대만 게시물(Marketing-Interactive 보도)", "situation": "장난감 차 트랙을 진지한 자동차 광고처럼 소개함", "source_url": "https://www.marketing-interactive.com/from-flying-mice-to-grounded-volvos-brands-react-to-tesla-s-flying-car", "observed_on": "2026-10-19"}, {"text": "Flying solo since 1959. Nice to have company", "place": "MINI 게시물(Marketing-Interactive 보도)", "situation": "옛날에 공중에 뜬 자기 차 사진으로 맞받음", "source_url": "https://www.marketing-interactive.com/from-flying-mice-to-grounded-volvos-brands-react-to-tesla-s-flying-car", "observed_on": "2026-10-19"}, {"text": "Down to Earth. Since 1927.", "place": "볼보 게시물(Marketing-Interactive 보도)", "situation": "네 바퀴를 땅에 둔다는 반대 농담", "source_url": "https://www.marketing-interactive.com/from-flying-mice-to-grounded-volvos-brands-react-to-tesla-s-flying-car", "observed_on": "2026-10-19"}, {"text": "2026 광주김치축제", "place": "전남광주통합특별시 인스타그램 영상(연합뉴스 기사)", "situation": "장독대를 띄워 지역 축제를 알림", "source_url": "https://www.newstong.co.kr/view3.aspx?seq=14759606", "observed_on": "2026-10-21"}, {"text": "자동차가 하늘 날게 되는 날 그때 받아줄게", "place": "인스타그램의 문자메시지 형식 패러디 이미지(연합뉴스 기사)", "situation": "하늘을 나는 차가 나오면 고백을 받아 주겠다는 대화를 지어낸 연애 농담", "source_url": "https://www.newstong.co.kr/view3.aspx?seq=14759606", "observed_on": "2026-10-21"}, {"text": "강남 하늘길 개통", "place": "유튜브 영상 자막(연합뉴스 기사)", "situation": "막히는 도로를 날아다니는 가상 장면", "source_url": "https://www.newstong.co.kr/view3.aspx?seq=14759606", "observed_on": "2026-10-21"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'ujgvhuha';

update public.memes set
  summary = $q$AI가 만든 동물·사물 합성 캐릭터에 이탈리아풍 이름과 음성을 붙인 2025년의 밈 묶음$q$,
  description = $q$AI로 동물과 사물을 아무렇게나 합친 캐릭터에 이탈리아풍 이름과 기계 음성 내레이션을 붙인 영상 밈이다. 나이키 운동화를 신은 상어 '트랄랄레로 트랄랄라', 방망이를 든 통나무 '퉁퉁퉁 사후르'가 대표적이다. CBC에 따르면 이름은 이탈리아어처럼 들릴 뿐 뜻 없는 말이고, 내레이션에는 실제 이탈리아어 낱말이 쓰인다. ‘퉁퉁퉁 사후르’처럼 인도네시아에서 갈라져 나온 캐릭터도 있다. 말이 안 되는 것 자체가 웃음거리이고, 캐릭터끼리 싸우면 누가 이길지 진지하게 따지는 영상도 많다.$q$,
  origin = $q$노우유어밈에 따르면 2025년 1월 초 틱톡에 '트랄랄레로 트랄랄라'가 올라오면서 시작됐고, 그 음성을 처음 올린 계정은 뒤에 정지됐다. 다만 정확한 시작은 알려지지 않았다고 함께 적었다. 1월 8일에는 다른 이용자가 이 음성에 비둘기 다리를 단 상어 그림을 붙였고, 1월 13일에는 파란 나이키 운동화를 신은 상어 그림을 쓴 영상이 올라왔다.

한국에서는 4월에 이미 퍼지고 있었다. 마케팅 매체 소마코는 4월 21일 글에서 ‘빠르게 릴스를 장악하고 있는’ 밈이라고 소개했다. 5월 20일 뉴스1 칼럼 제목에 '트랄랄레로 트랄랄라'가 등장했고, 게임 '무한의 계단'은 5월 28일부터 캐릭터 7종을 얻는 행사를 열었다. 업체는 80만 명이 참여했고 그중 10~20대가 80%였다고 밝혔고, 6월 30일 앙코르 행사를 다시 시작했다. 9월에는 남대문시장에 걸린 키링을 보고 쓴 한국일보 칼럼이, 2026년 1월에는 이 밈의 작별을 알리는 서울과학기술대 신문 기사가 나왔다.$q$,
  usage_note = $q$기록 3건은 모두 업체가 이 형식을 빌린 경우다. 마케팅 매체 소마코는 자기 캐릭터 레드펭귄으로 한 편을 만들어 보았고, 게임 '무한의 계단'은 한정판 캐릭터를 모으는 행사를 두 차례 열었다. 신문 칼럼과 대학 신문 기사는 유행을 설명하거나 걱정한 글이라 사용 기록으로 세지 않았다.$q$,
  caution = $q$노우유어밈에 따르면 원래 '트랄랄레로' 음성에는 하느님과 알라를 모독하는 이탈리아어 욕이 들어 있다. 뜻을 모른 채 따라 부르거나 아이에게 들려주기 전에 확인해야 한다. 소리를 그대로 옮기기보다 캐릭터 이름만 쓰는 편이 안전하다.$q$,
  usage_context = $q${}$q$::jsonb,
  usage_examples = $q$[{"text": "소마코도 IB 밈을 한번 만들어 보았습니다", "place": "마케팅 매체 소마코의 글(오픈애즈 게재)", "situation": "자체 캐릭터 레드펭귄으로 같은 형식의 영상을 만듦. IB는 이탈리안 브레인롯의 줄임말", "source_url": "https://www.openads.co.kr/content/contentDetail?contsId=15939", "observed_on": "2025-04-21"}, {"text": "‘이탈리안 브레인롯’ 밈을 활용한 일일 미션", "place": "넵튠 '무한의 계단' 게임 행사(포인트데일리 보도)", "situation": "게임에서 한정판 캐릭터를 얻는 행사를 알리며", "source_url": "https://www.pointdaily.co.kr/news/articleView.html?idxno=252572", "observed_on": "2025-06-13"}, {"text": "'무한의 계단', 브레인롯 앙코르 이벤트 진행", "place": "게임 행사를 전한 엑스포츠뉴스 기사 제목", "situation": "캐릭터를 더해 행사를 한 번 더 엶", "source_url": "https://news.nate.com/view/20250630n34273", "observed_on": "2025-06-30"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2025,
  content_reviewed_at = now()
where short_id = 'us5jg4gj';

update public.memes set
  summary = $q$게임 인사 GG를 ‘줴줴’로 늘여 읽은 말로, 일이 이미 기울었을 때 터뜨리는 유행어$q$,
  description = $q$게임이 끝날 때 치는 인사 GG(Good Game)를 ‘줴줴’처럼 늘여 소리 내고 ‘이야’를 붙인 말이다. 패배를 인정하는 인사에서 왔기 때문에 게임 밖에서는 ‘끝났다’, ‘망했다’는 체념이 된다. 중국어처럼 들려도 중국어는 아니다. 다만 늘 진 상황에만 쓰이지는 않는다. 킬 1등을 내건 영상 제목에도, 느긋한 열차 여행 사진에도 붙었다. 뒤의 경우는 팬들이 말뜻과 사진이 어긋난다며 웃었다.$q$,
  origin = $q$스트리머 저라뎃(JustLikeThat)의 말투로 알려져 있다. 위키트리는 2026년 11월 온라인 커뮤니티를 인용해, 저라뎃이 리그 오브 레전드 대회에서 다른 팀 경기를 보다가 승부가 기울자 이 말을 거듭 외친 것이 클립으로 퍼졌다고 전했다. 그 대회가 언제였는지, 처음 외친 날이 언제인지는 확인하지 못했다.

날짜가 확인되는 가장 이른 기록은 저라뎃 채널의 영상 제목이다. 2025년 4월 24일(한국 시간) ‘첫 발로란트 대회에서 "킬 1등" 아 줴줴~이야!’라는 영상이 올라왔다. 2026년 2월에는 SOOP에 ‘저라뎃 유행어’의 유래라는 제목의 클립이, 4월에는 저라뎃 채널에 ‘힐러차이 줴줴이야’가 올라왔다.

2026년 9월에는 게임 게시판에서 긴 도전 끝에 남기는 말로 쓰였고, 10월에는 일하다 주문이 몰리자 혼자 이 말을 하는 사람을 봤다는 글이 올라왔다. 10월 NCT 지성은 팬이 아느냐고 묻자 하지 말라는 말을 들었었다는 듯 답했다. 11월에는 배우 고수가 SNS 문구에 썼다가 고쳤고, 김우빈이 웹예능 ‘살롱드립’ 예고편에서 외쳤다. 11월 30일에는 같은 제목의 노래 뮤직비디오도 나왔다.$q$,
  usage_note = $q$기록 8건 가운데 3건은 게임 게시판 글, 2건은 저라뎃 채널의 게임 영상 제목, 2건은 배우의 사진 문구와 예능 예고편, 1건은 노래 제목이다. 게시판 글에서는 보스를 잡은 뒤, 일하다 주문이 몰렸을 때, 매진을 봤을 때 이 말이 나왔다. 앞에 ‘아’를 붙여 늘여 쓴 것은 2건이다.$q$,
  caution = $q$경기를 마친 상대에게 던지면 인사보다 ‘너희는 끝났다’는 놀림으로 읽힐 수 있다. NCT 지성이 “이건 하지 말랬었는데”라고 답한 적도 있는 만큼, 방송이나 업무처럼 말투가 평가받는 자리에서는 피하는 편이 안전하다.$q$,
  usage_context = $q${"sns": "yellow"}$q$::jsonb,
  usage_examples = $q$[{"text": "첫 발로란트 대회에서 \"킬 1등\" 아 줴줴~이야!", "place": "저라뎃 유튜브 영상 제목", "situation": "대회에서 킬 1위를 한 영상을 내걺", "source_url": "https://www.youtube.com/watch?v=1WIjAZbz1TA", "observed_on": "2025-04-24"}, {"text": "힐러차이 줴줴이야", "place": "저라뎃 유튜브 영상 제목", "situation": "게임 영상 제목에 붙임", "source_url": "https://www.youtube.com/watch?v=LoWCjHz5tbk", "observed_on": "2026-04-11"}, {"text": "12분 클 아 줴줴이야~", "place": "메이플스토리 인벤 게시글", "situation": "하기 싫던 보스를 겨우 잡고 남긴 말", "source_url": "https://www.inven.co.kr/board/maple/2298/230967", "observed_on": "2026-09-21"}, {"text": "혼자 줴줴이야 이러고있음", "place": "메이플스토리 인벤 게시글", "situation": "일하다 주문이 몰리자 누군가 혼자 이 말을 하더라는 목격담", "source_url": "https://www.inven.co.kr/board/maple/5974/7359171", "observed_on": "2026-10-27"}, {"text": "열차, 힐링 줴줴이야", "place": "배우 고수 SNS(위키트리 보도)", "situation": "열차 여행 사진에 붙인 문구", "source_url": "https://www.wikitree.co.kr/articles/1175274", "observed_on": "2026-11-17"}, {"text": "줴줴이야", "place": "웹예능 살롱드립 예고편(TV리포트 보도)", "situation": "정장을 입고 등장한 김우빈의 한마디", "source_url": "https://v.daum.net/v/20261128093132925", "observed_on": "2026-11-28"}, {"text": "왜요쌤 – 줴줴이야", "place": "뮤직비디오 제목", "situation": "유행어를 노래 제목으로 씀", "source_url": "https://www.youtube.com/watch?v=i98ulRYb6Jg", "observed_on": "2026-11-30"}, {"text": "매진이네 줴줴이야", "place": "로스트아크 인벤 게시글 제목", "situation": "게시글 제목에서 매진을 보고 한 말", "source_url": "https://www.inven.co.kr/board/lostark/6271/4370194", "observed_on": "2026-12-11"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'uvft4u9n';

update public.memes set
  summary = $q$MBC '인생극장'에서 이휘재가 두 갈래 길 중 하나를 고르며 외친 말$q$,
  description = $q$MBC '일요일 일요일 밤에'의 '인생극장'에서 이휘재가 선택을 앞두고 외친 대사다. 이 말이 끝나면 배경음악과 함께 고른 길의 이야기가 펼쳐졌고, 선택에 따라 결말이 달라졌다. 그래서 이 말은 단순한 다짐이 아니라 '이제 다른 전개가 시작된다'는 신호다. 고민 끝에 한쪽을 고른 순간을 과장해서 알릴 때 웃음이 난다.$q$,
  origin = $q$MBC 옛 영상 채널은 코너의 첫 회를 1993년 10월 24일 방송분으로 소개한다. 첫 회 영상 제목이 내건 갈림길은 가난한 애인과의 결혼과, 애인을 버리고 돈 많은 사람을 택하는 일이었다. OSEN은 코너가 1993~1994년 이휘재를 전국적인 스타로 만들었고, 주먹을 꼭 쥐고 손을 내리며 이 대사를 외쳤다고 적었다.

iMBC가 2018년 ‘기원’으로 소개한 장면은 1994년 방송분이다. 수영장 안전요원이 물에 빠지는 소리를 듣고 나가 볼지 망설이다 "그래, 결심했어!"를 외친다. 코너 첫 회는 그보다 앞서지만, 첫 회에서도 이 말을 했는지는 확인하지 못했다.

코너가 끝난 뒤에도 이 말은 선택을 앞둔 글이나 영상의 제목으로 쓰였다. 확인한 기록은 2019년부터 2025년까지 이어진다.$q$,
  usage_note = $q$기록 4건은 모두 제목이나 부제에서 갈림길에 선 순간을 말한다. 퇴사와 선거 출마를 고민한 신문 칼럼, 다른 선택을 했다면 어땠을지 떠올린 글, 중년의 선택을 다룬 글, 금연을 말하는 진주시의회 영상이 1건씩이다.$q$,
  caution = $q$TV '인생극장'을 모르면 평범한 다짐으로 들린다. 원래 코너처럼 선택지 두 개를 먼저 보여 주어야 뜻이 산다. 1994년 장면을 '첫 등장'이라고 소개하는 것은 맞지 않을 수 있다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "그래, 결심했어!", "place": "브런치 글 부제", "situation": "'인생극장'처럼 다른 선택을 했다면 어땠을지 떠올림", "source_url": "https://brunch.co.kr/@jabduck/21", "observed_on": "2019-03-07"}, {"text": "각자의 인생극장...“그래! 결심했어”", "place": "원주신문 발행인 칼럼 제목", "situation": "퇴사와 선거 출마 고민을 선택의 문제로 말함", "source_url": "https://www.iwjnews.com/news/articleView.html?idxno=42525", "observed_on": "2021-07-18"}, {"text": "그래, 결심했어!", "place": "진주시의회 유튜브 쇼츠 제목", "situation": "TV 인생극장을 떠올리게 하며 금연을 말하는 영상", "source_url": "https://www.youtube.com/shorts/tpaGXr1o9kM", "observed_on": "2024-06-12"}, {"text": "#9. 그래! 결심했어! 선택의 기로에 서있는 그대에게", "place": "브런치 글 제목", "situation": "중년의 결정을 앞둔 사람에게 조언", "source_url": "https://brunch.co.kr/@a627c59722bf468/9", "observed_on": "2025-03-09"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 1993,
  source_work_year = 1993,
  content_reviewed_at = now()
where short_id = 'v2kq6jp9';

update public.memes set
  summary = $q$또또가 배우 박진영을 두고 부른 노래로, ‘너와 나는 어떤 사이일까’가 반복되는 밈$q$,
  description = $q$‘진영과 나’를 되뇐 뒤 ‘너와 나는 어떤 사이일까?’를 묻는 짧은 노래다. 노래 속 ‘진영’은 JYP의 박진영이 아니라 갓세븐 멤버이자 배우인 박진영이다. 꿈에서 본 상대를 현실에서 마주한 사람이 둘의 사이를 진지하게 묻는다는 상황이 웃음의 바탕이다. 뉴스레터 Trend A Word는 상대가 바로 앞에 있어 영상이 묘하게 중독적이라고 적었다. 한 유튜버는 뒤 구절을 ‘알고리즘에서 만났지’로 바꿔 구독자와의 만남을 말했다.$q$,
  origin = $q$2025년 7월 11일 유튜브 ‘디바마을 퀸가비’ EP46이 공개됐다. 또또가 수면마취 중 꾼 꿈을 이뤄 주겠다며 게스트를 부른 편으로, 그 게스트가 박진영이었다. 뉴스레터 Trend A Word는 이 만남에서 또또가 직접 만든 ‘진영과 나’가 나왔다고 전한다.

2026년 5월 13일 또또 채널에는 두 사람이 다시 만난 영상이 올라왔다. 영상 설명에는 ‘너와 나는 또 볼 수 있는 사이일까?’로 바꾼 가사가 적혔다.

2026년 11월에는 박진영이 출연한 tvN ‘100일의 거짓말’이 방송 중이었고, 노래가 다시 돌았다. 어떤 게시물에서 다시 퍼지기 시작했는지는 확인하지 못했다. 11월 15일 그의 사진 소식 기사 제목에, 21일 SBS의 ‘런닝맨’ 모음 영상 제목에, 23일에는 화보 사진에 달린 반응에 이 가사가 보인다. Trend A Word는 11월 26일 ‘진영과 나 챌린지’로 가사 바꾸기, 드라마 장면 합치기, 네컷 사진 영상이 돈다고 정리했다. 12월 4일에는 tvN ‘유 퀴즈’가 ‘진영과 나’ 네컷 프레임을 홍보에 썼다.$q$,
  usage_note = $q$기록 6건 가운데 5건은 박진영의 사진과 방송, 다시 만난 영상을 알리거나 반긴 말이다. 나머지 1건은 유튜버가 구독자와의 사이로 바꿔 쓴 영상 제목이다. ‘꿈에서 만났지’를 붙인 것이 2건, ‘알고리즘에서 만났지’로 바꾼 것이 1건이고, tvN은 네컷 사진 틀의 이름으로 썼다.$q$,
  caution = $q$실존 인물의 이름이 들어간 노래다. 둘 사이를 캐묻거나 답을 요구하는 댓글로 당사자를 곤란하게 하지 않는다. 동명의 박진영과 헷갈리지 않게 ‘배우’라고 밝히면 좋다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "너와 나는 또 볼 수 있는 사이일까?", "place": "권또또 유튜브 영상 설명", "situation": "다시 만난 날의 영상을 소개하며 가사를 바꿈", "source_url": "https://www.youtube.com/watch?v=eNLf5h-6MZc", "observed_on": "2026-05-13"}, {"text": "“진영과 나, 너와 나는 어떤 사이일까”", "place": "OSEN 기사 제목", "situation": "박진영이 올린 셀카 소식", "source_url": "https://v.daum.net/v/20261115220922269", "observed_on": "2026-11-15"}, {"text": "너와 나는 도대체 어떤 사이일까? 우린 꿈에서 만났지", "place": "SBS 예능 유튜브 영상 제목", "situation": "박진영이 나온 ‘런닝맨’ 장면 모음", "source_url": "https://www.youtube.com/watch?v=n39HwYP_xlM", "observed_on": "2026-11-21"}, {"text": "너와 나는 어떤 사이일까 우린 꿈에서 만났지", "place": "뉴스엔 기사에 인용된 팬 반응", "situation": "화보 비하인드 사진에 감탄", "source_url": "https://v.daum.net/v/20261123081806621", "observed_on": "2026-11-23"}, {"text": "유퀴즈 한정 ‘진영과 나’ 프레임", "place": "tvN 유퀴즈 SNS(스포츠서울 보도)", "situation": "출연 홍보용 네컷 사진 틀 이름", "source_url": "https://v.daum.net/v/20261204103454765", "observed_on": "2026-12-04"}, {"text": "우린 알고리즘에서 만났지", "place": "유튜브 영상 제목", "situation": "‘꿈에서 만났지’를 바꿔 Q&A 영상 제목에 붙임", "source_url": "https://www.youtube.com/watch?v=bsyBa9uf3pI", "observed_on": "2026-12-16"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2025,
  source_work_year = 2025,
  meme_first_seen_year = 2025,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'vmyzpbcj';

update public.memes set
  summary = $q$원래 있던 말 ‘복불복’이 1박2일의 밥·잠자리 게임을 거치며 벌칙 뽑기의 이름이 된 것$q$,
  description = $q$복불복(福不福)은 사람의 운수를 이르는 말이다. 같은 처지에서 누구는 좋은 것을, 누구는 나쁜 것을 받는 상황에 붙인다. KBS 2TV 「해피선데이」의 ‘1박2일’은 저녁밥과 잠자리를 이 방식으로 정했다. 간장과 콜라처럼 색이 같은 음료를 골라, 운이 나쁘면 텐트에서 자는 식이다. 그래서 이 말은 ‘운에 맡긴다’는 뜻에 더해 벌칙을 건 뽑기 게임 자체를 부르는 말로도 쓰이게 됐다.$q$,
  origin = $q$말은 방송보다 먼저 있었다. 2004년 2월 노무현 대통령은 만찬 인사말에서 “인생만사 복불복”이라고 말했고, 2006년 9월에는 머니투데이가 제목에 “‘판교 로또’에도 ‘복불복’있다”고 썼다. 같은 달 국민일보 인터뷰에는 사다리를 탈 때 흔히 ‘복걸복’이라고 하지만 ‘복불복’이 맞다는 말이 실렸다.

‘1박2일’은 2007년 8월 5일 충북 영동 편으로 시작했고, KBS가 올린 영상 제목도 첫 저녁식사를 복불복으로 부른다. 두 달 뒤인 10월 방송 기사에는 이미 ‘복불복’ 게임이 프로그램의 장치로 등장한다.

2008년 4월 연합뉴스는 복불복이 무슨 뜻이냐는 포털 질문에 대부분 ‘1박2일’로 답한다며, 어린아이까지 쓰는 유행어가 됐다고 썼다. 당시 이명한 PD는 최소한의 장치로 단순하게 가려고 이 게임을 넣었다고 설명했다. 같은 해 6월 일간스포츠는 상반기 유행어에 “복불복이여, 영원하라”를 올렸다. 즉 ‘1박2일’은 이 말을 만든 것이 아니라 널리 퍼뜨렸다.$q$,
  usage_note = $q$기록 4건 가운데 1건은 소주 회사가 대학생 MT를 지원하며 붙인 행사 이름이다. 나머지 3건은 아파트 분양, 근대5종의 말 추첨, 아시안게임 선수 숙소처럼 결과가 운에 갈리는 일을 꼬집은 말이다. 벌칙 뽑기의 이름이면서 불공평을 탓하는 말로도 쓰인다.$q$,
  caution = $q$‘복걸복’은 틀린 표기다. 분양이나 숙소 배정처럼 당사자에게 손해가 걸린 일에 쓰면 ‘제도가 운에 맡겨져 있다’는 비판이 된다. 벌칙 게임으로 옮길 때는 걸린 사람이 괴롭지 않은 수준인지 살핀다. 2008년에도 가학성 논란이 언급됐다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "1박 2일 복불복 MT이벤트", "place": "아시아경제 유통 기사 속 하이트진로 행사명", "situation": "대학생 MT를 지원하는 소주 회사 행사 이름", "source_url": "https://v.daum.net/v/20121021103008990", "observed_on": "2012-10-21"}, {"text": "신혼타운 '복불복'…잘못 뽑으면 면적 작아", "place": "매일경제 부동산 기사 제목", "situation": "같은 면적인데 타입에 따라 손해를 봄", "source_url": "https://v.daum.net/v/20250211171635316", "observed_on": "2025-02-11"}, {"text": "실력보다 말이 중요한 복불복 종목", "place": "중앙일보 스포츠 기사 속 비판 인용", "situation": "근대5종 승마의 말 추첨이 불공평하다는 비판", "source_url": "https://v.daum.net/v/20260827000315746", "observed_on": "2026-08-27"}, {"text": "골판지 침대 또 등장..'복불복' 숙소 문제 계속", "place": "이데일리 기사 제목", "situation": "아시안게임 선수마다 숙소 사정이 다름", "source_url": "https://v.daum.net/v/20260920210547484", "observed_on": "2026-09-20"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2007,
  source_work_year = 2007,
  meme_first_seen_year = 2007,
  korea_viral_year = 2008,
  content_reviewed_at = now()
where short_id = 'wtcrevxq';

update public.memes set
  summary = $q$1975년 농심라면 TV 광고에서 구봉서·곽규석이 라면 한 그릇을 서로 양보하며 퍼진 말$q$,
  description = $q$상대를 먼저 챙기며 양보한다는 말이다. 광고에서는 라면이 한 그릇뿐이어서 웃음이 생긴다. 매드타임스는 식기 전에 먹고 싶은 것이 형제의 속내일지 모른다고 풀었다. 뒤에는 라면과 상관없이, 형제 같은 두 사람이 번갈아 활약하거나 사이좋게 순서를 정할 때 붙이는 말로 쓰였다. 선거 경선 규칙 합의, 야구 선수 사진, 유소년 농구 우승 기사 제목에서 그런 쓰임이 확인된다.$q$,
  origin = $q$출처는 1975년 농심라면 TV 광고다. 코미디언 구봉서와 곽규석이 출연해 라면 한 그릇을 서로 양보했다. 농심라면은 롯데공업이 그해 내놓은 제품이다. 중앙일보에 따르면 포장에는 밤새 볏단을 옮겨 놓는 형제의 옛이야기를 그림으로 썼고, 광고는 이 우애를 현대식으로 옮긴 셈이다.

광고 밖으로도 번졌다. 중앙일보는 1980년에 구봉서, 배삼룡, 이기동, 서영춘 등이 나온 영화 ‘형님 먼저, 아우 먼저’가 만들어졌다고 적었다. 1978년 롯데공업은 회사 이름을 농심으로 바꿨는데, 이 라면의 인기가 그 계기가 됐다.

농심은 2019년 미국용 신라면 광고에서 이 콘셉트를 ‘오빠먼저 동생먼저’로 바꿔 남매 이야기로 만들었다. 2025년 1월에는 창립 60주년을 맞아 농심라면을 다시 내놓으며 옛 흑백 광고를 복고 마케팅에 썼다.$q$,
  usage_note = $q$기록 7건 가운데 6건은 라면이 아니라 짝을 이룬 사이를 말한다. 야구·축구·농구의 두 선수나 형 팀과 아우 팀이 4건, 서로 의견을 맞춰 준 두 배우가 1건, 경선 규칙에 합의한 두 후보가 1건이다. 원래 광고를 직접 떠올린 글은 2건으로, 2019년 영화감독 인터뷰와 단종 식품의 재출시를 알린 2025년 기사다.$q$,
  caution = $q$양보가 아니라 ‘둘 다 잘했다’는 뜻으로 읽히는 제목도 있다. 2015년 야구 기사와 2019년 농구 기사가 그렇다. 순서를 양보하자는 말로 쓰려면 상황을 함께 적는 편이 낫다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "'형님먼저 아우먼저'경선룰 합의한 박원순-박영선 왜?", "place": "헤럴드경제 정치 기사 제목", "situation": "두 후보 쪽이 경선 규칙에 합의함", "source_url": "http://v.daum.net/v/20110929093625303", "observed_on": "2011-09-29"}, {"text": "위닝시리즈 이끈 이승엽-윤성환,'형님먼저 아우먼저'", "place": "OSEN 야구 사진 기사 제목", "situation": "두 선수의 활약으로 팀이 연전에서 더 많이 이김(위닝시리즈)", "source_url": "http://v.daum.net/v/20150726213607189", "observed_on": "2015-07-26"}, {"text": "용덕한-김태군 '형님 먼저 아우 먼저'", "place": "스포츠조선 야구 사진 기사 제목", "situation": "선후배 포수가 함께 수비 훈련을 함", "source_url": "http://v.daum.net/v/20150818170406816", "observed_on": "2015-08-18"}, {"text": "'형님 먼저 아우 먼저' DB 중등부 클럽팀, 전국대회 티켓 획득", "place": "점프볼 농구 기사 제목", "situation": "고등부에 이어 중등부도 우승함", "source_url": "http://v.daum.net/v/20190811182205777", "observed_on": "2019-08-11"}, {"text": "다 '형님 먼저 아우 먼저'다", "place": "스포티비뉴스 감독 인터뷰", "situation": "두 주연 배우가 서로 의견을 맞춰 준 사이를 말함", "source_url": "http://v.daum.net/v/20191230111702474", "observed_on": "2019-12-30"}, {"text": "'형님 먼저 아우 먼저'..이청용과 엄원상, 서로 MVP 추천", "place": "엑스포츠뉴스 축구 기사 제목", "situation": "우승 뒤 두 선수가 공을 서로에게 돌림", "source_url": "http://v.daum.net/v/20221016234345076", "observed_on": "2022-10-16"}, {"text": "“형님 먼저 아우 먼저”… 라면·음료, 추억의 단종 제품 돌아온다", "place": "조선일보 경제 기사 제목", "situation": "단종 식품 재출시 흐름을 알림", "source_url": "http://v.daum.net/v/20250310013713438", "observed_on": "2025-03-10"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  content_reviewed_at = now()
where short_id = 'xawqwxax';

update public.memes set
  summary = $q$아일릿 ‘체포하겠어’의 호루라기 소리에 맞춰 호루라기를 불고 손가락 총을 겨누는 챌린지$q$,
  description = $q$아일릿의 ‘체포하겠어’는 애매한 호의로 사람을 헷갈리게 하는 태도를 ‘감정적 유죄’로 몰아붙이는 노래다. 챌린지는 호루라기를 부는 동작과 손가락 총 동작이 핵심이다. 춤만이 아니라 ‘○○하겠어’ 꼴의 말놀이도 생겼다. 고구마팜에 따르면 아일릿 공식 인스타그램이 ‘취뽀하겠어’, ‘최초합하겠어’로 바꾼 응원 영상을 올렸고, X에는 바라는 일을 줄줄이 늘어놓은 비슷한 글이 퍼졌다.$q$,
  origin = $q$2026년 10월 5일 챌린지 티징 영상이 먼저 나왔고, 10월 17일 인천 콘서트에서 곡이 선공개됐다. 18일 공식 챌린지 영상이 올라왔고, 음반 ‘BREAK EVEN’은 26일 나왔다. 27일에는 아이유와 함께한 영상이 올라와 하루 만에 조회수 240만 회를 넘겼다고 보도됐다.

이후 참여자는 가수 밖으로 넓어졌다. 11월 초 프로파일러 출신 권일용 교수가 챌린지 영상에 등장했고, 11월 17일에는 아일릿이 경기북부경찰청과 남양주의 초등학교에서 곡의 호루라기를 활용해 교통법규를 설명했다. 12월 20일 방송한 JTBC ‘냉장고를 부탁해’에서는 장윤정도 원희·민주와 챌린지를 했다.

허프포스트코리아에 따르면 여성 경찰을 표현한 의상이 낡은 성별 고정관념에서 벗어나지 못했다는 비판이 나왔다.$q$,
  usage_note = $q$기록 6건 가운데 3건은 아이유, 프로파일러 출신 권일용 교수, 장윤정이 함께한 챌린지다. 나머지는 ‘취뽀하겠어 성공하겠어’처럼 다짐을 늘어놓은 X 글, 좋아하는 대상을 가사에 맞춰 편집한 영상, 창덕궁을 소개하는 패러디 영상이 1건씩이다.$q$,
  caution = $q$무대의 경찰 콘셉트 의상은 2026년 10월 성별 고정관념이라는 비판을 받은 적이 있다. 홍보에 쓸 때는 의상까지 따라 할지 따로 정한다. 호루라기는 소리가 크니 장소를 살핀다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "체포하겠어 취뽀하겠어 성공하겠어 대박나겠어", "place": "X 게시글(고구마팜 소개)", "situation": "바라는 일을 늘어놓는 다짐", "source_url": "https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/", "observed_on": "2026-10-27"}, {"text": "#체포하겠어 with 아이유", "place": "아일릿 공식 SNS 영상 문구(연예 기사)", "situation": "가수 선배와 챌린지를 함께함", "source_url": "https://news.nate.com/view/20261028n19060", "observed_on": "2026-10-28"}, {"text": "진짜 체포하시는 분이 등판했다", "place": "아일릿 챌린지 쇼츠를 다룬 스포츠동아 기사 첫머리의 인용문", "situation": "프로파일러 출신 교수의 챌린지 참여를 놀라워함", "source_url": "https://sports.donga.com/ent/article/all/20261106/134971093/1", "observed_on": "2026-11-06"}, {"text": "체포하겠어🫵🏻🚓 체포하겠어🫵🏻🚓", "place": "HS애드 블로그가 소개한 편집 영상 문구", "situation": "좋아하는 대상의 장면을 가사에 맞춰 편집함", "source_url": "https://blog.hsad.co.kr/3798", "observed_on": "2026-11-06"}, {"text": "창덕궁에 체포당한 외국인?! 아일릿 체포하겠어 챌린지", "place": "유튜브 영상 제목", "situation": "궁궐 관광을 챌린지 패러디로 소개함", "source_url": "https://www.youtube.com/watch?v=xwC9NXdbGAQ", "observed_on": "2026-12-01"}, {"text": "이 챌린지 내 맛 최애였잖아💓 장윤정X원희X민주", "place": "JTBC 「냉장고를 부탁해」 공식 클립 제목", "situation": "방송 출연자가 함께 챌린지를 함", "source_url": "https://www.youtube.com/watch?v=2gEeUfs0bQI", "observed_on": "2026-12-20"}]$q$::jsonb,
  year_precision = $q$exact$q$,
  origin_year = 2026,
  source_work_year = 2026,
  meme_first_seen_year = 2026,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'xb493bq3';

update public.memes set
  summary = $q$2005년 광고에도 쓰인 구전 재촉 노래를, 2026년 붐이 아일릿 신곡 박자에 얹어 다시 띄운 말$q$,
  description = $q$문 밖에서 상대를 불러내는 장난 섞인 엄포다. 뒤에 ‘쿵짜작 쿵짝’ 같은 입장단을 붙여 노래하듯 외친다. 2026년 붐이 아일릿의 ‘잇츠 미’ 무대 뒤에 외치면서 신곡 밈으로 알려졌지만 붐이 지은 말은 아니다. 2005년 발효유 광고를 낸 회사는 이 문구를 ‘예부터 내려오는 친숙한 구전가요’라고 소개했다. 웃음은 누구나 아는 옛 재촉 가락이 테크노 곡에 어색할 만큼 잘 맞는 데서 났다. ‘나온다’의 주어를 바꾸면 쾌변을 내세운 발효유의 광고 문구가 된다.$q$,
  origin = $q$처음 누가 불렀는지는 확인하지 못했다. 확인한 가장 이른 기록은 2005년 2월이다. 파스퇴르유업은 한 달 동안 제품 이름을 가린 채 ‘안 나오면 쳐들어간다’ 광고를 내걸었고, 2월 25일 그 정체가 ‘쾌변 요구르트’라고 밝혔다. 같은 해 5월 MBC 시트콤 ‘안녕 프란체스카’에도 이 가락이 나온 것으로 영상 제목에 적혀 있다.

그 뒤로는 게시판 글 제목, 집회 구호, 시사만평에 쓰였다. 금영노래방에는 ‘안나오면 쳐들어간다 (독촉가)’라는 가수 미상의 곡이 올라 있고, 2021년에는 가수 김유선이 같은 제목의 신곡을 냈다. 2025년 롯데웰푸드는 쾌변 20주년 광고에서 ‘더 강력하게 쳐들어간다’로 이어 썼다.

2026년 5월 2일 tvN ‘놀라운 토요일’에서 붐이 ‘잇츠 미’ 무대를 보고 박자에 맞춰 외치자 장면이 퍼졌다. 5월 9일 아일릿은 붐과 함께한 리믹스 챌린지 영상을 공개했고, 같은 날 팬미팅에서 리믹스 버전을 선보였다.$q$,
  usage_note = $q$기록 8건 가운데 2건은 집회 구호로, 하나는 대통령 퇴진을, 하나는 시장 면담을 요구했다. 다른 2건은 2026년 붐과 아일릿의 리믹스를 다룬 제목이다. 나머지는 변비를 빗댄 2005년 발효유 광고, 2012년 게시판 글 제목, 2021년 트로트 제목, 2025년 신문 만평 제목이다.$q$,
  caution = $q$글자만 보면 협박이다. 시청 앞 집회처럼 실제 항의에서는 진지한 압박으로 쓰였다. 다툼 중이거나 모르는 사람의 집·직장을 두고는 쓰지 않는다. ‘붐이 만든 말’이라고 소개하면 틀린다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "안 나오면 쳐들어간다", "place": "파스퇴르유업 광고(보도자료)", "situation": "‘쾌변 요구르트’를 변비에 빗대 알림", "source_url": "https://www.newswire.co.kr/newsRead.php?no=33365", "observed_on": "2005-02-25"}, {"text": "토크온 안들어 오면 쳐들어 간다 쿵짜작 쿵짝", "place": "네이트 판 게시글 제목", "situation": "글 제목에서 ‘안 나오면’을 음성 대화 프로그램 ‘토크온 안 들어오면’으로 바꿈", "source_url": "https://pann.nate.com/talk/314459698", "observed_on": "2012-01-26"}, {"text": "안 나오면 쳐들어간다", "place": "중부일보 촛불집회 기사 제목", "situation": "대통령 즉각 퇴진을 요구한 7차 촛불집회의 주제 문구", "source_url": "https://www.joongboo.com/news/articleView.html?idxno=1127282", "observed_on": "2016-12-10"}, {"text": "안나오면 쳐들어간다", "place": "중부일보 기사 제목", "situation": "시청 앞 집회에서 주민대책위가 시장 면담을 요구", "source_url": "https://www.joongboo.com/news/articleView.html?idxno=1161274", "observed_on": "2017-04-26"}, {"text": "신곡 '안 나오면 쳐들어간다' 발매", "place": "뉴시스 가요 기사 제목", "situation": "트로트 가수 김유선의 노래 제목", "source_url": "http://v.daum.net/v/20210720110722315", "observed_on": "2021-07-20"}, {"text": "안 나오면 쳐들어간다", "place": "중부일보 시사만평 제목", "situation": "만평의 제목으로 씀", "source_url": "https://www.joongboo.com/news/articleView.html?idxno=363696706", "observed_on": "2025-06-29"}, {"text": "아일릿 신곡 제목이 〈안 나오면 쳐들어간다〉", "place": "tvN 디글 클래식 영상 제목", "situation": "붐의 리믹스를 곡 제목에 빗댄 농담", "source_url": "https://www.youtube.com/watch?v=RJxLpntDWI4", "observed_on": "2026-05-04"}, {"text": "부제 '안나오면 쳐들어간다' 버튼 눌렀다", "place": "마이데일리 기사 제목", "situation": "아일릿이 팬미팅에서 밈 버전을 공개", "source_url": "https://news.nate.com/view/20260509n07977", "observed_on": "2026-05-09"}]$q$::jsonb,
  year_precision = $q$unknown$q$,
  origin_year = 2005,
  meme_first_seen_year = 2005,
  korea_viral_year = 2026,
  content_reviewed_at = now()
where short_id = 'xedax3m5';

update public.memes set
  summary = $q$인도네시아 스트리머의 흥얼거림과 베트남 랩 후렴이 차례로 퍼뜨린 "괜찮아~ 딩딩딩"$q$,
  description = $q$말은 괜찮다는데 뒤에 뜻 없는 '딩딩딩'이 붙어 애써 버티는 티가 난다. 그래서 안 괜찮은 상황에서 괜찮은 척할 때 웃음이 된다. 소리는 두 번 유행했다. 먼저 인도네시아 스트리머 알딘의 흥얼거림이 릴스 음원으로 돌았고, 그 뒤 베트남 래퍼 7dnight의 곡 'Không Sao Cả' 후렴에 맞춘 춤 챌린지가 번졌다.$q$,
  origin = $q$첫 번째는 인도네시아 쪽이다. 2024년 6월 15일 스브스뉴스는 '암오케이, 암파인, 괜찮아~ 닝닝닝닝닝~'이라는 릴스 단골 음원의 주인공 알딘을 직접 만난 영상을 올렸다. 이때 이미 국내에서 크게 쓰이던 소리였다.

두 번째는 베트남이다. 7dnight은 랩 경연 '랩 비엣' 시즌4에서 'Không Sao Cả'를 선보였고, 공식 채널의 무대 영상은 2024년 11월 24일에 올라왔다. 2025년 1월 에스콰이어는 NCT 위시, 트리플에스, 영파씨 멤버들의 '괜찮아 딩딩딩' 챌린지를 전했다. 2월 고구마팜은 스트리머의 흥얼거림이 지난해 밈이었다면, 거기서 영감을 받은 노래가 새해 밈을 만들었다고 정리했다. 다만 7dnight 본인이 그렇게 말한 기록은 찾지 못했다. 2월 21일 더스타는 이 후렴의 틱톡 조회수가 10억 회를 넘었다고 전했다.

스트리머가 이 베트남 곡을 흥얼거려 시작됐다고 적은 글도 있다. 그러나 스트리머 음원은 2024년 6월에 이미 다뤄졌고 무대 영상은 11월이어서 순서가 맞지 않는다.$q$,
  usage_note = $q$기록 5건은 모두 2025년 1~5월의 것이다. 아이돌 멤버들과 대선 후보가 춘 챌린지, 어린이 채널 쇼츠 2건, 코인 리믹스 1건이다. 코인 청산에도 괜찮다고 외치는 리믹스가 ‘안 괜찮은데 괜찮은 척’이라는 뜻을 가장 뚜렷하게 살렸다.$q$,
  caution = $q$랩 무대 영상은 2024년 11월에 올라왔고 '괜찮아 닝닝닝' 음원은 그보다 먼저 돌았다. 둘을 한 노래로 소개하거나 스트리머가 랩을 따라 불렀다고 하면 순서가 맞지 않는다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "SNS 화제의 괜찮아 딩딩딩딩 챌린지", "place": "아이돌 멤버들의 챌린지 영상(에스콰이어가 모아 전함)", "situation": "아이돌 멤버들의 챌린지 참여를 모아 전함", "source_url": "https://www.esquirekorea.co.kr/article/1875812", "observed_on": "2025-01-08"}, {"text": "난 괜찮아 딩딩딩 (Feat. 창모)", "place": "유튜브 리믹스 영상 제목", "situation": "코인 선물 청산에도 괜찮다고 외치는 설정의 리믹스", "source_url": "https://www.youtube.com/watch?v=fM4Btj38k7s", "observed_on": "2025-02-09"}, {"text": "고고다이노와 괜찮아 챌린지", "place": "고고다이노 유튜브 쇼츠 제목", "situation": "어린이 캐릭터 채널이 챌린지에 참여", "source_url": "https://www.youtube.com/watch?v=WvGEdzNFSwE", "observed_on": "2025-03-25"}, {"text": "난 .. 괜찮아 딩딩딩 ✋", "place": "레인보우 버블젬 유튜브 쇼츠 제목", "situation": "어린이 채널 캐릭터가 손짓과 함께 따라 함", "source_url": "https://www.youtube.com/watch?v=Gj_5TDVGQlQ", "observed_on": "2025-04-10"}, {"text": "\"괜찮아 딩딩딩딩딩~\" 이재명, '젠지'들과 SNS 챌린지", "place": "JTBC 뉴스 영상 제목", "situation": "대선 후보가 첫 투표를 앞둔 학생들 앞에서 춤", "source_url": "https://www.youtube.com/watch?v=nGEWldRKqLU", "observed_on": "2025-05-24"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 2024,
  source_work_year = 2024,
  meme_first_seen_year = 2024,
  korea_viral_year = 2024,
  content_reviewed_at = now()
where short_id = 'zcg68bbz';

update public.memes set
  summary = $q$고교생 100명이 50문제에 도전하던 KBS 퀴즈. ‘○○ 골든벨’은 퀴즈 대회 이름이 됐다$q$,
  description = $q$KBS 1TV의 청소년 퀴즈 ‘도전! 골든벨’을 가리킨다. 고등학생 100명이 화이트보드에 답을 적으며 50문제에 도전하고, 문제를 다 맞힌 학생이 골든벨을 울린다. 방송 밖에서는 ‘골든벨’이 여럿이 문제를 풀어 승자를 가리는 대회의 이름표가 됐다. 앞에 통일, 영어, 디지털윤리처럼 주제만 붙이면 어떤 행사인지 바로 전해진다. 진행 방식까지 방송과 똑같지는 않아서, 틀려도 탈락하지 않는 골든벨도 있다.$q$,
  origin = $q$전신은 1999년 KBS ‘접속! 신세대’이고, 여기서 ‘골든벨’ 코너가 따로 떨어져 나왔다. 2002년 씨네21은 이 프로그램을 일요일 저녁 7시 10분 KBS 1TV 방송으로 소개하며 ‘장학퀴즈’와 견주었다. 2008년 4월까지 골든벨을 울린 학생은 예순일곱 명이었다.

2020년 6월 28일 방송이 마지막으로 알려져 있지만, 당시 KBS의 설명은 종영이 아니었다. 2020년 8월 스포티비뉴스에 따르면 코로나19로 학생들의 정상 등교가 어려워 제작을 잠정 중단한 상태였고, KBS 관계자는 등교가 완전히 정상화되면 재개할 수 있을 것으로 본다고 말했다. 그 뒤 재개나 공식 폐지를 알린 기사는 찾지 못했다.$q$,
  usage_note = $q$기록 5건은 모두 2025년에 학교, 기관, 단체가 연 퀴즈 대회의 이름이다. 통일이 2건이고 영어, 디지털윤리, 과학·안전이 1건씩이다. 방송이 2020년에 멈춘 뒤에도 ‘주제+골든벨’이라는 이름은 계속 쓰였다.$q$,
  caution = $q$‘2020년 종영’이라고 잘라 말하면 당시 KBS의 ‘잠정 중단’ 설명과 어긋난다. ‘골든벨을 울리다’는 마지막 문제까지 맞혔다는 뜻이라, 예선 통과나 단순 참가에 쓰면 과장이 된다.$q$,
  usage_context = $q${"sns": "green"}$q$::jsonb,
  usage_examples = $q$[{"text": "영어 골든벨 대회", "place": "경북매일 학교 행사 기사", "situation": "중학교가 영어 지식을 겨루는 대회를 엶", "source_url": "https://kbmaeil.com/article/20250617500249", "observed_on": "2025-06-17"}, {"text": "해외 청소년 통일 골든벨", "place": "한국교육신문 기사", "situation": "민주평통이 자카르타에서 통일·역사 퀴즈 대회를 엶", "source_url": "https://www.hangyo.com/mobile/article.html?no=104768", "observed_on": "2025-06-20"}, {"text": "2025 과학·안전 골든벨", "place": "위키트리 광주 북구 참가자 모집 기사", "situation": "초등학생 과학·안전 퀴즈 대회 참가자를 모음", "source_url": "https://www.wikitree.co.kr/articles/1080084", "observed_on": "2025-09-10"}, {"text": "2025 디지털윤리 골든벨 왕중왕전", "place": "디지털데일리 방송미디어통신위원회 행사 기사", "situation": "초등학생 대상 디지털윤리 퀴즈 결선을 알림", "source_url": "https://m.ddaily.co.kr/page/view/2025120809404932369", "observed_on": "2025-12-08"}, {"text": "2025 청소년 통일골든벨", "place": "경기일보 지역 단체 행사 기사", "situation": "고교 1학년생 대상 통일 인식 퀴즈 행사를 전함", "source_url": "https://kyeonggi.com/article/20251217580214", "observed_on": "2025-12-17"}]$q$::jsonb,
  year_precision = $q$year$q$,
  origin_year = 1999,
  source_work_year = 1999,
  content_reviewed_at = now()
where short_id = 'zsfh8dr5';

insert into public.meme_sources (meme_id, platform, source_url, title, creator_name, source_role, rights_basis)
select m.id, v.platform, v.url, v.title, v.publisher, v.role, 'link_only'
  from (values
    ($q$2au7br9f$q$, $q$Web$q$, $q$https://itunes.apple.com/lookup?id=1814703545&country=br$q$, $q$MENTE MÁ - Nakama & Mc Staff (애플 음원 정보)$q$, $q$Apple$q$, $q$original$q$),
    ($q$2au7br9f$q$, $q$Web$q$, $q$https://cp.news.search.daum.net/p/172535967$q$, $q$“딴 데 가지마” “나니가스키♡”... 당신도 따라 했던 2025년 대표 챌린지 7가지$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$2au7br9f$q$, $q$Web$q$, $q$http://v.daum.net/v/20251007131813448$q$, $q$산다라박, 한껏 끌어모은 볼륨…시스루 ‘도마 챌린지’ [DA★]$q$, $q$스포츠동아$q$, $q$secondary_reference$q$),
    ($q$2au7br9f$q$, $q$Web$q$, $q$http://v.daum.net/v/20260624144803751$q$, $q$카리나·레이도 '꿍싯꿍싯'…기획사 챌린지 제치고 대박 난 '역챌린지' [D:가요 뷰]$q$, $q$데일리안$q$, $q$secondary_reference$q$),
    ($q$3qc4nr6p$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=0E00Zuayv9Q$q$, $q$PPAP（Pen-Pineapple-Apple-Pen Official）$q$, $q$PIKOTARO 공식 채널$q$, $q$original$q$),
    ($q$3qc4nr6p$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=sGM1Pc1rBU0$q$, $q$PPAP（Pen-Pineapple-Apple-Pen）2026 long ver.$q$, $q$PIKOTARO 공식 채널$q$, $q$original$q$),
    ($q$3qc4nr6p$q$, $q$Web$q$, $q$https://www.thejakartapost.com/life/2016/10/28/pen-pineapple-apple-pen-sets-world-record.html$q$, $q$Pen-Pineapple-Apple-Pen sets world record$q$, $q$The Jakarta Post$q$, $q$secondary_reference$q$),
    ($q$3qc4nr6p$q$, $q$Web$q$, $q$https://news.tf.co.kr/read/economy/1664857.htm$q$, $q$'PPAP 패러디' 롯데리아 김민교 논란$q$, $q$더팩트$q$, $q$secondary_reference$q$),
    ($q$3qc4nr6p$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=cArtWwOYw7k$q$, $q$[SSTV] 연예계 PPAP 패러디$q$, $q$뉴스인사이드$q$, $q$secondary_reference$q$),
    ($q$3qc4nr6p$q$, $q$Web$q$, $q$https://maily.so/trendaword/posts/l8mo5mk1z9p$q$, $q$[Trend A Word #83] PPAP! 피코타로요? 노노 김성원이죠$q$, $q$Trend A Word$q$, $q$secondary_reference$q$),
    ($q$3qc4nr6p$q$, $q$Web$q$, $q$https://www.itmedia.co.jp/business/spv/2204/25/news193.html$q$, $q$アイティメディア、脱“PPAP”$q$, $q$ITmedia$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120625071106423$q$, $q$'개콘-멘붕스쿨' 첫방부터 유행어 마구마구$q$, $q$TV리포트$q$, $q$original$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120708223706188$q$, $q$'멘붕스쿨' 갸루상 박성호 나오자마자 웃겨$q$, $q$뉴스엔$q$, $q$original$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120709090613464$q$, $q$'개콘' 코너별 시청률 1위는? '멘붕스쿨'..30.2%$q$, $q$스타뉴스$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120809070905150$q$, $q$개콘 '갸루상' 박성호 "일본 비하 개그? 오해"$q$, $q$스포츠동아$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120824124707185$q$, $q$갸루상 박성호 밝힌 '사람이 아니무니다' 의미는?$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120922173514379$q$, $q$수지, 갸루상 변신 "사람이 아니무니다" 연기 패러디$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$http://v.daum.net/v/20120911105603783$q$, $q$장근석, '갸루상'으로 깜짝 변신$q$, $q$스포츠동아$q$, $q$secondary_reference$q$),
    ($q$3t93h8ru$q$, $q$Web$q$, $q$https://v.daum.net/v/20120814105120673$q$, $q$박성호 이렇게 겸손한 개그맨을 봤나 "갸루상 전성기라 생각안해"(인터뷰)$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$3zm24ew8$q$, $q$Web$q$, $q$https://weekly.khan.co.kr/article/202508141044001$q$, $q$‘아기상어 뚜루루뚜루~’ 표절 아냐···대법원, 미국 작곡가 패소 확정$q$, $q$주간경향$q$, $q$secondary_reference$q$),
    ($q$64u6wftq$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=Xb9Zn18NnBY$q$, $q$[SKY캐슬 EP.1-1] 딸 예서를 서울 의대로 보내기 위해… JTBC 181123 방송$q$, $q$DRAMA Voyage$q$, $q$original$q$),
    ($q$64u6wftq$q$, $q$Web$q$, $q$https://v.daum.net/v/20220718144951511$q$, $q$염정아 "'아갈머리' 유행어 될 줄..'쓰앵님' 발음 똑바로 한 것"(두데)$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$68jvjktr$q$, $q$Web$q$, $q$https://www.careet.net/1862$q$, $q$콘텐츠 제목에 쓸 신선한 드립을 찾고 있다면? 최신 신조어 모음 5$q$, $q$캐릿$q$, $q$secondary_reference$q$),
    ($q$68jvjktr$q$, $q$Web$q$, $q$https://www.koreajoongangdaily.com/bilingual-news/jeolmeun-hangugindeului-sae-yuhaeng-eommawa-deiteu/12739575$q$, $q$젊은 한국인들의 새 유행, 엄마와 데이트$q$, $q$Korea JoongAng Daily$q$, $q$secondary_reference$q$),
    ($q$68jvjktr$q$, $q$Web$q$, $q$https://v.daum.net/v/20251231190149895$q$, $q$[T포토] 김요한 '동결건조 시키고 싶은 비주얼'$q$, $q$TV리포트$q$, $q$secondary_reference$q$),
    ($q$6jh86zgk$q$, $q$Web$q$, $q$http://v.daum.net/v/20070913092911941$q$, $q$원더걸스 1집 '더 원더 이어즈' 발매$q$, $q$세계일보$q$, $q$original$q$),
    ($q$6jh86zgk$q$, $q$Web$q$, $q$http://v.daum.net/v/20071113113805740$q$, $q$대선주자들 "원더걸스 '텔미', 로고송으로 쓸래"$q$, $q$스타뉴스$q$, $q$secondary_reference$q$),
    ($q$6jh86zgk$q$, $q$Web$q$, $q$http://v.daum.net/v/20071111173411715$q$, $q$원더걸스 '인기가요' 사실상 2주 연속 1위 뮤티즌송$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$6jh86zgk$q$, $q$Web$q$, $q$http://v.daum.net/v/20071209175214441$q$, $q$'텔미' UCC 원조 박진영, UCC 마케팅 본격화$q$, $q$세계일보$q$, $q$secondary_reference$q$),
    ($q$6jh86zgk$q$, $q$Web$q$, $q$http://v.daum.net/v/20071212143131655$q$, $q$'대선' 텔미 쟁탈전.. 사용료 3억까지 치솟아?$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$6mshw7z9$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=PnaKtFPlKoo$q$, $q$맥도날드에서 랩으로 주문하는 존박(with 로꼬)$q$, $q$존이냐박이냐$q$, $q$original$q$),
    ($q$6mshw7z9$q$, $q$Web$q$, $q$https://www.koreadaily.com/article/20261110153927560$q$, $q$도둑맞은 존박 '맥도날드 랩'..해외서 무단 유통 "음원 삭제 및 법적 대응" [공식]$q$, $q$미주중앙일보$q$, $q$secondary_reference$q$),
    ($q$6mshw7z9$q$, $q$Web$q$, $q$https://www.insight.co.kr/news/579333$q$, $q$“이게 바로 진짜 힙합” 존박, 맥도날드에서 랩으로 햄버거 주문한 영상, 반응 터졌다$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$6mshw7z9$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=KA_dvJyzykM$q$, $q$누리꾼 입 벌어진 존박 '주문 랩'…결국 '맥날 메뉴'로 나왔다｜지금 이 장면$q$, $q$JTBC News$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20130421123406596$q$, $q$'무한도전' 명수는 12살, 시청률 상승..토요 예능 1위$q$, $q$국민일보 쿠키뉴스$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20130331104104951$q$, $q$'무한도전' 김유정 출연 예고, 박명수와 '솜사탕 키스' 선보인다$q$, $q$엑스포츠뉴스$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20170218194846418$q$, $q$'무한도전', 최고 캐릭터 쇼는 '명수는 12살'..다시봐도 '핵꿀잼' (종합)$q$, $q$엑스포츠뉴스$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20261207073406744$q$, $q$끝난 지 8년 지났지만 그 인기는… '무한도전' 추억 부산서 소환$q$, $q$아시아경제$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20261207161250113$q$, $q$부산서 처음 만나는 ‘무한도전’ 팝업…센텀시티에 1980년대 골목 재현$q$, $q$아이뉴스24$q$, $q$secondary_reference$q$),
    ($q$6umhkq5y$q$, $q$Web$q$, $q$http://v.daum.net/v/20261206110126144$q$, $q$루드다이나믹스, '무한도전 명수는 12살' 팝업서 캐릭터 로봇 공개$q$, $q$머니투데이$q$, $q$secondary_reference$q$),
    ($q$793w6xjv$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=K4xLi8IF1FM$q$, $q$可愛くてごめん feat. ちゅーたん（CV：早見沙織）／HoneyWorks$q$, $q$HoneyWorks OFFICIAL$q$, $q$original$q$),
    ($q$793w6xjv$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=a3FgmTfvJhA$q$, $q$可愛くてごめん (feat. かぴ)／HoneyWorks$q$, $q$かぴ$q$, $q$original$q$),
    ($q$793w6xjv$q$, $q$Web$q$, $q$https://realsound.jp/2023/10/post-1450175.html$q$, $q$「可愛くてごめん」バズの理由を続編「すきっちゅーの！」から導く$q$, $q$Real Sound$q$, $q$secondary_reference$q$),
    ($q$793w6xjv$q$, $q$Web$q$, $q$https://realsound.jp/2023/03/post-1291608.html$q$, $q$HoneyWorksならではの楽曲制作の工夫$q$, $q$Real Sound$q$, $q$secondary_reference$q$),
    ($q$793w6xjv$q$, $q$Web$q$, $q$https://www.oricon.co.jp/news/2265180/full/$q$, $q$【YouTubeチャート】HoneyWorks「可愛くてごめん」13週目で初V$q$, $q$オリコンニュース$q$, $q$secondary_reference$q$),
    ($q$793w6xjv$q$, $q$Web$q$, $q$https://www.openads.co.kr/content/contentDetail?contsId=10179$q$, $q$Z세대가 알려주는 요즘 흥한 챌린지 특징$q$, $q$오픈애즈$q$, $q$secondary_reference$q$),
    ($q$7hgpw8mh$q$, $q$Web$q$, $q$https://news.mtn.co.kr/news-detail/2026100217131965773$q$, $q$백화점ㆍ편의점서 수십억씩 팔려나가는 찹썰떡…왜 사나 봤더니 [MTN 픽]$q$, $q$MTN 머니투데이방송$q$, $q$secondary_reference$q$),
    ($q$7hgpw8mh$q$, $q$Web$q$, $q$https://m.sedaily.com/article/20101950$q$, $q$‘임신’ 김지민, ‘한정선’ 웨이팅에 깜짝 놀라더니…“대신 ‘짭정선’ 만들었다”$q$, $q$서울경제$q$, $q$secondary_reference$q$),
    ($q$7hgpw8mh$q$, $q$Web$q$, $q$https://www.wikitree.co.kr/articles/1157448$q$, $q$얼리면 샤베트, 녹이면 쫀득... 외국인 관광객도 홀린 '한정선' 대체 뭐길래$q$, $q$위키트리$q$, $q$secondary_reference$q$),
    ($q$825zwnk4$q$, $q$Web$q$, $q$http://v.daum.net/v/20261223101044066$q$, $q$음저협, AI 활용곡 '인간 창작분'만 등록 허용$q$, $q$뉴시스$q$, $q$secondary_reference$q$),
    ($q$825zwnk4$q$, $q$Web$q$, $q$http://v.daum.net/v/20261211161503678$q$, $q$저스디스, 머무르 1위 디스$q$, $q$MHN스포츠$q$, $q$secondary_reference$q$),
    ($q$825zwnk4$q$, $q$Web$q$, $q$http://v.daum.net/v/20261209103633041$q$, $q$“꿈꾸던 평단이 되었나요?”…증권사 패러디$q$, $q$문화일보$q$, $q$secondary_reference$q$),
    ($q$8kdqbymh$q$, $q$Web$q$, $q$https://www.newsis.com/view/NISX20200529_0001041536$q$, $q$"18세기 팝 '판소리', 21세기로"...이날치 1집 '수궁가'$q$, $q$뉴시스$q$, $q$secondary_reference$q$),
    ($q$8kdqbymh$q$, $q$Web$q$, $q$https://www.korea.kr/news/policyNewsView.do?newsId=148879225$q$, $q$전세계 들썩거린 ‘Feel the Rhythm of Korea’ 성공이 주는 메시지$q$, $q$대한민국 정책브리핑$q$, $q$secondary_reference$q$),
    ($q$8kdqbymh$q$, $q$Web$q$, $q$https://www.mcst.go.kr/kor/s_notice/press/pressView.jsp?pSeq=18503$q$, $q$해외 젊은 세대, <범내려온다> 춤 따라 하며 한국 아름다운 지방도시를 관광한다$q$, $q$문화체육관광부$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://isplus.com/article/view/isp202407030065$q$, $q$[후IS] 위아더나잇 “‘티라미수 케익’, 이렇게 빵 터질 줄 몰랐어요”$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://www.hankookilbo.com/news/article/A2024082111330001412$q$, $q$9년 전 인디밴드 노래 '티라미수 케익'...올여름 틱톡서 가장 뜨거웠다$q$, $q$한국일보$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://v.daum.net/v/Vp09FFj43w$q$, $q$★스브스뉴스 단독★ "T라 미숙해~ 티라미수 케익~" 원곡자 만나봤습니다$q$, $q$스브스뉴스$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://letter.wepick.kr/post/2594$q$, $q$[7월 Z세대 PICK] 난 너를 보면~ T라 미숙해~ T라 미숙해~$q$, $q$위픽레터$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://www.insight.co.kr/news/476581$q$, $q$‘티라미수 케익’ 챌린지로 빵 뜬 김성철, 진짜 파리바게뜨 티라미수 케이크 모델 됐다$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$a8txvsut$q$, $q$Web$q$, $q$https://www.mksports.co.kr/news/entertain/11154518$q$, $q$김성철 “‘티라미수 케이크’ 곧 지나갈 바람인 줄 알았는데...” (인터뷰)$q$, $q$MK스포츠$q$, $q$secondary_reference$q$),
    ($q$a9zmnefq$q$, $q$Web$q$, $q$https://maily.so/trendaword/posts/wdr9l8e0rlx$q$, $q$[Trend A Word #188] 오늘의 트렌드 어 워드는 뭐라구요? 뉴진스의 하입보이요.$q$, $q$Trend A Word$q$, $q$secondary_reference$q$),
    ($q$a9zmnefq$q$, $q$Web$q$, $q$https://www.khan.co.kr/article/202301301552001$q$, $q$길 물으니 “하입보이요”…밈까지 만든 영상 뭐길래$q$, $q$경향신문$q$, $q$secondary_reference$q$),
    ($q$a9zmnefq$q$, $q$Web$q$, $q$https://www.mydaily.co.kr/page/view/2026100110470170706$q$, $q$뉴진스, 4년전 데뷔곡이 아직도…`Hype Boy` 8억 스트리밍 돌파$q$, $q$마이데일리$q$, $q$secondary_reference$q$),
    ($q$acm59har$q$, $q$Web$q$, $q$https://www.korean-culture.org/koreanet/view.do?seq=6430$q$, $q$한국드라마 명작 (2): ‘가을동화’$q$, $q$코리아넷뉴스$q$, $q$secondary_reference$q$),
    ($q$acm59har$q$, $q$Web$q$, $q$https://digitalchosun.dizzo.com/site/data/html_dir/2015/11/03/2015110311566.html$q$, $q$[그 가을, 그 드라마] 송승헌, 송혜교, 원빈의 '가을동화'$q$, $q$디지틀조선일보$q$, $q$secondary_reference$q$),
    ($q$acm59har$q$, $q$Web$q$, $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003234814$q$, $q$[취재파일] 그 애틋한 느낌 "얼마면 되겠니?"$q$, $q$SBS$q$, $q$secondary_reference$q$),
    ($q$acm59har$q$, $q$Web$q$, $q$https://news.nate.com/view/20240423n36042$q$, $q$"빈아, 얼마면 돼?" 라이즈 원빈, 배우 원빈 명대사에 어리둥절$q$, $q$TV리포트$q$, $q$secondary_reference$q$),
    ($q$acm59har$q$, $q$Web$q$, $q$https://v.daum.net/v/d2vuh4ucbb$q$, $q$"얼마면 돼?" 송승헌, ♥유역비에 원빈 명대사 패러디 '심쿵'$q$, $q$스포츠조선$q$, $q$secondary_reference$q$),
    ($q$aufsna4z$q$, $q$Web$q$, $q$https://www.etnews.com/20170812000032$q$, $q$우원재, 네티즌 열광시킨 한 마디 "산타는 없거든!!!!!!"$q$, $q$전자신문$q$, $q$secondary_reference$q$),
    ($q$aufsna4z$q$, $q$Web$q$, $q$https://www.insight.co.kr/news/200275$q$, $q$“산타는 있어요♥” 우원재한테 농락당했던 '중딩 래퍼' 우찬이가 크리스마스에 남긴 글$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$aufsna4z$q$, $q$Web$q$, $q$https://news.nate.com/view/20251016n32003$q$, $q$"울어도 돼, 산타는 없거든"…우찬·우원재, 투샷 드디어 떴다$q$, $q$마이데일리$q$, $q$secondary_reference$q$),
    ($q$bbncxqzh$q$, $q$Web$q$, $q$https://www.seoul.co.kr/news/2002/06/11/20020611003001$q$, $q$월드컵/ 스타플레이어 동점골 안정환 - ‘킬러본색’ 진정한 해결사$q$, $q$서울신문$q$, $q$secondary_reference$q$),
    ($q$bbncxqzh$q$, $q$Web$q$, $q$https://www.seoul.co.kr/news/2002/05/31/20020531006004$q$, $q$캠프 24시/ 피구등 45명 어젯밤 입국$q$, $q$서울신문$q$, $q$original$q$),
    ($q$bbncxqzh$q$, $q$Web$q$, $q$https://www.khan.co.kr/article/200205311813351$q$, $q$골잡이는 뒤풀이가 더 화끈해$q$, $q$경향신문$q$, $q$original$q$),
    ($q$bjj96x3t$q$, $q$Web$q$, $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003740888$q$, $q$[3시 뉴스브리핑] 박상영 "함께 외친 '할 수 있다'의 기적…나도 놀랐다"$q$, $q$SBS$q$, $q$secondary_reference$q$),
    ($q$bjj96x3t$q$, $q$Web$q$, $q$https://news.sbs.co.kr/news/endPage.do?news_id=N1003795402$q$, $q$'할 수 있다' 박상영 "그것 때문에 주위에서 힘들어했죠"$q$, $q$SBS$q$, $q$secondary_reference$q$),
    ($q$bjj96x3t$q$, $q$Web$q$, $q$https://www.sportsseoul.com/news/read/656357$q$, $q$[말말말] 전설된 박상영의 "할 수 있다" 주인공은 따로 있다$q$, $q$스포츠서울$q$, $q$secondary_reference$q$),
    ($q$bjj96x3t$q$, $q$Web$q$, $q$https://www.scourt.go.kr/portal/gongbo/PeoplePopupView.work?gubun=41&seqNum=1727$q$, $q$'할 수 있다'는 마음으로 만들어가는 인생 드라마_펜싱 국가대표 박상영 선수$q$, $q$대한민국 법원$q$, $q$secondary_reference$q$),
    ($q$bnhvbgk6$q$, $q$Web$q$, $q$https://www.spotvnews.co.kr/news/articleView.html?idxno=724708$q$, $q$"자기합리화 아닌 일상에 대한 감사" 장원영, 원영적 사고 럭키비키 어원 밝혔다('유퀴즈')$q$, $q$스포티비뉴스$q$, $q$secondary_reference$q$),
    ($q$bnhvbgk6$q$, $q$Web$q$, $q$http://v.daum.net/v/20241123210211814$q$, $q$‘럭키비키’ 썼다가 사과한 배스킨라빈스… 유행어 광고에 써도 될까 [법잇슈]$q$, $q$세계일보$q$, $q$secondary_reference$q$),
    ($q$c6bu6up2$q$, $q$Web$q$, $q$https://www.insight.co.kr/news/564536$q$, $q$오픈런 대란 ‘먼작귀’ 스크린 진출... ‘극장판 치이카와’ 9월 개봉 확정$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$c6bu6up2$q$, $q$Web$q$, $q$https://www.thescoop.co.kr/news/articleView.html?idxno=312399$q$, $q$귀여운 캐릭터에 담긴 생존의 서사… 청년들은 왜 ‘치이카와’에 빠졌나 [질문의 기술]$q$, $q$더스쿠프$q$, $q$secondary_reference$q$),
    ($q$c6bu6up2$q$, $q$Web$q$, $q$https://sports.khan.co.kr/en/article/202610012200007$q$, $q$“Chiikawa on M Countdown?” Usagi-Chiikawa-Hachiware make a surprise debut on ‘M Countdown’$q$, $q$스포츠경향$q$, $q$secondary_reference$q$),
    ($q$cg9uvyv5$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=JWZmdWP67DA$q$, $q$런던의 불닭볶음면 도전!!  //  FIRE NOODLE CHALLENGE!!$q$, $q$영국남자 Korean Englishman$q$, $q$original$q$),
    ($q$cg9uvyv5$q$, $q$Web$q$, $q$https://www.koreaboo.com/stories/true-story-behind-start-korean-fire-noodles-challenge/$q$, $q$The True Story Behind The Start Of The Korean Fire Noodles Challenge$q$, $q$Koreaboo$q$, $q$secondary_reference$q$),
    ($q$cg9uvyv5$q$, $q$Web$q$, $q$https://sg.news.yahoo.com/very-spicy-noodles-saved-company-100006829.html$q$, $q$How some very spicy noodles saved the company that pioneered Korean ramen$q$, $q$Yahoo News Singapore$q$, $q$secondary_reference$q$),
    ($q$cg9uvyv5$q$, $q$Web$q$, $q$https://www.segye.com/newsView/20240116515186$q$, $q$세계인 사로잡은 ‘K매운맛’… 먹방 넘어 ‘놀이 문화’ 되다$q$, $q$세계일보$q$, $q$secondary_reference$q$),
    ($q$cg9uvyv5$q$, $q$Web$q$, $q$https://v.daum.net/v/20240703095519806$q$, $q$덴마크 학계 “불닭볶음면 유해성 인정”…리콜사태 장기화? [푸드360]$q$, $q$헤럴드경제(다음)$q$, $q$secondary_reference$q$),
    ($q$cg9uvyv5$q$, $q$Web$q$, $q$https://www.ddaily.co.kr/page/view/2024071615451827194$q$, $q$삼양식품, ‘덴마크 불닭볶음면 리콜’ 해제…“식약처 협조 주효”$q$, $q$디지털데일리$q$, $q$secondary_reference$q$),
    ($q$chmhpbjd$q$, $q$Web$q$, $q$http://v.daum.net/v/20260719234209393$q$, $q$[전문] 김지유·허미진·한지원 '폭스클럽' 3년만 폐지.."신나게 헌팅"$q$, $q$스타뉴스$q$, $q$secondary_reference$q$),
    ($q$chmhpbjd$q$, $q$Web$q$, $q$http://v.daum.net/v/20260709194423399$q$, $q$“너 T야?” 무심코 한 마디…혐오와 차별입니다$q$, $q$국제신문$q$, $q$secondary_reference$q$),
    ($q$dj24zx6c$q$, $q$Web$q$, $q$https://www.wikitree.co.kr/articles/1174234$q$, $q$한창 잘나갔는데… 돌연 방송서 사라지더니 '뇌경색' 충격 근황 전한 코미디언$q$, $q$위키트리$q$, $q$secondary_reference$q$),
    ($q$epzwegpc$q$, $q$Web$q$, $q$https://newneek.co/@goldenax/article/36482$q$, $q$갑차기스러운데 유행 밈 소개해도 돼? 2025년 10월 최신 밈 모음$q$, $q$소마코 (뉴닉)$q$, $q$secondary_reference$q$),
    ($q$fedrc4zu$q$, $q$Web$q$, $q$https://www.gangnam.go.kr/gangnamlife/2025/html/vol355/sub01_08.html$q$, $q$제로 슈거 열풍 팩트체크 오해와 진실$q$, $q$강남구 강남라이프$q$, $q$secondary_reference$q$),
    ($q$fedrc4zu$q$, $q$Web$q$, $q$http://v.daum.net/v/20250806105034528$q$, $q$제로식품 전성시대…정말 제로일까?$q$, $q$정책브리핑$q$, $q$secondary_reference$q$),
    ($q$g2ubgtj4$q$, $q$Web$q$, $q$https://news.tf.co.kr/read/ogmeta/2372804.htm$q$, $q$[TF초점] 베스티 '연애의 조건'이 증명한 '역주행의 조건'$q$, $q$더팩트$q$, $q$secondary_reference$q$),
    ($q$g2ubgtj4$q$, $q$Web$q$, $q$https://maily.so/trendaword/posts/8mo56yqnr9p$q$, $q$[Trend A Word #622] 트렌드의 조건$q$, $q$Trend A Word$q$, $q$secondary_reference$q$),
    ($q$g2ubgtj4$q$, $q$Web$q$, $q$https://sports.khan.co.kr/article/202612231157003/amp$q$, $q$‘만인의 이상형’ 등극한 TWS···‘연애의 조건’ 공식 선공개 영상 1000만 뷰 돌파$q$, $q$스포츠경향$q$, $q$secondary_reference$q$),
    ($q$g2ubgtj4$q$, $q$Web$q$, $q$https://isplus.com/article/view/isp202612230030$q$, $q$베스티, 역주행 어디까지…‘연애의 조건’ 빌보드 글로벌 200 84위$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$g9jsxkfb$q$, $q$Web$q$, $q$https://m.yes24.com/Goods/Detail/3140566$q$, $q$SS 501 (더블에스 501) - 스페셜 미니앨범 : U R Man$q$, $q$예스24$q$, $q$secondary_reference$q$),
    ($q$g9jsxkfb$q$, $q$Web$q$, $q$https://music.bugs.co.kr/album/171081$q$, $q$SS501 Special Album - U R Man$q$, $q$벅스$q$, $q$secondary_reference$q$),
    ($q$g9jsxkfb$q$, $q$Web$q$, $q$https://mobile.busan.com/view/busan/view.php?code=20151112000091$q$, $q$샤이니 '링딩동' 수능 전 절대 듣지 마세요!$q$, $q$부산일보$q$, $q$secondary_reference$q$),
    ($q$g9jsxkfb$q$, $q$Web$q$, $q$https://www.topstarnews.net/news/articleView.html?idxno=16276953$q$, $q$A2O LITE 'NEON'·아일릿 'It's Me', 수능 금지곡 새 얼굴…'링딩동·암욜맨' 계보 잇나$q$, $q$톱스타뉴스$q$, $q$secondary_reference$q$),
    ($q$gq2zdefh$q$, $q$Web$q$, $q$https://www.themoscowtimes.com/2025/01/29/russian-pop-song-sigma-boy-becomes-a-viral-hit-while-sparking-controversy-a87772$q$, $q$Russian Pop Song ‘Sigma Boy’ Becomes a Viral Hit While Sparking Controversy$q$, $q$The Moscow Times$q$, $q$secondary_reference$q$),
    ($q$gq2zdefh$q$, $q$Web$q$, $q$https://meduza.io/feature/2025/02/02/rossiyskie-podrostki-vypuskayut-pesnyu-molodezh-so-vsego-mira-snimaet-pod-nee-tiktoki-deputat-evroparlamenta-i-sorok-sorokov-zapretit$q$, $q$Российские подростки: выпускают песню… Как «Сигма-бой» внезапно объединил Россию и Запад?$q$, $q$Meduza$q$, $q$secondary_reference$q$),
    ($q$h49br6xs$q$, $q$Web$q$, $q$https://www.xportsnews.com/article/1053880$q$, $q$[엑's 초점] '골목식당', 역대급 '홍탁집' 지났다…더 큰 자극 찾을까$q$, $q$엑스포츠뉴스$q$, $q$secondary_reference$q$),
    ($q$h49br6xs$q$, $q$Web$q$, $q$https://twig24.com/news/entertainments/broadcasting/2019/07/25/20190725500031$q$, $q$‘백종원의 골목식당’ 홍탁집 아들, 백종원 “그러면 장가 못 가는데..”$q$, $q$트윅24$q$, $q$secondary_reference$q$),
    ($q$h49br6xs$q$, $q$Web$q$, $q$https://www.hankyung.com/article/2025111281417$q$, $q$백종원이 키운 골목식당 홍탁집…3년 연속 블루리본 선정됐다$q$, $q$한국경제$q$, $q$secondary_reference$q$),
    ($q$h49br6xs$q$, $q$Web$q$, $q$https://www.xportsnews.com/article/1058600$q$, $q$[엑's 리뷰] '골목식당' 홍탁집 아들, 이제서야 진짜 '사장님' 됐다 (가로채널)$q$, $q$엑스포츠뉴스$q$, $q$secondary_reference$q$),
    ($q$h4w6zhbr$q$, $q$Web$q$, $q$https://cine21.com/news/view/?mag_id=20654$q$, $q$<네 멋대로해라>부터 <다모>까지，MBC드라마의 대반란 [3]$q$, $q$씨네21$q$, $q$secondary_reference$q$),
    ($q$h4w6zhbr$q$, $q$Web$q$, $q$https://cine21.com/news/view/?mag_id=20653$q$, $q$<네 멋대로해라>부터 <다모>까지，MBC드라마의 대반란 [4]$q$, $q$씨네21$q$, $q$secondary_reference$q$),
    ($q$h4w6zhbr$q$, $q$Web$q$, $q$https://lady.khan.co.kr/entertainment/article/3424$q$, $q$‘옥탑방 고양이’떠난 자리에 ‘다모’안착하다!$q$, $q$레이디경향$q$, $q$secondary_reference$q$),
    ($q$h4w6zhbr$q$, $q$Web$q$, $q$https://www.seoul.co.kr/news/2003/08/11/20030811029001$q$, $q$‘월화드라마 전쟁’ 최후의 승자는?$q$, $q$서울신문$q$, $q$secondary_reference$q$),
    ($q$h4w6zhbr$q$, $q$Web$q$, $q$https://www.wikitree.co.kr/articles/1129237$q$, $q$최고 ‘24.2%’ 찍은 레전드 MBC 한국 드라마, 드디어 OTT 공개$q$, $q$위키트리$q$, $q$secondary_reference$q$),
    ($q$hfm8tfmd$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=UJZqS8dyUA8$q$, $q$[#파리의연인] "애기야 가자!" 날 구해준 남자가 사실 재벌남? #4화$q$, $q$SBS 옛날 드라마 - 빽드$q$, $q$original$q$),
    ($q$hfm8tfmd$q$, $q$Web$q$, $q$https://weekly.khan.co.kr/article/7744$q$, $q$백마 탄 왕자가 사는 법$q$, $q$주간경향$q$, $q$secondary_reference$q$),
    ($q$hfm8tfmd$q$, $q$Web$q$, $q$https://v.daum.net/v/20240215120215737$q$, $q$박신양 "'애기야 가자', 사람들이 날 제정신으로 보겠나" 솔직 (유퀴즈)$q$, $q$엑스포츠뉴스$q$, $q$secondary_reference$q$),
    ($q$hfm8tfmd$q$, $q$Web$q$, $q$https://v.daum.net/v/20260314225944627$q$, $q$'데이앤나잇' 박신양 "애기야 가자, 왜 좋아하는지 아직도 모르겠다"$q$, $q$스포츠투데이$q$, $q$secondary_reference$q$),
    ($q$hfm8tfmd$q$, $q$Web$q$, $q$https://v.daum.net/v/20260617155230426$q$, $q$“애기야 가자” 최고 시청률 57.6%인데…김정은 “억울했다” 왜? (라스)$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$jnvtdwtz$q$, $q$Web$q$, $q$https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/$q$, $q$나 왜 유행 밈 소개가 영원할 거 같지? [2026년 10월 최신 밈 모음]$q$, $q$고구마팜$q$, $q$secondary_reference$q$),
    ($q$jnvtdwtz$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=xOu2GSjabOo$q$, $q$나 왜 이 순간이 영원할 것 같지? 영원할 건가 보다$q$, $q$유튜브 팬 영상$q$, $q$secondary_reference$q$),
    ($q$m8nj7cm6$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=_QrO2-ft4aw$q$, $q$[COVER] 김준수(XIA) - さくらんぼ$q$, $q$김준수 XIA$q$, $q$secondary_reference$q$),
    ($q$m8nj7cm6$q$, $q$Web$q$, $q$https://www.insight.co.kr/news/319564$q$, $q$사쿠란보 코인 탑승해 유튜브 영상 조회수 ‘떡상한’ 여캠 BJ 4명$q$, $q$인사이트$q$, $q$secondary_reference$q$),
    ($q$m8nj7cm6$q$, $q$Web$q$, $q$https://isplus.com/article/view/isp202611170053$q$, $q$최예나, 日 히트곡 ‘사쿠란보’ 리메이크…큐티스트리트 MV 지원사격$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$m9qmrhxz$q$, $q$Web$q$, $q$https://en.seoul.co.kr/news/entertainment/broadcastN/2013/09/24/20130924025002$q$, $q$한류 드라마 원조 ‘대장금’ 10주년 열기 속으로$q$, $q$서울신문$q$, $q$secondary_reference$q$),
    ($q$m9qmrhxz$q$, $q$Web$q$, $q$https://www.ajunews.com/view/20240216085722252$q$, $q$[데스크 칼럼]대장금과 홍길동$q$, $q$아주경제$q$, $q$secondary_reference$q$),
    ($q$m9qmrhxz$q$, $q$Web$q$, $q$https://news.tf.co.kr/read/ptoday/1737942.htm$q$, $q$[이철영의 정사신] 北으로 간 제주도 '귤'은 잘못이 없다$q$, $q$더팩트$q$, $q$secondary_reference$q$),
    ($q$m9qmrhxz$q$, $q$Web$q$, $q$https://www.tenasia.co.kr/article/2020012292214$q$, $q$내가 조선의 21대 왕, 영조이니라$q$, $q$텐아시아$q$, $q$secondary_reference$q$),
    ($q$m9qmrhxz$q$, $q$Web$q$, $q$https://m.cafe.daum.net/subdued20club/ReHf/5773954$q$, $q$성심당 홍시롤 판매시작 (11/9 부터)$q$, $q$다음 카페$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://www.nocutnews.co.kr/news/6573783$q$, $q$끝까지 가는 긴장감과 의외성…수록곡으로만 두기 아까운 H.O.T.의 'N.B.K.'$q$, $q$노컷뉴스$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://m.etnews.com/20160630000081$q$, $q$[ON+앨범의 역사┃H.O.T] 영원한 ‘10대들의 우상’$q$, $q$전자신문$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://www.koreatimes.co.kr/entertainment/k-pop/20260908/hot-at-30-how-5-teenagers-helped-build-k-pop$q$, $q$H.O.T. at 30: How 5 teenagers helped build K-pop$q$, $q$The Korea Times$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://www.soompi.com/article/468788wpp/h-o-ts-jang-woo-hyuk-reveals-i-designed-our-candy-costume$q$, $q$H.O.T’s Jang Woo Hyuk Reveals: “I Designed our ‘Candy’ Costume”$q$, $q$Soompi$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://www.newsis.com/view/NISX20181014_0000441909$q$, $q$[리뷰] 17년 만의 만남 "기다렸어"···H.O.T.·5만여 팬들 감격 눈물$q$, $q$뉴시스$q$, $q$secondary_reference$q$),
    ($q$mzgvq8xt$q$, $q$Web$q$, $q$https://www.khan.co.kr/article/202601291702001/$q$, $q$25년만에 뭉친 H.O.T, G마켓 설 빅세일 광고모델로$q$, $q$경향신문$q$, $q$secondary_reference$q$),
    ($q$n2jxctj2$q$, $q$Web$q$, $q$https://www.seoul.co.kr/news/2002/06/16/20020616008003$q$, $q$SKT 이시혁팀장 ‘4700만의 응원단장’에 가슴 뿌듯$q$, $q$서울신문$q$, $q$secondary_reference$q$),
    ($q$n2jxctj2$q$, $q$Web$q$, $q$https://www.seoul.co.kr/news/2002/07/02/20020702015003$q$, $q$[김성호기자가 본 종교 萬華鏡] 대~한민국, 짝짝짝 짝짝$q$, $q$서울신문$q$, $q$secondary_reference$q$),
    ($q$n3gkrzah$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=wTydpC3b_0c$q$, $q$베스트 프렌드 이름 대기$q$, $q$tripleS official$q$, $q$secondary_reference$q$),
    ($q$nwrkxzua$q$, $q$Web$q$, $q$https://www.newsfreezone.co.kr/news/articleView.html?idxno=724748$q$, $q$[인터뷰] ‘L을 가져가’ 권루트 “웃기려고 선 넘지 않아…아이들이 보고 따라 하니까요”$q$, $q$뉴스프리존$q$, $q$secondary_reference$q$),
    ($q$nwrkxzua$q$, $q$Web$q$, $q$https://careet.net/2008$q$, $q$‘L을 가져가’가 대체 무슨 뜻? 요즘 밈 해독해 드림$q$, $q$캐릿$q$, $q$secondary_reference$q$),
    ($q$nwrkxzua$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=_wAOimQdZxE$q$, $q$L을가져가이저 / 권루트$q$, $q$대충맨$q$, $q$secondary_reference$q$),
    ($q$nwrkxzua$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=-9EJSNHu9uw$q$, $q$L을가져가~#권루트챌린지 #l을가져가$q$, $q$세계줄넘기총연맹.$q$, $q$secondary_reference$q$),
    ($q$nwrkxzua$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=8QmJoyq8WQY$q$, $q$애? 에? 엘? L 을 가져가 #소래포구축제 #춤과제레미$q$, $q$춤과제레미$q$, $q$secondary_reference$q$),
    ($q$py3fd5gq$q$, $q$Web$q$, $q$https://knowyourmeme.com/memes/tralalero-tralala$q$, $q$Tralalero Tralala$q$, $q$Know Your Meme$q$, $q$secondary_reference$q$),
    ($q$py3fd5gq$q$, $q$Web$q$, $q$https://www.cbc.ca/1.7528294$q$, $q$WATCH — Why you might want to translate Italian brain rot before repeating it$q$, $q$CBC Kids News$q$, $q$secondary_reference$q$),
    ($q$py3fd5gq$q$, $q$Web$q$, $q$https://www.dailydot.com/memes/tralalero-tralala-meme-shark/$q$, $q$The Tralalero Tralala meme$q$, $q$Daily Dot$q$, $q$secondary_reference$q$),
    ($q$py3fd5gq$q$, $q$Web$q$, $q$https://v.daum.net/v/20250622070312096$q$, $q$[샷!] "볼 때마다 뇌세포 죽는 기분"$q$, $q$연합뉴스$q$, $q$secondary_reference$q$),
    ($q$py3fd5gq$q$, $q$Web$q$, $q$https://v.daum.net/v/20250922043304290$q$, $q$트랄랄레로 트랄랄라 앞에 멈춰선 아재 [뉴스룸에서]$q$, $q$한국일보$q$, $q$secondary_reference$q$),
    ($q$qpgnpt7m$q$, $q$Web$q$, $q$https://v.daum.net/v/20260826085243328$q$, $q$봉태규, 문소리와 베드신 ‘바람난 가족’ 언급..“‘야르’ 원조는 나” 시범까지 ('비밀보장')$q$, $q$스포츠조선$q$, $q$secondary_reference$q$),
    ($q$qpgnpt7m$q$, $q$Web$q$, $q$https://v.daum.net/v/20261021143511223$q$, $q$이민정 “‘야르’가 내가 원조? 20여 년 전에도 썼다. 쓰던 친구들에게 미안”$q$, $q$스포츠경향$q$, $q$secondary_reference$q$),
    ($q$qwgxkeva$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=aq-kxOZBHLQ$q$, $q$Top 5 Funny I Forgot My Airpods I Got You Moments (My Friend Became Spotify!)$q$, $q$Ultimate brainrot$q$, $q$secondary_reference$q$),
    ($q$qwgxkeva$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=x0tM_ZJByYk$q$, $q$Ranking BEST I Forgot My Airpods Trend$q$, $q$TrendCountdowns$q$, $q$secondary_reference$q$),
    ($q$qwgxkeva$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=Ux42Nk7BjtQ$q$, $q$[#Daybreak] POV. 에어팟 안 가져 왔을 때 🎧$q$, $q$데이브레이크$q$, $q$secondary_reference$q$),
    ($q$qwgxkeva$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=TFf_PIpSJpo$q$, $q$POV: You Forgot Your AirPods 📚🎤$q$, $q$RedeemerU$q$, $q$secondary_reference$q$),
    ($q$qzn5gs9f$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=CEeI4XUeUFo$q$, $q$ADDICTED - 지수 (JISOO) | SBS 261108 방송$q$, $q$SBSKPOP X INKIGAYO$q$, $q$original$q$),
    ($q$qzn5gs9f$q$, $q$Web$q$, $q$https://www.wikitree.co.kr/articles/1173997$q$, $q$블랙핑크 지수 라우럴 뜻 뭐길래$q$, $q$위키트리$q$, $q$secondary_reference$q$),
    ($q$qzn5gs9f$q$, $q$Web$q$, $q$https://www.koreadaily.com/article/20261110154828138$q$, $q$지수, 자기 ‘라우럴’ 밈도 직접 써먹네$q$, $q$미주중앙일보$q$, $q$secondary_reference$q$),
    ($q$qzn5gs9f$q$, $q$Web$q$, $q$https://www.etoday.co.kr/news/view/2664143$q$, $q$2026년 밈 총정리…올해 나의 한국인 %는?$q$, $q$이투데이$q$, $q$secondary_reference$q$),
    ($q$qzn5gs9f$q$, $q$Web$q$, $q$https://maily.so/trendaword/posts/wdr98q59olx$q$, $q$[Trend A Word #654] ???: “트워드 최고! 트워드 짱!!” 트워드: “라우럴.”$q$, $q$트렌드어워드$q$, $q$secondary_reference$q$),
    ($q$qzn5gs9f$q$, $q$Web$q$, $q$https://news.nate.com/view/20261118n34073$q$, $q$지수, '인기가요' 무대 "라우럴" 밈 직접 썼다…화려한 비주얼에 정직한 발음$q$, $q$뉴스1$q$, $q$secondary_reference$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20051229190614054$q$, $q$[스포츠월드]장동민, 유행어 그까이꺼 대~충 만들었죠$q$, $q$세계일보$q$, $q$original$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://lady.khan.co.kr/khlady.html?mode=view&code=116&artid=6137$q$, $q$‘봉숭아학당’의 경비아저씨로 인기 상종가 개그맨 장동민$q$, $q$레이디경향$q$, $q$original$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20060409083015905$q$, $q$<인터뷰> 경비복 대신 '추리닝' 입은 장동민$q$, $q$연합뉴스$q$, $q$original$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20110621150539995$q$, $q$장동민 "그까이꺼 대충 아버지 말투" 법정소송까지 갈뻔했다?$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20051225000611549$q$, $q$'그까이꺼' 장동민, '출산드라' 김현숙 코미디 우수상 동반 수상$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20170520101929951$q$, $q$"그까이꺼 대충"..'개콘' 봉숭아학당 6년만 재개교$q$, $q$스타뉴스$q$, $q$secondary_reference$q$),
    ($q$ra86attn$q$, $q$Web$q$, $q$http://v.daum.net/v/20051207140615039$q$, $q$2005년 베스트 유행어는?$q$, $q$스타뉴스$q$, $q$secondary_reference$q$),
    ($q$rqjcm7af$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=VK3rqP3qZk8$q$, $q$곶감 챌린지 리믹스하면 찾아가서 구독해드림$q$, $q$왜요쌤$q$, $q$original$q$),
    ($q$rqjcm7af$q$, $q$Web$q$, $q$https://m.news.nate.com/view/20261224n03735$q$, $q$'상주곶감축제' 내년 1월22~24일 개최$q$, $q$데일리한국$q$, $q$secondary_reference$q$),
    ($q$rqjcm7af$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=ERUgWMyYpcM$q$, $q$곶감 챌린지$q$, $q$왜요쌤$q$, $q$original$q$),
    ($q$rqjcm7af$q$, $q$Web$q$, $q$https://luckyvicky.moamoang.co.kr/trends/gotgam-challenge/$q$, $q$곶감 챌린지 뜻｜미안 이제 곶감 노래와 원본 영상$q$, $q$럭키비키모아$q$, $q$secondary_reference$q$),
    ($q$rqjcm7af$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=_JfIeFfPTPI$q$, $q$곶감 축제 이제 곶감$q$, $q$왜요쌤$q$, $q$secondary_reference$q$),
    ($q$rst6agpj$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=_lF4O8-D_GA$q$, $q$생생우동 1997 11 09$q$, $q$농심기획$q$, $q$original$q$),
    ($q$rst6agpj$q$, $q$Web$q$, $q$http://v.daum.net/v/20150308210207974$q$, $q$'섹션' 김현주 '국물이 끝내줘요' CF 뒷얘기$q$, $q$스포츠조선$q$, $q$secondary_reference$q$),
    ($q$rst6agpj$q$, $q$Web$q$, $q$http://v.daum.net/v/20241016164202881$q$, $q$“국물이 끝내줘요”...국민 유행어가 불편했다는 김현주$q$, $q$매일경제$q$, $q$secondary_reference$q$),
    ($q$rst6agpj$q$, $q$Web$q$, $q$https://news.bizwatch.co.kr/article/consumer/2026/03/25/0028$q$, $q$[그때 그 광고]30년째 '국물이 끝~내주는' 그 우동$q$, $q$비즈워치$q$, $q$secondary_reference$q$),
    ($q$rst6agpj$q$, $q$Web$q$, $q$https://knnews.co.kr/news/articleView.php?idxno=314192$q$, $q$[생활]우동 한그릇 "끝내줘요"$q$, $q$경남신문$q$, $q$secondary_reference$q$),
    ($q$tj5rze52$q$, $q$Web$q$, $q$https://v.daum.net/v/20261113225918072$q$, $q$"한국인은 언제든 마시잖아"…외국인에 뚱바 양보했다가 생긴 일$q$, $q$머니투데이$q$, $q$secondary_reference$q$),
    ($q$tj5rze52$q$, $q$Web$q$, $q$https://v.daum.net/v/20261114105524031$q$, $q$"너는 한국인이라 언제든 마시잖아"…공항서 '뚱바' 양보한 시민에 '특별한 선물'$q$, $q$아시아경제$q$, $q$secondary_reference$q$),
    ($q$tj5rze52$q$, $q$Web$q$, $q$https://v.daum.net/v/20261116110923475$q$, $q$빙그레, 바나나맛우유 명예 앰배서더 첫 모집…10명 선정$q$, $q$연합뉴스$q$, $q$secondary_reference$q$),
    ($q$tj5rze52$q$, $q$Web$q$, $q$https://v.daum.net/v/20261116093840350$q$, $q$"넌 언제든 먹잖아"...외국인에 '뚱바' 양보한 한국인, 깜짝 결말$q$, $q$머니투데이$q$, $q$secondary_reference$q$),
    ($q$u5w3wz3t$q$, $q$Web$q$, $q$https://www.osen.co.kr/article/G1110332720$q$, $q$초능력부터 물총까지..역대급 레이스 5 [달려라 런닝맨③]$q$, $q$OSEN$q$, $q$secondary_reference$q$),
    ($q$u5w3wz3t$q$, $q$Web$q$, $q$https://www.fnnews.com/news/202006281746265774$q$, $q$'런닝맨' 초능력자 설정에 멤버들 '민망' "어우 창피해"$q$, $q$파이낸셜뉴스(뉴스1)$q$, $q$secondary_reference$q$),
    ($q$u5w3wz3t$q$, $q$Web$q$, $q$https://thetvdb.com/series/running-man/episodes/5942482$q$, $q$런닝맨 - 개리's Week - 라스트 최강자전$q$, $q$TheTVDB$q$, $q$secondary_reference$q$),
    ($q$ujgvhuha$q$, $q$Web$q$, $q$https://www.segye.com/newsView/20261018512762$q$, $q$차 뒤집힌 채 드라이브스루?…테슬라 공중부양 ‘로드스터’에 올라탄 글로벌 밈$q$, $q$세계일보$q$, $q$secondary_reference$q$),
    ($q$ujgvhuha$q$, $q$Web$q$, $q$https://news.jkn.co.kr/post/1039975$q$, $q$공중제비 테슬라 로드스터에 한국형 AI 패러디 확산$q$, $q$재경일보$q$, $q$secondary_reference$q$),
    ($q$ujgvhuha$q$, $q$Web$q$, $q$https://www.newstong.co.kr/view3.aspx?seq=14759606$q$, $q$[소셜＋] '한문철 바빠지겠네'…하늘 나는 테슬라에 쏟아진 'K-패러디'$q$, $q$연합뉴스(뉴스통)$q$, $q$secondary_reference$q$),
    ($q$ujgvhuha$q$, $q$Web$q$, $q$https://www.marketing-interactive.com/from-flying-mice-to-grounded-volvos-brands-react-to-tesla-s-flying-car$q$, $q$From flying mice to grounded Volvos, brands react to Tesla’s flying car$q$, $q$Marketing-Interactive$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://knowyourmeme.com/memes/tralalero-tralala$q$, $q$Tralalero Tralala$q$, $q$Know Your Meme$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://knowyourmeme.com/memes/italian-brainrot-ai-italian-animals$q$, $q$Italian Brainrot / AI Italian Animals$q$, $q$Know Your Meme$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://www.cbc.ca/1.7528294$q$, $q$WATCH — Why you might want to translate Italian brain rot before repeating it$q$, $q$CBC Kids News$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://news.nate.com/view/20250630n34273$q$, $q$넵튠 '무한의 계단', 브레인롯 앙코르 이벤트 진행…'각성 퉁퉁퉁 사후르' 선물$q$, $q$네이트 뉴스(엑스포츠뉴스)$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://www.hankookilbo.com/News/Read/A2025092114530005837$q$, $q$트랄랄레로 트랄랄라 앞에 멈춰선 아재$q$, $q$한국일보$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://www.pointdaily.co.kr/news/articleView.html?idxno=252572$q$, $q$넵튠 ‘무한의 계단’, 숏폼 영상 공모전 및 브레인롯 이벤트 실시$q$, $q$포인트데일리$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://www.news1.kr/society/general-society/5787840$q$, $q$[기자의 눈] "트랄랄레로 트랄랄라"…'뇌썩음' 시대$q$, $q$뉴스1$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://times.seoultech.ac.kr/reports?category=132&idx=22188$q$, $q$“트랄라레오 트랄랄라, 퉁퉁퉁 사후르”… 이탈리안 브레인 롯, 작별 고해$q$, $q$서울과학기술대 신문$q$, $q$secondary_reference$q$),
    ($q$us5jg4gj$q$, $q$Web$q$, $q$https://www.openads.co.kr/content/contentDetail?contsId=15939$q$, $q$칠 가이 가고 트랄랄레로 트랄랄라 왔다, 이탈리안 브레인 롯의 의미$q$, $q$소마코(오픈애즈)$q$, $q$secondary_reference$q$),
    ($q$uvft4u9n$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=LoWCjHz5tbk$q$, $q$힐러차이 줴줴이야$q$, $q$저라뎃 JUSTLIKETHAT$q$, $q$original$q$),
    ($q$uvft4u9n$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=i98ulRYb6Jg$q$, $q$왜요쌤 – 줴줴이야 (feat.원더재빈) (Official Music Video)$q$, $q$EPIDEMI ENTERTAINMENT$q$, $q$secondary_reference$q$),
    ($q$uvft4u9n$q$, $q$Web$q$, $q$https://www.inven.co.kr/board/maple/2298/230967$q$, $q$아 줴줴이야$q$, $q$메이플스토리 인벤$q$, $q$secondary_reference$q$),
    ($q$uvft4u9n$q$, $q$Web$q$, $q$https://v.daum.net/v/20261128093132925$q$, $q$신민아 ‘샤갈’ 이어 김우빈 ‘줴줴이야’$q$, $q$TV리포트$q$, $q$secondary_reference$q$),
    ($q$v2kq6jp9$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=hBwaYS1qyZo$q$, $q$[이휘재의 인생극장] 첫방! "가난한 애인과 결혼? vs 애인을 버리고 돈 많은 여자"$q$, $q$올끌 (All of MBClassic)$q$, $q$original$q$),
    ($q$v2kq6jp9$q$, $q$Web$q$, $q$https://www.iwjnews.com/news/articleView.html?idxno=42525$q$, $q$[비로봉에서] 각자의 인생극장...“그래! 결심했어”$q$, $q$원주신문$q$, $q$secondary_reference$q$),
    ($q$v2kq6jp9$q$, $q$YouTube$q$, $q$https://www.youtube.com/shorts/tpaGXr1o9kM$q$, $q$그래, 결심했어!$q$, $q$진주시의회$q$, $q$secondary_reference$q$),
    ($q$v2kq6jp9$q$, $q$Web$q$, $q$https://brunch.co.kr/@a627c59722bf468/9$q$, $q$#9. 그래! 결심했어! 선택의 기로에 서있는 그대에게$q$, $q$브런치$q$, $q$secondary_reference$q$),
    ($q$vmyzpbcj$q$, $q$Web$q$, $q$https://v.daum.net/v/20261115220922269$q$, $q$“진영과 나, 너와 나는 어떤 사이일까”..박진영, 훈훈한 외모로 여심 저격$q$, $q$OSEN$q$, $q$secondary_reference$q$),
    ($q$vmyzpbcj$q$, $q$Web$q$, $q$https://v.daum.net/v/20261123081806621$q$, $q$박진영 얼굴에는 감동이 있다$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$vmyzpbcj$q$, $q$Web$q$, $q$https://v.daum.net/v/20261204103454765$q$, $q$박진영, ‘유퀴즈’ 출격 앞두고 반전 매력 발산$q$, $q$스포츠서울$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20080427070612138$q$, $q$'복불복'의 재발견, '1박2일'$q$, $q$연합뉴스$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20080630073215799$q$, $q$[상반기결산 ②] '넘치는 유행어' 신상·냉큼오슈·멋져부러~$q$, $q$일간스포츠$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20060928182113245$q$, $q$"복걸복 아니라 복불복입니다" 우리말 지킴이 농학박사 성제훈씨$q$, $q$국민일보$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20071015115210015$q$, $q$'1박2일' VS '무한도전' 캐릭터부터 콘셉트까지 닮은꼴 시청자 반응은?$q$, $q$뉴스엔$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=awjiml5PLSI$q$, $q$[1박2일 스페셜] 1박2일의 첫번째 저녁식사 복불복?! "충북 영동"│KBS 070805 방송$q$, $q$KBS Entertain: 깔깔티비$q$, $q$original$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20040216103149449$q$, $q$노대통령 "국민합의 한단계 높여"(종합)$q$, $q$연합뉴스$q$, $q$secondary_reference$q$),
    ($q$wtcrevxq$q$, $q$Web$q$, $q$https://v.daum.net/v/20060904143903339$q$, $q$'판교 로또'에도 '복불복'있다$q$, $q$머니투데이$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$https://v.daum.net/v/ibB60aWFq4$q$, $q$먹방의 원조는 구봉서, 농심라면 모델로 맹활약$q$, $q$중앙일보$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$https://news.bizwatch.co.kr/article/consumer/2025/01/06/0012$q$, $q$"형님 먼저, 아우 먼저"…'50살' 농심라면 다시 나온다$q$, $q$비즈워치$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$https://www.madtimes.co.kr/news/articleView.html?idxno=2802$q$, $q$[Ad Classic] 의좋은 형제, 1975$q$, $q$매드타임스$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$https://www.ceoscoredaily.com/page/view/2025010612002365015$q$, $q$농심, 창립 60주년 맞아 추억의 ‘농심라면’ 재출시$q$, $q$CEO스코어데일리$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$https://www.etoday.co.kr/news/view/1775732$q$, $q$농심, 미국판 ‘형님먼저 아우먼저’ 신라면 광고 화제$q$, $q$이투데이$q$, $q$secondary_reference$q$),
    ($q$xawqwxax$q$, $q$Web$q$, $q$http://v.daum.net/v/20250310013713438$q$, $q$“형님 먼저 아우 먼저”… 라면·음료, 추억의 단종 제품 돌아온다$q$, $q$조선일보$q$, $q$secondary_reference$q$),
    ($q$xb493bq3$q$, $q$Web$q$, $q$https://gogumafarm.kr/%EB%82%98-%EC%99%9C-%EC%9C%A0%ED%96%89-%EB%B0%88-%EC%86%8C%EA%B0%9C%EA%B0%80-%EC%98%81%EC%9B%90%ED%95%A0-%EA%B1%B0-%EA%B0%99%EC%A7%80-2026%EB%85%84-10%EC%9B%94-%EC%B5%9C%EC%8B%A0-%EB%B0%88-%EB%AA%A8/$q$, $q$2026년 10월 최신 밈 모음$q$, $q$고구마팜$q$, $q$secondary_reference$q$),
    ($q$xb493bq3$q$, $q$Web$q$, $q$https://www.specialtimes.co.kr/news/articleView.html?idxno=487270$q$, $q$‘일일 경찰관’ 아일릿, 경기 남양주 초등학교서 청소년 안전 지킴이 활동$q$, $q$스페셜타임스$q$, $q$secondary_reference$q$),
    ($q$xb493bq3$q$, $q$Web$q$, $q$https://news.nate.com/view/20261028n19060$q$, $q$아이유X아일릿 원희, 투샷 화제성 폭발$q$, $q$셀럽미디어$q$, $q$secondary_reference$q$),
    ($q$xb493bq3$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=2gEeUfs0bQI$q$, $q$[냉장고를 부탁해] 〈체포하겠어〉 챌린지$q$, $q$JTBC Entertainment$q$, $q$secondary_reference$q$),
    ($q$xedax3m5$q$, $q$Web$q$, $q$https://www.newswire.co.kr/newsRead.php?no=33365$q$, $q$‘안 나오면 쳐들어간다’ 쾌변 요구르트의 효과 드디어 밝혀진다.$q$, $q$뉴스와이어(파스퇴르유업)$q$, $q$secondary_reference$q$),
    ($q$xedax3m5$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=PTdZRzIXSdg$q$, $q$안 나오면 쳐들어간다 쿵짜작 쿵짝 | 프란체스카 MBC050516방송$q$, $q$오분순삭$q$, $q$secondary_reference$q$),
    ($q$xedax3m5$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=g9pRjTgl7IQ$q$, $q$안나오면 쳐들어간다 (독촉가) (KY.5000)$q$, $q$KY Karaoke$q$, $q$secondary_reference$q$),
    ($q$xedax3m5$q$, $q$Web$q$, $q$http://v.daum.net/v/20210720110722315$q$, $q$미스트롯 출신 김유선, 신곡 '안 나오면 쳐들어간다' 발매$q$, $q$뉴시스$q$, $q$secondary_reference$q$),
    ($q$xedax3m5$q$, $q$Web$q$, $q$https://v.daum.net/v/20250904153643740$q$, $q$롯데웰푸드, 파스퇴르 쾌변 출시 20주년 브랜드 필름$q$, $q$베이비뉴스$q$, $q$secondary_reference$q$),
    ($q$zcg68bbz$q$, $q$YouTube$q$, $q$https://www.youtube.com/watch?v=WY4ewfj90Zc$q$, $q$'괜찮아' 밈 원작자 드디어 찾았습니다 / 스브스뉴스$q$, $q$스브스뉴스$q$, $q$secondary_reference$q$),
    ($q$zcg68bbz$q$, $q$Web$q$, $q$https://gogumafarm.kr/?p=35825$q$, $q$밈 몰라도 (안) 괜찮아 딩딩딩딩딩~ [2025년 1월 최신 밈 모음]$q$, $q$고구마팜$q$, $q$secondary_reference$q$),
    ($q$zcg68bbz$q$, $q$Web$q$, $q$https://www.esquirekorea.co.kr/article/1875812$q$, $q$NCT 위시도 빠졌다! SNS 화제의 괜찮아 딩딩딩딩 챌린지$q$, $q$에스콰이어 코리아$q$, $q$secondary_reference$q$),
    ($q$zcg68bbz$q$, $q$Web$q$, $q$https://memetranslate.substack.com/p/korean-memes-im-okayding-ding-ding$q$, $q$Korean Memes: I'm Okay...Ding Ding Ding!$q$, $q$Meme Translate$q$, $q$secondary_reference$q$),
    ($q$zsfh8dr5$q$, $q$Web$q$, $q$https://www.spotvnews.co.kr/news/articleView.html?idxno=376540$q$, $q$[단독]'도전! 골든벨', 코로나 여파로 제작 중단…"등교 가능해야 재개"$q$, $q$스포티비뉴스$q$, $q$secondary_reference$q$),
    ($q$zsfh8dr5$q$, $q$Web$q$, $q$https://www.imaeil.com/page/view/2004062208154137326$q$, $q$근거 없는 의혹에 시달리는 '도전 골든벨'$q$, $q$매일신문$q$, $q$secondary_reference$q$),
    ($q$zsfh8dr5$q$, $q$Web$q$, $q$https://www.imaeil.com/page/view/2008041907342384123$q$, $q$골든벨 울린 대구·경북 12명, 그들은 지금…$q$, $q$매일신문$q$, $q$secondary_reference$q$),
    ($q$zsfh8dr5$q$, $q$Web$q$, $q$https://kbmaeil.com/article/20250617500249$q$, $q$영어랑 친해진 청도 풍각중학교의 영어 골든벨 대회$q$, $q$경북매일$q$, $q$secondary_reference$q$)
  ) v(short_id, platform, url, title, publisher, role)
  join public.memes m on m.short_id = v.short_id;

do $do$
begin
  if (select count(*) from public.memes where moderation_status = 'approved' and short_id in ('2au7br9f', '3qc4nr6p', '3t93h8ru', '3zm24ew8', '64u6wftq', '68jvjktr', '6jh86zgk', '6mshw7z9', '6umhkq5y', '793w6xjv', '7hgpw8mh', '825zwnk4', '8kdqbymh', 'a8txvsut', 'a9zmnefq', 'acm59har', 'aufsna4z', 'bbncxqzh', 'bjj96x3t', 'bnhvbgk6', 'c6bu6up2', 'cg9uvyv5', 'chmhpbjd', 'dj24zx6c', 'epzwegpc', 'fedrc4zu', 'g2ubgtj4', 'g9jsxkfb', 'gq2zdefh', 'h49br6xs', 'h4w6zhbr', 'hfm8tfmd', 'jnvtdwtz', 'm8nj7cm6', 'm9qmrhxz', 'mzgvq8xt', 'n2jxctj2', 'n3gkrzah', 'nwrkxzua', 'py3fd5gq', 'qpgnpt7m', 'qwgxkeva', 'qzn5gs9f', 'ra86attn', 'rqjcm7af', 'rst6agpj', 'tj5rze52', 'u5w3wz3t', 'ujgvhuha', 'us5jg4gj', 'uvft4u9n', 'v2kq6jp9', 'vmyzpbcj', 'wtcrevxq', 'xawqwxax', 'xb493bq3', 'xedax3m5', 'zcg68bbz', 'zsfh8dr5')) <> 59 then
    raise exception 'a document is no longer public';
  end if;
  if (select count(*) from public.memes where moderation_status = 'approved') <> 1104 then
    raise exception 'the number of public documents changed';
  end if;
end $do$;

update public.meme_media r set review_state = 'rejected', reviewer_note = '방송을 다시 올린 팬 채널이라 내림' from public.memes m, public.media_sources v
 where m.id = r.meme_id and v.id = r.source_id and m.short_id = 'm9qmrhxz' and v.external_id = 'IR3nlASAtk8' and r.review_state = 'approved';

update public.meme_sources s set title = v.title from (values
  ('8ea89844-44a7-41bd-b8cf-85a438e2f6d9'::uuid, $q$시작부터 끝까지 모든 걸 복불복으로 정하는 복불복 여행 | KBS 100801 방송$q$),
  ('fc21e897-6a25-484a-8e15-5bd37c54f72e'::uuid, $q$[올드라마] “아프냐, 나도 아프다” 폐인 양산한 격정 ‘다모’$q$),
  ('93bc1598-2180-424f-8c35-4f7c70be9269'::uuid, $q$다모(드라마) — 나무위키$q$),
  ('b1017b3d-420a-4fe4-b657-932c50faa423'::uuid, $q$' 아프냐, 나도 아프다 ' 명대사를 남겼던 ＜다모＞로 인해 생긴 신조어는? l #대한외국인 l #MBCevery1 l EP.200$q$),
  ('404748b9-249c-421b-bb44-c8711a61333f'::uuid, $q$[EBS] 원영적 사고의 특별함도 알고~ 원영이도 보고~🥹 | 완전 럭키비키잖아~ | #지식채널e$q$),
  ('6f4f0274-af97-4648-a72c-966a67f11a3c'::uuid, $q$원영적 사고 — 나무위키$q$),
  ('defca382-b384-49e9-a794-fb7cf2db129a'::uuid, $q$[MV] SS501 _ U R Man$q$),
  ('c11bf40e-f4b2-4e36-a581-91ff172c6845'::uuid, $q$"국물이 끝내줘요" 우동 광고 찍고 대박 난 여배우의 현재$q$),
  ('33d33869-373c-4045-a5ad-430b55f2a342'::uuid, $q$국물이 끝내줘요! 생생우동 🍜 | 농심 생생우동$q$),
  ('386abe2c-fa9a-42b1-b20c-fd2904e9321c'::uuid, $q$응원의 미친 열기가 느껴지십니까? 축구가 한국 사람들을 미치게 만든 날 | 2002월드컵 16강 진출 직후 레전드 현장 분위기$q$),
  ('3188d521-8fbd-4caa-95b6-0344a7c3bb73'::uuid, $q$붉은악마 응원 구호 주인은?... 신해철 저작권 '논란'$q$),
  ('b9e947e9-0f20-4a53-ade9-e00c63049725'::uuid, $q$대한민국 축구 국가대표팀/응원가 — 나무위키$q$),
  ('f37aad7a-0d90-4375-8dab-5e9f771f5fcb'::uuid, $q$[#again_playlist]오~ 필승 코리아!⚽🔴 대한민국 월드컵 응원가 모음 | KBS 방송$q$),
  ('eb054545-dd26-4cd4-9f0a-f3f9067b8069'::uuid, $q$파리의 연인 4회 핵심만 다시 또보기🔎＂애기야 가자＂ 《박신양, 김정은, 이동건, 김서형 / 드라마 또보기 / 스브스캐치》$q$),
  ('fccbe9ac-5180-4b48-9804-3b9e63f0ffbc'::uuid, $q$박신양 "파리의 연인 '애기야 가자' 대사…날 제정신으로 보겠나 걱정"(유퀴즈) : 네이트 연예$q$),
  ('0dff2743-074b-4517-84cc-24b0992d88aa'::uuid, $q$파리의 연인 — 나무위키$q$),
  ('76ba42c4-bd3c-4724-9882-b847482497ca'::uuid, $q$레전드 명장면 애기야 가자!! #파리의연인$q$),
  ('24a2de85-800b-4d50-8173-ea8f9098473a'::uuid, $q$붐 '안 나오면 쳐들어간다'로 아일릿 신곡 '잇츠미' 집어삼켰다…"정식 음원 주세요"$q$),
  ('4504d9c3-f5cf-4b3c-be9d-4098f8adf8c7'::uuid, $q$불닭볶음면 — 나무위키$q$),
  ('82e2961d-e8bd-417e-8261-2ccee27c8b05'::uuid, $q$영국 고등학생들에게 불닭볶음면을 줘봤더니…?ㅎ🔥🥵 얘들아 미안…;;🚽$q$),
  ('8bc69650-121f-4854-aade-919deab6bc65'::uuid, $q$봉숭아 학당(개그콘서트) — 나무위키$q$),
  ('f3794529-a654-46ae-b42a-f28a432e6550'::uuid, $q$[크큭티비] 봉숭아학당 : 311회 그까이거 대~충~! #장동민 #경비아저씨 #그까이꺼 #가을소풍$q$),
  ('3b2fea38-565b-4c4d-b455-85381ed6a3c7'::uuid, $q$홍시 — 나무위키$q$),
  ('26355734-3f27-4a66-a702-2fea1e78ed95'::uuid, $q$홍시 — 나무위키$q$),
  ('feef1ca6-faa2-4163-9f70-34ba0fcfe0fc'::uuid, $q$[교육일기] “홍시 맛이 나서 홍시라는 것인데...”$q$),
  ('3e248a0e-9ce3-4880-9e48-a913356a1bf5'::uuid, $q$우원재 — 나무위키$q$),
  ('2c2b76e5-0c61-464f-b9d7-911546c4ab86'::uuid, $q$[폭스클럽] EP.1 여자들의 헌팅준비 과정$q$),
  ('97aa9f5e-9a98-497c-91fb-71c115472682'::uuid, $q$언니 T발 C야? 모음집 #멀티벌스 #밈고리즘 #폭스클럽 #shorts$q$),
  ('acca8f91-a4dd-447a-93dd-49e66b9ae702'::uuid, $q$백종원의 골목식당/홍은동 포방터시장 — 나무위키$q$),
  ('1751add6-1cdb-479b-9944-e016ddd78011'::uuid, $q$대한민국 축구 역사의 명장면, 안정환의 골든골✨ 2002 FIFA 월드컵 한국/일본 | 16강 연장전 | 대한민국 VS 이탈리아$q$),
  ('c03f8d94-99ee-4e8b-84e2-a282065dcc91'::uuid, $q$가을동화 — 나무위키$q$),
  ('2e0f21f8-4623-4bf5-a7c7-2116a4249dd2'::uuid, $q$[올 타임 레전드] 명대사의 시작 ＂얼마면 될까?＂ 〈가을동화〉 中 [연중 라이브] | KBS 201009 방송$q$),
  ('5f5ac470-3d5e-4ae5-bca0-cdebff837a42'::uuid, $q$[N년전 급상승] 비주얼 맛집 가을동화✨️ 원빈 띵장면 얼마면 될까? 사랑도 FLEX | KBS 방송$q$),
  ('a120c8c4-20b8-4172-aeab-5ad1ce8b495f'::uuid, $q$원빈 한방에 뜨게 한 명대사 "얼마면 돼?" - 연예 | 기사 - 더팩트$q$),
  ('0fc495de-039f-46d4-83a1-496fcf99bb6c'::uuid, $q$상어 가족 — 나무위키$q$),
  ('e29facd6-4705-4636-a47e-ca30f6d3981d'::uuid, $q$아기상어 | 상어가족 | 동물동요 | @BabyShark_Korean 핑크퐁! 인기동요$q$),
  ('a633c11f-804a-4178-8104-04f6988aff84'::uuid, $q$Baby Shark Dance | #babyshark Most Viewed Video | Animal Songs | PINKFONG Songs for Children$q$),
  ('17cdc6cf-12ac-41da-b49b-900135ff6a53'::uuid, $q$캔디(H.O.T.) — 나무위키$q$),
  ('a03e4624-e13e-4f1b-bdbf-f8f939aa2d98'::uuid, $q$H.O.T. 'Candy' MV$q$),
  ('e41576f5-4d3a-4de9-b031-281482219691'::uuid, $q$광고/유행어 — 나무위키$q$),
  ('e95ac5be-7fbf-4d97-8c0d-71262f2db11c'::uuid, $q$티라미수 케익 — 나무위키$q$),
  ('542b90ee-3a06-4ad6-9d11-04ae47e7bb73'::uuid, $q$티라미수 케익 밈 본인 등판 #김성철 의 챌린지를 공개합니다🍰$q$),
  ('aa9c642d-1306-45b8-b92d-7b6aaffc6fbf'::uuid, $q$WE ARE THE NIGHT (위아더나잇) '티라미수케익 (Tiramisu Cake)' MV$q$),
  ('026530cb-769c-441c-aafe-9d93ef9c5ee2'::uuid, $q$さくらんぼ — 나무위키$q$),
  ('f2b96cc4-7b74-4bc0-af65-dcd393eed4ee'::uuid, $q$[세로캠] さくらんぼ(사쿠란보) | 김준수(XIA)$q$),
  ('4273aa4b-b483-4dae-9a9c-50be1d2991f1'::uuid, $q$SKY 캐슬 — 나무위키$q$),
  ('adb77fcb-f7e8-4394-9472-df9b4817661c'::uuid, $q$[JTALK] 'SKY 캐슬' 염정아 편, 아갈머리 대사에 쾌감$q$),
  ('838b9ec9-966b-4d3c-9618-78aa931acbef'::uuid, $q$"죄책감 줄여보자" 열풍 불었던 '제로슈거' 소주, 알고 보니… / JTBC 뉴스룸$q$),
  ('64e11b88-da2a-40f3-ad28-6f8a26da8d36'::uuid, $q$런닝맨 초능력 특집 — 나무위키$q$),
  ('974d7fe9-5f2c-4d28-a72a-5e35b4496dc9'::uuid, $q$[런닝맨] 초능력 대전 2011 오리지널: 초능력을 찾아라| RunningMan EP.74$q$),
  ('1fa9a5ef-984a-49d0-af02-1842da12e51e'::uuid, $q$박상영 — 나무위키$q$),
  ('7a8f0da2-4d06-43dd-9cfa-87ff660c3339'::uuid, $q$할 수 있 다ㅣ올림픽은 MBCㅣ2016 리우올림픽 펜싱 에페 결승 박상영 : 게자 임레$q$),
  ('f144edd7-3889-459d-904f-019903e61e77'::uuid, $q$멘붕스쿨 — 나무위키$q$),
  ('669704e4-98b0-4d8c-9929-498e56948c7d'::uuid, $q$NewJeans (뉴진스) 'Hype Boy' Official MV (MINJI ver.)$q$),
  ('ff74ad38-33a6-4ae9-9bc3-d5eb3f0b3222'::uuid, $q$Hype Boy — 나무위키$q$),
  ('11892431-67c2-4f0a-b0f5-788aac846a58'::uuid, $q$NewJeans (뉴진스) 'Hype Boy' Official MV (Performance ver.1)$q$),
  ('f2701a32-d212-4cec-a5ee-88274aee622a'::uuid, $q$KHÔNG SAO CẢ - 7dnight "khó chịu vô cùng" khiến khán giả phải nhún nhảy |Rap Việt 2024 [Performance]$q$),
  ('3077e3fe-45ca-4d9d-8745-df106a291ace'::uuid, $q$'빛나리' 최성훈, 별명 따라 발모제 사업가로 활동$q$),
  ('5d5b9d97-c183-4393-9a99-e750f3c2be32'::uuid, $q$[빛나리 최성훈을 만나다] 현시점 '근황 궁금 연예인' 1순위.. 완전 잠적 후 무려 25년만의 첫 인터뷰$q$),
  ('b4fea15d-6271-4c28-94f1-b54e07e8e495'::uuid, $q$오늘은 좋은 날 — 나무위키$q$),
  ('b1833c7d-b030-41cd-b99d-55899e6cb428'::uuid, $q$Tell Me — 나무위키$q$),
  ('f6648c32-99c6-458c-9b9c-e5f1112ce2f3'::uuid, $q$Wonder Girls - Tell Me, 원더걸스 - 텔미, Music Core 20070908$q$),
  ('3ea1fedc-0a79-48b6-bf5e-846106bf92b8'::uuid, $q$Wonder Girls "Tell me" M/V$q$),
  ('2c14f562-bdf7-4bdc-85ae-19d8d7cd29df'::uuid, $q$천연 고무 짜기$q$),
  ('a241b837-e52e-41ce-b3dc-ebb415d45d1f'::uuid, $q$요즘 자식들의 사랑 표현법…엄마 향한 ‘애정 밈’ SNS에 확산$q$),
  ('16b887e3-8eb2-4d2a-a326-ca3ccaa33893'::uuid, $q$【MV】可愛くてごめん／高嶺のなでしこ【HoneyWorks】$q$),
  ('fecca5f6-8827-47c7-9d21-09d9e30a263d'::uuid, $q$귀여워서 미안해 — 위키백과$q$),
  ('728cb748-bf2f-46c3-ac7b-094ddbdd58fa'::uuid, $q$【파파인X아이】 귀여워서 미안해! 「한국어 커버」 ( 可愛くてごめん Korean Cover)$q$),
  ('aea89b1d-b8c2-4002-8bfb-56a1bca497f0'::uuid, $q$PPAP(펜-파인애플-애플-펜) — 나무위키$q$),
  ('80f0f774-9cb0-4497-af95-7853b31de994'::uuid, $q$PIKOTARO - PPAP (Pen Pineapple Apple Pen) (Long Version) (Official Video) [Ultra Records]$q$),
  ('ea90d1f4-af87-4bb7-80b6-e6aab2b28db0'::uuid, $q$[도전 골든벨] 1대 골든벨부터 10대 골든벨까지! 역대 골든벨 50번째 문제 모음 ｜ KBS 방송$q$)
) v(id, title) where v.id = s.id and s.title is null;
