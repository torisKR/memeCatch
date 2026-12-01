# 유행어 카드 이미지 — 적용 기록 (2026-12-01)

소유자 지시: "유행어 그런거라면 이미지에 유행어 디자인해서 /orchestration gpt sol 6.2 high 로 imagegen 이미지만들어서 적용해줘".

유래 영상이 없는 공개 유행어·댓글 밈(안전 등급 green·yellow)에 유행어 글자를 주인공으로 한 카드 이미지를 붙였다.
Orca 워커(Codex `gpt-6.2-sol`, effort high)가 imagegen으로 만들고, 규칙은 `WORKER-GUIDE.md`에 있다.

## 결과

- 카드 1,118장: 시범 20장(`pilot.*`) + `art-1`~`art-22`. 장마다 1200×900 JPEG.
- 운영: R2 버킷 `memecatch-uploads`의 `meme-card-art/<short_id>.jpg`, 사이트 경로 `/api/media/meme-card-art/<short_id>.jpg`.
  밈마다 `meme_contents` 한 행(type `image`, platform `MemeCatch`, approved, live, 대표, caption "밈캐치가 AI로 만든 유행어 카드").
- 적용 뒤 영상·이미지가 모두 없는 공개 밈 273개: 안전 등급 gray·red 유행어 110개(카드를 만들지 않음), 이미지·짤 밈 165개 등.

## 검토 방식

묶음마다 조정자가 `art-N.contact-sheet.jpg`(카드 아래에 원래 제목)로 철자를 대조했고, 애매한 장은 원본을 열어 확인했다
(예: 윾다리, 뷁 — 둘 다 정상). 업로드 후 장마다 사이트 경로가 200인지 확인하고, 공개·catalog 밈 수가 묶음 수와 같을 때만 삽입했다.

## 파일

- `images/`는 R2에 올라간 원본 사본이라 저장소에 넣지 않는다(`.gitignore`, 약 104MB).
- `*.input.json`(대상 밈), `*.manifest.json`(장별 방법·소품), `*.contact-sheet.jpg`(대조표)는 기록으로 남긴다.

## 되돌리기

`caption = '밈캐치가 AI로 만든 유행어 카드'`인 `meme_contents` 행을 지우면 카드가 내려간다(밈 공개 상태는 그대로).
R2 객체는 `meme-card-art/<short_id>.jpg`.
