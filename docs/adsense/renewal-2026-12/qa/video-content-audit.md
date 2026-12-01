# T10 — 공개 예정 밈 영상·본문 감사

2026-12-01 · 운영 DB 읽기 전용 조회 + YouTube oEmbed·썸네일 GET · DB 쓰기 0 · 적용 0

2차 반영: 같은 날 코디네이터가 결정했다(소유자 위임, "공식·원본 채널 HD만" 엄격 적용). 아래 수치는 결정을 반영한 값이다.

## 대상

QA(06-qa-report) keep 503개(`qa/data/video503.csv`)를 운영 DB에서 다시 읽었다. 모두 `approved`·`catalog`·`meme`이다.
V를 세는 영상(승인, live/unchecked, video/embed, YouTube·Shorts) **953행 = 고유 영상 945개**를 전부 검사했다(대표 461, 대안 492).

## 기준

- **임베드**: oEmbed 200이면 가능, 401/404면 `not_embeddable`.
- **HD**: `maxresdefault.jpg` 200이면 HD, 아니면 `no_hd`. `check-preview-candidates.mjs`와 같고 연도 예외는 없다.
- **공식·원본**: 권리자(방송사·레이블·소속사·아티스트·브랜드·기관)나 밈 원작자의 채널만 인정했다.
  다른 크리에이터의 참여·리액션·먹방 영상은 유명인이어도 `unofficial_channel`이다.
  팬 재게시·가사 영상·방송 장면 재업로드는 `reupload`다.
- **장면**: 제목·채널·밈 뜻을 대조했다. 같은 제목의 다른 노래, 무관한 영상, 다른 프로그램 회차는 `wrong_scene`이다.
- **결정 반영**: 원래 '확인 필요'로 두고 통과시켰던 영상을 모두 제외했다.
  - 권리 미확인 8개 채널의 영상은 `unverified_rights`로 뺐다. 대상 채널: 카툰버스, MusicSalad, 샾잉, SPOiler, it's Live, 뮤지컬 랜드, 내맘찍영, ARTBEAT.
  - 장면을 확정하지 못한 7개 밈의 영상은 `wrong_scene_unconfirmed`로 뺐다. 대상: `5k9bbh4q` `wk7av6ap` `upktm4ve` `cg9uvyv5` `chmhpbjd` `n2k442e4` `2g7q4e2w`.
  - 이미 다른 이유로 제외된 영상은 원래 이유를 그대로 첫 이유로 둔다.
- `excluded`에는 이유를 하나만 적는다. 해당하는 이유 전부는 CSV `제외 이유 전부` 열에 있다.

## 결과

| 항목 | 값 |
|---|---|
| 고유 영상 / 제외 / 통과 | 945 / **472** / 473 |
| 제외 이유 | 비공식 181 · 재업로드 115 · 장면 다름 86 · HD 없음 50 · 권리 미확인 24 · 장면 미확인 14 · 임베드 금지 2 |
| 채널 판정(고유 영상) | 공식 524 · 원본 31 · Topic 3 · 비공식 242 · 재업로드 118 · 권리 미확인 25 · 알 수 없음(401) 2 |
| QA `video503.csv`와 oEmbed·HD 값 차이 | 0 |
| `titles` | 508 = 통과한 공식·원본 473 + 채택한 대안 35(DB에 넣은 뒤 캡션·출처 제목에 쓰임) |

## 영향

| 항목 | 대안 적용 전 | 대안 35건 적용 뒤 |
|---|---|---|
| B1(남는 영상 없음) | **173** | 138 |
| B4(민감, 이번 추가) | 1 (`d4wb5ew8`) | 1 |
| B5(통합 패자, 이번 추가) | 1 (`umbkdcjs` → `bbncxqzh`) | 1 |
| 대표 영상만 바뀌는 밈 | 21 | 21 |
| **최종 예상 공개(G·V·S)** | **328** | **363** |

자체 제작 4개는 별도다.
- 1차 대비 B1이 늘어난 것은 결정 1·2번으로 남는 영상을 모두 잃은 16개 때문이다. 이 16개는 대안 검색을 하지 않았다.
  대상: `2g7q4e2w` `5k9bbh4q` `5pzu8tzp` `a2wbfcev` `bb2yhqtv` `c9msnu5q` `cg9uvyv5` `chmhpbjd` `fnk7kztn` `kq34dyyr` `mchqdgs2` `n2k442e4` `tet9nfv7` `u5a9yfwr` `upktm4ve` `wk7av6ap`
- `umbkdcjs`는 1차에서 B1이었는데 이번에 B5로 옮겼다.
- `bbncxqzh`는 감사 뒤에도 JTBC Sports 공식 HD 영상이 남아 G·V·S를 통과한다. 그래서 02 §4.4 승자 규칙(V 통과 우선)에 따라 승자가 된다.

## 대안 영상

B1 158개(1차 기준)를 YouTube에서 검색하고, 공식 채널 후보 가운데 oEmbed 200·HD를 통과한 것만 장면과 직접 대조해 59개를 찾았다(`video-alternatives.csv`).

- 원본 장면 36개 가운데 통합 패자 `umbkdcjs`를 뺀 **35개를 채택했다**(`채택=Y`).
  - 1·2번 결정 대상과 겹치는 영상은 없다.
  - 2026-12-01에 다시 검사했다(0.3초 간격). 35개 모두 oEmbed 200, 채널명 일치, HD를 통과했다.
