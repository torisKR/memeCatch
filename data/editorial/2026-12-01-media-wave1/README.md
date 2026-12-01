# 미리보기 영상 1차 — 적용 기록

영상 없는 공개 밈에 공식 HD 유튜브 영상을 붙인 기록이다. 워커 규칙은 `WORKER-GUIDE.md`, 통과 조건은
`scripts/check-preview-candidates.mjs` 머리말에 있다.

## 절차

```sh
# 1. 후보 재검사 + 등록 배치 만들기 (검사에 실패한 후보가 하나라도 있으면 배치가 나오지 않는다)
node scripts/check-preview-candidates.mjs slice-N.media.json --batch slice-N.input.json > batch.json
# 2. 계획 확인(쓰지 않음) → SQL
node scripts/ingest-meme-content.mjs batch.json
node scripts/ingest-meme-content.mjs batch.json --sql > preview-N.sql
# 3. 운영 사전 점검: 밈이 모두 있고 공개 상태인지, 같은 URL이 이미 붙어 있지 않은지, house_original이 없는지
# 4. 적용 후 approved·live 콘텐츠 수 증가와 공개 페이지에 영상 id가 나오는지 확인
```

밈마다 `meme_contents` 한 행(embed, approved, live, 첫 후보가 대표)과 `media_sources`·`meme_media` 연결
(approved, official_embed, 후보의 source_role)을 넣는다. 기존 운영 데이터와 같은 형식이다.

## 적용 (2026-12-01)

| 조각 | 밈 | 영상 붙임 | 없음 | 비고 |
|---|---|---|---|---|
| 2 | 80 | 11 | 69 | 트리바고 광고 후보는 시기가 확인되지 않아 조정자가 제외 |
| 3 | 80 | 26 | 54 | 봉숭아학당·출산드라는 같은 영상 |
| 0 | 8 | 5 (영상 6) | 3 | 비공개였던 최신 밈 8개. 영상이 붙은 5개만 재공개 |
| 1 | 80 | 5 | 75 | 출처로 적힌 밈허브 쇼츠 7건은 모두 삭제됨 |
| 5 | 80 | 2 | 78 | 유행어·댓글 밈 위주라 유래 영상이 거의 없다 |
| 4 | 80 | 31 | 49 | 노래·춤·챌린지 위주. 새우깡 광고 2건은 최근 공식 광고라 역할을 official_reupload로 고침 |

적용 뒤 approved·live 콘텐츠 4,689 → 4,770(여섯 조각 488개 밈 중 80개 밈, 영상 81건). `/memes/ygdhtzd5-으리`, `/memes/sbqj3qsz-합시다-러브`와 재공개한 5개
페이지에서 영상 id 확인. 조각 0의 `이거-제-이모지야`·`전여친-감자칼`·`한한미일`은 유튜브 공식 영상이 없어
`fact_checking`으로 남는다(404 확인).

남은 영상 없는 공개 밈은 유행어(phrase)가 대부분이라 같은 방식의 수율이 2~6%다. 조각 4(노래·춤·챌린지 위주) 이후로는
이 방식을 더 돌리지 않고, 신규 밈 수집(`data/editorial/2026-12-01-new-wave1/`)으로 넘어간다.

## 2차: 남은 영상 없는 공개 밈 전수 (조각 6~24, 2026-12-01, 소유자 지시 "영상없는 공개밈은 영상을 찾아줘")

`slice-6`~`slice-24`(1,485개)를 같은 규칙으로 처리했다. 조정자가 제외한 후보: 219분 VOD(챤바오), 화질 개선판(테란의 황제),
제목으로만 확인한 것(칸 여포, 욕심쟁이 우후훗!), 밈이 가리키는 장면이 아닌 것(양궁 담력훈련). 원본이 아닌 광고·보도는
`source_role`을 `usage_example`로 고쳤다(플렉스, 쓱데이, 지금 우리 통화할래, 신라면, 쌀딩크).

전체(조각 0~24): 판정 1,893개, 영상을 붙인 밈 172개. none 판정의 note 머리표: [유행어] 835, [이미지] 88, [미확인] 470,
머리표 없음(조각 0~5) 328. 적용 뒤 approved·live 영상 4,875건, 영상 없는 공개 밈 1,396개.

도구(조정자 스크래치): 조각 내보내기는 공개·catalog·live 영상 없음·이전 조각에 없는 밈을 80개씩, 반영은
`check-preview-candidates.mjs --batch` → `ingest-meme-content.mjs --sql` → 사전 점검(전부 공개, house_original 0) → 적용 → 사후 점검.
[유행어] 밈은 `data/editorial/2026-12-01-phrase-art/`의 유행어 카드 이미지로 넘어간다.

## 영상 없는 공개 밈 비공개 (2026-12-01, 소유자 지시 "영상아닌거는 비공개")

워커가 "영상 없음"으로 판정한 공개 밈 325개(조각 1~5)와, 붙어 있던 영상이 모두 삭제된 공개 밈 6개를 합쳐 331개를
`approved`/`limited` → `fact_checking`으로 내렸다. 적용 직전 운영에서 살아 있는 영상이 없는지 다시 확인했다.
바뀐 목록과 이전 상태는 `unpublished-no-video.csv`에 있다. 공개 밈 4,039 → 3,708.

아직 판정하지 않은 영상 없는 공개 밈이 1,488개 남았다(대부분 유행어). 이 밈들은 그대로 공개돼 있다.

되돌리기: 목록의 밈을 `fact_checking → rights_checking → approved`(이전 상태가 limited면 limited)로 한 단계씩 올린다.
house_original은 권리 확인이 다시 필요하다.

## 함정: house_original

`origin_kind = 'house_original'`인 공개 밈에 콘텐츠를 넣거나 지우면 트리거
`trg_house_original_content_revert`가 그 밈을 `rights_checking`으로 내리고 `house_rights_attested_at`을 지운다.
다시 공개하려면 소유자가 관리자 밈 편집 화면에서 권리 확인을 다시 해야 한다(DB 가드 `trg_house_original_guard`).

조각 2 적용 때 `minami-jinkyung-bad-challenge`(미나미진경 폼 미쳤다 (BAD 챌린지))가 이렇게 비공개가 됐다.
영상(MBC 라디오스타 공식 클립 `zGMmfUG9-bk`)은 붙어 있다. 같은 날 소유자가 권리 확인을 지시해("권리 확인함 등록")
`publish_house_original()`과 같은 쓰기(`house_rights_attested_at = now()`, `approved`)와 관리자 감사 로그 한 줄로 다시 공개했다.
조각 4부터는 내보낼 때 house_original을 제외한다. 조각 0·1을 적용하기 전에는 사전 점검에서 따로 걸러야 한다.

## 되돌리기

해당 조각 `slice-N.media.json`의 URL로 `meme_contents` 행과 `meme_media` 연결을 지운다.
`media_sources` 행은 다른 밈이 함께 쓸 수 있으니 남긴다.
