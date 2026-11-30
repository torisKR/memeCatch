# 2026-12-01 최신 밈 수집 기록

2026년 10~11월에 퍼진 밈 8개를 운영 DB에 넣은 기록이다. 운영 DB에 이미 적용됐으므로 다시 적용하지 않는다.

**현재 상태(2026-12-01): 5개 공개, 3개 비공개.** 영상 없이 공개했다가 소유자 지적("영상없거나 삭제되면 공개하면 안된다")으로
8개 모두 내렸고, 공식 HD 영상이 확인된 5개(라우럴, 연애의 조건 챌린지, 맥도날드 랩 주문, 나이별 반응 챌린지,
친한 친구 이름 대기 챌린지)만 영상을 붙여 다시 공개했다. 이거 제 이모지야·전여친 감자칼·한한미일은 유튜브 공식 영상이
없어 `fact_checking`으로 남는다. 영상 후보와 적용 기록은 `data/editorial/2026-12-01-media-wave1/`(`slice-0.media.json`, `README.md`).

- `batch.json`: 라우럴, 연애의 조건 챌린지, 맥도날드 랩 주문(존박 세트), 이거 제 이모지야, 나이별 반응 챌린지,
  친한 친구 이름 대기 챌린지, 전여친 감자칼, 한한미일. 출처는 밈마다 https 2~3개(뉴스 기사, 트렌드 뉴스레터, 밈 정리 페이지).
- 후보는 두 정리 페이지(`meme.climadrobe.com`, `instablank.com/meme`)와 웹 검색에서 모았고, 적은 사실은 출처 원문을
  열어 대조한 것만 썼다. 원문에서 확인하지 못한 날짜·수치는 넣지 않았다.
- 중복 제외: 운영 DB의 모든 상태를 제목·별칭으로 조회해 `다비치 거북이 챌린지`(공개 중)와 `BAD 챌린지`
  (`미나미진경 폼 미쳤다 (BAD 챌린지)`의 별칭)를 뺐다. 줴줴이야·L을 가져가·체포하겠어 챌린지·빼난지원금·회크닉은
  이미 공개돼 있어 후보에서 제외했다.
- 적용: `node scripts/ingest-meme-content.mjs batch.json --sql`의 출력을 운영 DB에 그대로 실행했다(멱등, 자체 트랜잭션).
  적용 후 pending 33 → 41, 8개 모두 `published_at` 없음, 출처 18건 연결.

## 공개 (2026-12-01 01:27 KST, 소유자 지시 "공개해줘")

- 번역: en/ja/zh/zh-tw 32건을 `machine` 상태로 넣었다(provider `claude`, model `claude-fable-5-2`). 공개 번역 페이지는
  `reviewed`만 보여 주므로 `/admin/translations`에서 검수해야 노출된다.
- 상태 전이: `pending → fact_checking → rights_checking → approved`를 한 트랜잭션으로, 단계마다 정확히 8행인지 확인하며
  올렸다. 적용 후 approved 4,023 → 4,031, pending 41 → 33.
- 확인: 8개 문서 URL이 운영에서 200으로 열리고 사이트 검색에 나온다.
- 남은 일: 모두 `media_type: text`라 대표 영상·이미지가 없다. 홈 최근 밈과 `/explore` 둘러보기는 미리보기 이미지가 있는
  밈만 보여 주므로, 거기에 나오게 하려면 공식 영상 출처(예: SBS 인기가요 페이스캠, 존이냐박이냐 원본 영상)를 콘텐츠로
  붙여야 한다. 번역 검수도 남았다.
- 내리려면: 해당 밈의 `moderation_status`를 `fact_checking`으로 바꾼다(approved에서 허용되는 전이).

## 수집 도구

`/find-skills`로 찾은 `scrapecreators/social-media-research-skills@trend-discovery`를 사용자 범위에 설치했다
(`~/.agents/skills/trend-discovery`). 이 스킬의 자동 수집은 유료 API 키 `SCRAPECREATORS_API_KEY`가 있어야 동작한다.
이번에는 키가 없어 같은 절차(지역·시기 정의 → 2개 이상 출처 수집 → 근거 정리 → 묶기 → 근거 강도로 선별)를
공개 웹 출처로 수행했다.