- 방송사 보도·회고 23개는 채택하지 않았다.
- 적용 세트는 `data/editorial/2026-12-renewal/video-alternatives/`에 있다.
  - `candidates.json`: `check-preview-candidates.mjs` 형식이고 형식 오류 0이다.
  - `apply.sql`: 한 트랜잭션이다. house_original 밈과 이미 붙은 영상은 건너뛴다. 넣은 행 수가 예상과 다르거나 35를 넘으면 전체를 취소한다. 넣은 행의 id는 표준 출력 CSV로 남긴다.
  - `rollback.sql`: 그 id이면서 목록의 밈·영상 쌍인 행만 지운다.
  - `check.md`: 적용 직전 재검사·적용·되돌리기 명령.
- 리허설(로컬 test-db, 운영 마이그레이션·트리거)에서 다음을 확인했다.
  - 적용 34건이 성공했다. 이미 붙어 있던 1건은 건너뛰었다.
  - 다시 실행하면 0건이다.
  - 되돌리기는 넣은 34행만 지우고 미리 있던 2행은 남겼다.
  - 같은 id로 다시 되돌리면 전체가 취소된다.
  - house_original로 바꾼 밈은 적용에서 빠졌다(33건). 되돌리기도 그 상태를 감지하면 멈춘다.
- 이전의 제안용 `video-alternatives.sql`(rollback으로 끝남)은 지웠다.

## 본문 일관성

자동 검사는 다섯 가지였다. ① 카드·제목의 숫자·나이·순위가 본문에 있는지 ② 연도 ③ 주의·본문의 "확인되지 않음·단정 금지" 문장과 제목·요약의 단정이 겹치는지 ④ 요약에만 있는 최초·최고·1위 ⑤ 분류와 본문.
걸린 문서와 QA 표본 4건을 읽고, 수정 문장은 출처 원문으로 확인한 사실로만 썼다. `content-fixes.csv`가 그 결과다.

- **적용 110건(밈 102개)**: 요약 27 · 주의 2 · 본문 1 · 별칭 1 · 분류 79.
  - 별칭: `xawqwxax`의 근거 없는 별칭 '서경석 이윤석 육개장'을 지웠다. 출처에도 유래에도 출연자 근거가 없다.
  - 분류: "드라마 장면"인데 드라마가 아닌 43건을 밈 영상으로, 유행어·별명 17건을 유행어로, 챌린지가 아닌 방송·사진 유행 13건을 밈 영상으로, 노래인데 "챌린지 댄스"인 6건을 노래로 옮겼다.
- **보류 32건**:
  - 분류 칸이 없는 28건: 결정 4번에 따라 바꾸지 않는다.
  - `origin_year` 4건: 계약상 텍스트·분류 필드가 아니다.
- **QA 표본**:
  - `f8ttp9w6`: 요약을 "1990년 만 19세로 당시 최연소"로 고쳤다.
  - `hnvnf5z5`: 요약을 "선주문 80만 장" 보도로 고쳤다.
  - `988c3sj5`: 카놀라유가 2021년 1월 실제 부캐로 보도된 것을 확인해 주의를 고치고 본문에 한 문장을 넣었다.
  - `ntryvds9`: 분류를 image로 바꿨다.
- 텍스트·별칭을 고친 밈은 apply 트리거 때문에 번역이 `stale`이 된다. 지금 `reviewed` 번역이 있는 대상은 `by5gkxee` 하나다.
- 리허설(로컬 test-db)에서 다음을 확인했다.
  - 102행 적용이 성공했다. 같은 apply를 다시 실행하면 0행이 되어 전체가 취소된다.
  - rollback 뒤 별칭·요약·본문·주의·분류·검토 시각이 운영 스냅숏과 차이 0이다.
  - backup.sql 출력은 102줄이다.

## 문서 결정(결정 5번)

- `d4wb5ew8` 「펭수 짤」을 `sensitive.json`에 넣었다(사유: 용례 근거 부족, 본문 스스로 미확인 명시). 배치에서 B4로 비공개된다.
- `umbkdcjs`를 `merge.json`에 패자로 넣었다(승자 `bbncxqzh`). 체인 통합·자기 통합이 없는지 검사했다.

## 남은 것

- 분류 칸이 없는 28건(보류).
- 결정 1·2번으로 새로 B1이 된 16개는 대안을 찾지 않았다.
- `988c3sj5`의 텐아시아 출처를 meme_sources에 추가하는 일.

## 파일

- `data/editorial/2026-12-renewal/video-audit.json` — T8 계약 파일(excluded 472, titles 508)
- `docs/adsense/renewal-2026-12/qa/video-audit.csv` — 영상 953행 판단 근거
- `docs/adsense/renewal-2026-12/qa/video-alternatives.csv` — 대안 59개(채택 35)
- `data/editorial/2026-12-renewal/video-alternatives/{candidates.json,apply.sql,rollback.sql,check.md}` — 적용 세트(적용하지 않음)
- `docs/adsense/renewal-2026-12/qa/content-fixes.csv` — 본문·분류·별칭 수정 142행(적용 110 · 보류 32)
- `data/editorial/2026-12-renewal/content-fixes/{backup,apply,rollback}.sql` — 적용하지 않음
- `data/editorial/2026-12-renewal/merge.json`, `sensitive.json` — 결정 5번 반영
