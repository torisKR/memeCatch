# 2026-12-02 최신 밈 복구·추가

리뉴얼(2026-12-01, PR #182·#183) 뒤 공개 밈이 3,721 → 379로 줄면서 2024~2026년 밈이 거의 모두 비공개가 됐다.
본문은 충분한데 붙은 영상이 재업로드·비공식 채널·SD라 V(공식 HD 영상) 판정에서 떨어진 경우가 대부분이었다.
소유자 지적("최신 밈 줴줴이야 같은것도 없고 너무 별로인데?")에 따라 권리자 영상을 다시 찾고, 얇은 본문을 다시 쓰고, 10~12월 새 밈을 넣었다.

결과: 공개 379 → 481 (+102). `/api/ops/content-audit` 기준 102건 모두 `keep`(G·V·S 통과). IndexNow·네이버 제출 200.

| 레인 | 대상 | 공개 | 비고 |
|---|---|---|---|
| A1·A2 | 본문은 통과, 영상만 탈락한 92개 | 59 (+2는 D에서) | 영상 없음 26, 중복 3, 장면 불일치 2(마침내·테토남) |
| B1·B2 | 2025~2026 본문 미달 상위 40개 | 25 | 다시 쓰기 35(비공개로 남은 10: 비권리자 영상·영상 없음·중복), 건너뜀 5 |
| C | 2026년 10~12월 새 밈 9개(pending으로 삽입) | 8 | `어쩔까? 걍 죽을까? No`(TXT 가사)는 AdSense 재심사 뒤로 보류 |
| D | 지금 유행인데 비공개였던 15개 | 10 | 영상 없음 5 |

## 영상 규칙(이번에 적용한 해석)

- 권리자 본인 채널만: 원작 크리에이터·스트리머 본인 채널(쇼츠 포함), 아티스트·소속사·방송사·OTT·브랜드·구단 공식 채널.
- 단일 원본 장면이 없는 현상형 밈(음식·생활 유행 등)은 방송사·언론사 공식 보도 영상을 `usage_example`(캡션 `보도`)로 허용. 리뉴얼 때의 "보도 영상 불채택"을 이 범위에서 완화했다.
- 재업로드·모음·리액션·팬 편집·AI·SD는 불가. HD는 `maxresdefault` 200 + oEmbed 200 + yt-dlp 720p 이상으로 확인(`scripts/check-preview-candidates.mjs`).
- 새 영상은 대표 콘텐츠(`is_representative`)가 되고, 같은 밈의 비공식 YouTube 15건은 `meme_contents.moderation_status = 'rejected'`로 내렸다(`receipts/*-reject.receipt.csv`).
- 공식 영상은 1차 출처로 `meme_sources`에도 넣었다(`source_role = original | usage_example`, `rights_basis = official_embed`).
- 공개 전 `dedupe.py`로 이미 공개된 문서와 제목·별칭이 겹치는지 보고, 겹치면 하나만 공개했다(매끈매끈하다·나니가 스키·골든 챌린지·문상훈 예측 신조어·원영적 사고).

## 파일

- `agent-brief.md` — 에이전트 공통 지시(영상 규칙·본문 기준).
- `candidates/*.json` — 적용한 영상 후보(검사 스크립트 계약). `edits/*.json` — 본문 다시 쓰기(건너뜀 사유 포함).
- `new-memes-batch.json`·`new-memes-report.json` — C 레인 ingest 배치와 영상 없음·건너뜀·기존 비공개 목록.
- `gen_apply.py` — 위 입력으로 단일 트랜잭션 SQL 생성(videos·backup·text·publish). `gate.py`+`depth.sql` — 비공개 밈용 G·V·S 근사 판정, `dedupe.py` — 제목·별칭 중복 검사.
- `receipts/` — 적용 영수증(넣은 행 id), 본문 백업(`*-text.backup.jsonl`), 공개 전이 목록, IndexNow 결과. `published-ids.txt` — 공개한 102개.

## 되돌리기

1. 공개 취소: `receipts/*-publish.receipt.csv`의 id를 `approved → fact_checking`(한 단계로 허용됨).
2. 영상: `*-videos.receipt.csv`의 `content`·`source` id 삭제, `unrep` id는 `is_representative = true`로 복원.
3. 본문: `*-text.backup.jsonl` 값으로 summary·description·origin·usage_note·caution·usage_examples·aliases 복원, `*-text.receipt.csv`의 `source` id 삭제.
4. 비공식 영상: `*-reject.receipt.csv`의 content id를 `approved`로. 숨긴 출처 3건(`laneB2-reject`의 source 2, `laneD-fix` 1)은 `hidden_from_public = null`로.
5. 새 밈 9개: 위 1·2 뒤 `new-memes-batch.json`의 slug로 `delete from memes`(번역·출처는 FK로 함께).

## 남은 일

- 본문을 고친 공개 밈 35개(B 25 + D 10)는 번역이 `stale`이 되어 외국어 상세에서 빠져 있다(한국어 상세는 정상). 번역 재생성 필요.
- 영상 없음으로 남은 밈(A 26, D 5)과 본문만 고친 비공개 15개(B 10, D 5)는 권리자 영상을 찾으면 같은 절차로 공개한다.

## 같은 날 후속: 번역 초안·주의 문구 정리

- `translations/` — 오늘 공개한 102개 중 번역이 없거나 낡은 63개의 en·ja·zh·zh-tw 244건(`out*.json`, 텐미닛은 `ye43arv5.fixed.json`). `gen_tr.py`가 검사(필드·주소 중복·기존 주소 유지·250자)와 SQL을 만든다. 상태는 `machine`(검수 대기)이라 외국어 페이지에는 검수(`reviewed`) 뒤에 나온다. 덮은 행은 없던 것과 `stale`뿐이며, 덮기 전 `stale` 60건은 `tr.stale-backup.jsonl`에 있다.
- `cautions/` — 리뉴얼 본문 수정에서 「주의」 칸에 남은 편집 과정 메모("열어본 두 기사에서 확인되지 않았다" 등)를 공개 밈 32개에서 독자용 주의로 다시 썼다(`cautions-fixed.json`의 `old_caution`이 이전 값). 본문과 어긋나던 요약 4개(텐미닛·롤린·서남용·고무짜기)도 고쳤다. 영수증은 `cautions.receipt.csv`·`epzwegpc-summary.receipt.txt`.

## 같은 날 후속: 번역 2차 검수·공개

소유자 결정("지금 2차 검수 후 공개")에 따라, 오늘 공개한 102개의 번역 408건 전부를 원문(현재 한국어)과 대조해 검수하고 `reviewed`로 공개했다(`translations/review/`).

- 새 초안 244건: 통과 217 · 수정 27. 예전 `machine` 초안 156건(옛 원문 번역): 통과 12 · 수정 144 — 빠진 문단·주의·예문 보충, 추측 한자 이름을 로마자+한글로, 사실 오류(肉身祠→六臣祠, 인용 방향, 목욕/기저귀 등) 수정. 반려 0.
- `reviewed_by`는 이전 검수 번역 432건과 같은 운영자 프로필(`apply_review.py`의 `OPERATOR`), `source_updated_at`은 밈의 `updated_at`. 검수 전 내용은 `review*.json`의 입력 쪽(`older-machine-before-review.jsonl`과 `../out*.json`)에 있다.
- 검수 중 원문 오류 발견: WOODZ 'Drowning' 발매 연도 2022 → 2023(뉴시스 2025-09-19 출처 추가, 번역 4건 동시 수정, `woodz.receipt.txt`).
- 확인: 외국어 페이지 408개 중 406개 200·색인, 2개(zh `wkyfyry2`, zh-tw `4vncsqnc`)는 본문 250자 미만이라 noindex(`loc-check.txt`). 406개 IndexNow·네이버 200(`indexnow-loc.txt`).
