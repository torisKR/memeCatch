# 대안 영상 적용 전 재검사

대상: 원본 장면 공식 HD 영상 42건(`candidates.json`). 1차 36건 가운데 통합 패자 `umbkdcjs`(→ `bbncxqzh`로 301)를 뺀 35건과, 결정 1·2번으로 영상을 모두 잃은 밈에서 새로 찾은 7건(룰라 두 문서는 같은 무대를 쓴다)이다.
방송사 보도·회고 23건은 채택하지 않았다(`docs/adsense/renewal-2026-12/qa/video-alternatives.csv`의 `채택` 열).

## 1. 적용 직전 재검사(필수)

저장소 루트에서 실행한다. API 키가 필요 없고 아무것도 쓰지 않는다.

```bash
node scripts/check-preview-candidates.mjs data/editorial/2026-12-renewal/video-alternatives/candidates.json
```

- 통과 조건은 끝 줄 `{"memes":42,"none":0,"candidates":42,"failed":0}`와 종료 코드 0이다. 이것이 oEmbed 200, 채널명 일치, `maxresdefault` 존재를 뜻한다.
- `FAIL` 줄이 하나라도 나오면 그 영상을 `apply.sql`과 `rollback.sql`의 값 목록에서 빼고 다시 검사한 뒤 적용한다. 영상이 비공개·삭제되었거나, 채널명이 바뀌었거나, HD가 빠진 경우다.

## 2. 적용

B1 배치를 만들기 전에 적용한다. 그래야 이 밈들이 감사에서 V를 통과해 공개로 남는다.

```bash
psql -v ON_ERROR_STOP=1 -f data/editorial/2026-12-renewal/video-alternatives/apply.sql > alt-inserted.csv
```

- 표준 출력은 넣은 행의 `id,short_id,content_id` CSV다. 파일을 보관한다.
- 표준 오류의 NOTICE에는 넣은 행 수와, 이미 공개가 아닌 밈이 있으면 그 목록이 나온다.
- 이미 같은 영상이 붙은 밈과 house_original 밈은 건너뛴다. 넣은 행 수가 예상과 다르거나 42을 넘으면 전체를 취소한다.

## 3. 되돌리기

```bash
psql -v ON_ERROR_STOP=1 -v inserted="$(tail -n +2 alt-inserted.csv | cut -d, -f1 | paste -sd, -)" \
  -f data/editorial/2026-12-renewal/video-alternatives/rollback.sql
```

apply가 넣은 id이면서 이 목록의 밈·영상 쌍과 일치하는 행만 지운다. 지운 수가 id 수와 다르면 전체를 취소한다.
