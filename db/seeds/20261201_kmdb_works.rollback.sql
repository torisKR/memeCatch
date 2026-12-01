-- Reverse seed links with their original verification marker and unreferenced seed works.
-- Run with psql -v ON_ERROR_STOP=1 -1 -f.
with seeded(meme_id, short_id, work_id) as (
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
delete from public.meme_works mw
using seeded s
where mw.meme_id = s.meme_id and mw.work_id = s.work_id
  and mw.relation = 'origin' and mw.confidence = 'high'
  and mw.verified_at = timestamptz '2026-12-01 05:27:00+00';

with seeded(kmdb_id, slug) as (
    values
    ('F33436', 'kingsman-the-secret-service-2014'),
    ('F59063', 'wonka-2023'),
    ('K04845', 'doolie-ice-planet-1996'),
    ('K04951', 'whispering-corridors-1998'),
    ('K05421', 'friend-2001'),
    ('K05460', 'my-sassy-girl-2001'),
    ('K05481', 'one-fine-spring-day-2001'),
    ('K05710', 'marrying-the-mafia-2002'),
    ('K05894', 'the-classic-2002'),
    ('K05928', 'memories-of-murder-2003'),
    ('K06076', 'silmido-2003'),
    ('K06539', 'a-bittersweet-life-2005'),
    ('K06626', 'lady-vengeance-2005'),
    ('K06750', 'king-and-the-clown-2005'),
    ('K07435', 'tazza-2006'),
    ('K12528', 'the-unjust-2010'),
    ('K13025', 'nameless-gangster-2011'),
    ('K13977', 'the-attorney-2013'),
    ('K14173', 'veteran-2014'),
    ('K14347', 'inside-men-2015'),
    ('K14368', 'twenty-2014'),
    ('K14385', 'the-wailing-2015'),
    ('K14409', 'assassination-2015'),
    ('K15797', 'master-2016'),
    ('K16540', 'the-outlaws-2017'),
    ('K16659', '1987-when-the-day-comes-2017'),
    ('K17298', 'the-witch-2018'),
    ('K17748', 'parasite-2019'),
    ('K18606', 'extreme-job-2018'),
    ('K23889', 'escape-from-mogadishu-2021'),
    ('K28220', 'the-roundup-2022'),
    ('K35655', 'exhuma-2024'),
    ('K35965', 'the-roundup-punishment-2024')
)
delete from public.kmdb_works w
using seeded s
where w.kmdb_id = s.kmdb_id and w.slug = s.slug
  and w.imported_on = date '2026-12-01' and w.source_url = w.kmdb_url
  and w.source_label = '한국영상자료원 KMDb'
  and not exists (select 1 from public.meme_works mw where mw.work_id = w.kmdb_id);
