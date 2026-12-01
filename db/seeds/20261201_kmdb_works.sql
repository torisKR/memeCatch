-- Run after 20261201140000_kmdb_works.sql using psql -v ON_ERROR_STOP=1 -1 -f.
-- Scope and evidence: docs/adsense/renewal-2026-12/kmdb/.
-- Retry-safe: preserve existing work metadata and editorial associations.
insert into public.kmdb_works
    (kmdb_id, slug, title, original_title, english_title, production_year,
     directors, principal_cast, production_companies, kmdb_url, source_url,
     source_label, source_license, imported_on)
values
    ('F33436', 'kingsman-the-secret-service-2014', '킹스맨: 시크릿 에이전트', NULL, 'Kingsman: The Secret Service', 2014, array['매튜 본'], array['콜린 퍼스','태런 에저튼','사무엘 L. 잭슨','마이클 케인','마크 스트롱'], array['Marv Films','Twentieth Century Fox Film Corporation'], 'https://www.kmdb.or.kr/db/kor/detail/movie/F/33436', 'https://www.kmdb.or.kr/db/kor/detail/movie/F/33436', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('F59063', 'wonka-2023', '웡카', NULL, 'Wonka', 2023, array['폴 킹'], array['티모시 샬라메','휴 그랜트','칼라 레인','올리비아 콜맨','톰 데이비스'], array['워너브라더스 픽쳐스','Heyday Films'], 'https://www.kmdb.or.kr/db/kor/detail/movie/F/59063', 'https://www.kmdb.or.kr/db/kor/detail/movie/F/59063', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K04845', 'doolie-ice-planet-1996', '아기공룡 둘리 - 얼음별 대모험', NULL, 'A Little Dinosour Doolie - The Adventure of Ice Planet', 1996, array['김수정','임경원'], array['박영남','이인성','정미숙','이선','최덕희'], array['㈜둘리나라'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/04845', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/04845', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K04951', 'whispering-corridors-1998', '여고괴담', NULL, 'Whispering Corridors', 1998, array['박기형'], array['이미연','김규리','박용수','최세연','윤지혜'], array['씨네2000'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/04951', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/04951', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05421', 'friend-2001', '친구', NULL, 'Friend', 2001, array['곽경택'], array['유오성','장동건','서태화','정운택','김보경'], array['㈜시네라인Ⅱ','㈜JR픽쳐스'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05421', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05421', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05460', 'my-sassy-girl-2001', '엽기적인 그녀', NULL, 'My Sassy Girl', 2001, array['곽재용'], array['차태현','전지현','김인문','송옥숙','한진희'], array['신씨네'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05460', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05460', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05481', 'one-fine-spring-day-2001', '봄날은 간다', NULL, 'One Fine Spring Day', 2001, array['허진호'], array['유지태','이영애','백성희','박인환','신신애'], array['㈜싸이더스','쇼치쿠 컴퍼니 어플로즈 픽쳐스'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05481', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05481', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05710', 'marrying-the-mafia-2002', '가문의 영광', NULL, 'Marrying the Mafia', 2002, array['정흥순'], array['정준호','김정은','유동근','성지루','박상욱'], array['㈜태원엔터테인먼트'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05710', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05710', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05894', 'the-classic-2002', '클래식', NULL, 'Classic', 2002, array['곽재용'], array['손예진','조승우','조인성','이기우','서영희'], array['㈜에그필름'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05894', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05894', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K05928', 'memories-of-murder-2003', '살인의 추억', NULL, 'Memories of Murder', 2003, array['봉준호'], array['송강호','김상경','김뢰하','송재호','변희봉'], array['㈜싸이더스'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05928', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/05928', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K06076', 'silmido-2003', '실미도', NULL, 'Silmido', 2003, array['강우석'], array['설경구','안성기','허준호','임원희','정재영'], array['㈜한맥영화','플레너스엔터테인먼트㈜'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06076', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06076', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K06539', 'a-bittersweet-life-2005', '달콤한 인생', NULL, 'A Bittersweet Life', 2005, array['김지운'], array['이병헌','김영철','신민아','김뢰하','이기영'], array['㈜영화사봄'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06539', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06539', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K06626', 'lady-vengeance-2005', '친절한 금자씨', NULL, 'Sympathy For Lady Vengeance', 2005, array['박찬욱'], array['이영애','최민식','권예영','김시후','남일우'], array['㈜모호필름'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06626', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06626', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K06750', 'king-and-the-clown-2005', '왕의 남자', NULL, 'King and the Clown', 2005, array['이준익'], array['감우성','정진영','강성연','이준기','장항선'], array['㈜이글픽쳐스'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06750', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/06750', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K07435', 'tazza-2006', '타짜', NULL, 'Tazza: The High Rollers', 2006, array['최동훈'], array['조승우','김혜수','백윤식','유해진','김응수'], array['싸이더스FNH'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/07435', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/07435', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K12528', 'the-unjust-2010', '부당거래', NULL, 'The Unjust', 2010, array['류승완'], array['황정민','류승범','유해진','천호진','마동석'], array['(주)외유내강','㈜필름트레인'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/12528', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/12528', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K13025', 'nameless-gangster-2011', '범죄와의 전쟁 : 나쁜놈들 전성시대', NULL, 'Nameless Gangster: Rules of Time', 2011, array['윤종빈'], array['최민식','하정우','조진웅','마동석','곽도원'], array['㈜팔레트 픽처스','쇼박스㈜미디어플렉스'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/13025', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/13025', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K13977', 'the-attorney-2013', '변호인', NULL, 'The Attorney', 2013, array['양우석'], array['송강호','김영애','오달수','곽도원','임시완'], array['위더스필름㈜','㈜윌엔터테인먼트'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/13977', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/13977', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K14173', 'veteran-2014', '베테랑', NULL, 'Veteran', 2014, array['류승완'], array['황정민','유아인','유해진','오달수','장윤주'], array['㈜외유내강'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14173', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14173', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K14347', 'inside-men-2015', '내부자들', NULL, 'Inside Men', 2015, array['우민호'], array['이병헌','조승우','백윤식','이경영','김홍파'], array['(유)내부자들 문화전문회사'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14347', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14347', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K14368', 'twenty-2014', '스물', NULL, 'Twenty', 2014, array['이병헌'], array['김우빈','이준호','강하늘','정소민','이유비'], array['영화나무'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14368', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14368', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K14385', 'the-wailing-2015', '곡성', NULL, 'The Wailing', 2015, array['나홍진'], array['곽도원','황정민','쿠니무라 준','천우희','김환희'], array['사이드미러','폭스 인터내셔널 프로덕션(코리아)'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14385', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14385', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K14409', 'assassination-2015', '암살', NULL, 'Assassination', 2015, array['최동훈'], array['전지현','이정재','하정우','오달수','조진웅'], array['케이퍼필름'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14409', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/14409', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K15797', 'master-2016', '마스터', NULL, 'Master', 2016, array['조의석'], array['이병헌','강동원','김우빈','엄지원','오달수'], array['영화사 집'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/15797', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/15797', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K16540', 'the-outlaws-2017', '범죄도시', NULL, 'The Outlaws', 2017, array['강윤성'], array['마동석','윤계상','조재윤','최귀화','임형준'], array['(주)홍필름','㈜비에이엔터테인먼트'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/16540', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/16540', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K16659', '1987-when-the-day-comes-2017', '1987', NULL, '1987: When the Day Comes', 2017, array['장준환'], array['김윤석','하정우','유해진','김태리','박희순'], array['우정필름'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/16659', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/16659', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K17298', 'the-witch-2018', '마녀', NULL, 'The Witch : Part 1. The Subversion', 2018, array['박훈정'], array['김다미','조민수','박희순','최우식','최정우'], array['㈜영화사 금월','페퍼민트앤컴퍼니'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/17298', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/17298', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K17748', 'parasite-2019', '기생충', NULL, 'Parasite', 2019, array['봉준호'], array['송강호','이선균','조여정','최우식','박소담'], array['㈜바른손이앤에이'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/17748', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/17748', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K18606', 'extreme-job-2018', '극한직업', NULL, 'Extreme Job', 2018, array['이병헌'], array['류승룡','이하늬','진선규','이동휘','공명'], array['㈜어바웃필름'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/18606', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/18606', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K23889', 'escape-from-mogadishu-2021', '모가디슈', NULL, 'Escape from Mogadishu', 2021, array['류승완'], array['김윤석','조인성','허준호','김소진','정만식'], array['덱스터스튜디오','㈜외유내강'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/23889', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/23889', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K28220', 'the-roundup-2022', '범죄도시2', NULL, 'The Roundup', 2022, array['이상용'], array['마동석','손석구','최귀화','박지환','허동원'], array['주식회사 빅펀치픽쳐스','㈜홍필름','㈜비에이엔터테인먼트'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/28220', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/28220', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K35655', 'exhuma-2024', '파묘', NULL, 'Exhuma', 2024, array['장재현'], array['최민식','김고은','유해진','이도현','김재철'], array['㈜쇼박스','㈜파인타운 프로덕션'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/35655', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/35655', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01'),
    ('K35965', 'the-roundup-punishment-2024', '범죄도시4', NULL, 'The Roundup : Punishment', 2024, array['허명행'], array['마동석','김무열','박지환','이동휘','이범수'], array['주식회사 빅펀치픽쳐스','㈜홍필름','㈜비에이엔터테인먼트'], 'https://www.kmdb.or.kr/db/kor/detail/movie/K/35965', 'https://www.kmdb.or.kr/db/kor/detail/movie/K/35965', '한국영상자료원 KMDb', 'KMDb 작품 페이지의 사실 정보', date '2026-12-01')
on conflict (kmdb_id) do nothing;

with reviewed(meme_id, short_id, work_id) as (
    values
    ('8bdce0d8-e092-472f-969e-66cb45a3f34c'::uuid, 'jvk7w2ct', 'F33436'),
    ('c17cba22-9e64-4a4d-bf2c-72642a575e53'::uuid, 'rqt9wdaz', 'F59063'),
    ('0e055579-bc41-43cb-a219-814c1c04322b'::uuid, 'kv4mvmgp', 'K04845'),
    ('6af1bb5f-ce02-4f30-8a6c-6c4757898a88'::uuid, '5t2uxae6', 'K04951'),
    ('f7947faa-9b57-4f4b-9daa-42eadd3f197d'::uuid, '6d2gv3zv', 'K05421'),
    ('f0ed814a-474d-4995-82c8-1cf46f2e5a39'::uuid, 'dbjgg4vn', 'K05421'),
    ('b322f070-fac9-4705-af25-1d16a6f5a79d'::uuid, 's64tpdwu', 'K05421'),
    ('16fe0d7e-68ae-41e2-907d-e530a362ec4c'::uuid, 'xyfnse8f', 'K05421'),
    ('29a8275d-1179-4d0b-a78d-b59098e2c3e5'::uuid, 'jfaxvtjz', 'K05460'),
    ('733993d5-9481-4901-9f88-21dcc2716367'::uuid, 'x83f998q', 'K05460'),
    ('8c96f19e-158b-4f55-8af7-bdc1c81bf9d4'::uuid, '9eabh3s5', 'K05481'),
    ('b50d0732-a2e5-478c-9e04-e897626195d1'::uuid, 'xnxd9gbu', 'K05481'),
    ('793e155c-a427-4e22-b4da-860bb81d4cc3'::uuid, 'd4f2bkbs', 'K05710'),
    ('ee801d43-1c94-4565-a800-e6d671ed7b55'::uuid, '7szefer4', 'K05894'),
    ('a5bcc0c6-3c75-488d-8364-015af9ca88a9'::uuid, 'xtm69k7y', 'K05928'),
    ('d8a81001-72bc-45bc-9e3f-c80914425715'::uuid, 'tdk6c5u7', 'K06076'),
    ('b3145ea5-1036-45fe-96ef-71ce578b34dc'::uuid, 'twe3bysb', 'K06076'),
    ('563fb8be-7323-4709-a002-d91b69e4e336'::uuid, 'b6mrm8y5', 'K06539'),
    ('057e5e6d-30c8-45a2-aa68-023c692a7a8d'::uuid, 'jgrnwbj7', 'K06626'),
    ('a74442d6-256e-453e-856c-13ace2bdcfaf'::uuid, 'gubbxvhn', 'K06750'),
    ('3503a91f-a8f6-47cc-9b92-473f9b05d0ff'::uuid, 'm636h8p8', 'K07435'),
    ('6f92380c-4729-421b-ba4f-5f605d147557'::uuid, 'suqzav8y', 'K07435'),
    ('70e3bf71-1e1c-4f8b-9ddd-9b75a7de9fda'::uuid, 'tc692cm4', 'K07435'),
    ('b0c53363-a6a6-4f23-a000-b0df59d67d2e'::uuid, '5ter2ucf', 'K12528'),
    ('2b60b08b-e269-4e50-9a03-b70cda9d4fe9'::uuid, 'hrag2e8g', 'K13025'),
    ('2a9fa46b-510c-48d6-b23c-346cec121ec7'::uuid, '2bgagy6m', 'K13977'),
    ('e4070450-aed6-48b2-a680-1e0925c3e925'::uuid, 'mdytamf7', 'K14173'),
    ('e03e8317-d769-49e8-91cf-49e9220f4a63'::uuid, 'kf9mvvut', 'K14347'),
    ('7fa77d29-3f80-4ea4-95d7-45eaa516c3b3'::uuid, 'gh7pme36', 'K14368'),
    ('7554b7ec-0d8a-4065-8ffb-50c3597baf81'::uuid, 'kpgp4bwc', 'K14385'),
    ('a88936ef-4eaf-4555-9200-213aac9ecbfd'::uuid, 'mcm6hsmr', 'K14409'),
    ('6f3719e0-851e-415f-890a-c2ad7d882df2'::uuid, 'b9say6xr', 'K15797'),
    ('ee261b85-3455-4c6e-bcaf-a95d5277a6ac'::uuid, '82z6zq97', 'K16540'),
    ('3892914f-60b1-4698-8769-5e605fdeafa6'::uuid, 'h5t34yxz', 'K16659'),
    ('9664bc44-d8c5-4812-9b0c-ed4aed0bbd97'::uuid, 'mr344abf', 'K17298'),
    ('8b32fa85-9fa6-4904-b431-d8a101b7d941'::uuid, 'gg2mxjme', 'K17748'),
    ('02fa7de1-aa75-4eac-9db3-6355633d4ad9'::uuid, 'u5fev46w', 'K17748'),
    ('68284020-2925-461f-adea-4f122a006420'::uuid, 'scacaxbj', 'K18606'),
    ('e971008b-5f5a-4838-84d7-8bf3d7562c64'::uuid, 'bkqxq8my', 'K23889'),
    ('7aefd4fb-8fbd-47f8-8618-b94ad13caa62'::uuid, '2cryr569', 'K28220'),
    ('540e2940-c275-48c5-b525-1bab4df9045c'::uuid, 'd9jexv7y', 'K35655'),
    ('24b008b4-644e-47c1-92e2-fc85c8320995'::uuid, 'nrtbeeuh', 'K35655'),
    ('c8390968-66b5-43da-936f-6acb4a2b4fc6'::uuid, 'czjn7yet', 'K35965')
)
insert into public.meme_works (meme_id, work_id, relation, confidence, verified_at)
select m.id, r.work_id, 'origin', 'high', timestamptz '2026-12-01 05:27:00+00'
from reviewed r
join public.memes m on m.id = r.meme_id and m.short_id = r.short_id
where m.moderation_status in ('approved', 'limited')
  and m.published_at is not null and m.origin_kind = 'catalog'
on conflict (meme_id, work_id) do nothing;
