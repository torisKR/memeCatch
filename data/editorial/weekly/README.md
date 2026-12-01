# 이번 주 밈

검수한 호를 매주 한 편씩 `YYYY-wWW.json` 파일로 추가한다. 서버는 빌드할 때 이 디렉터리의 호를 읽고, 호 번호가 높은 순으로 반환한다.

각 호에는 `number`, `slug`, `title`, `published`, `modified`, `intro`, `items`를 쓴다. `slug`는 파일 이름에서 확장자를 뺀 값이다. 날짜는 `YYYY-MM-DD` 형식이고, 개정 전의 `modified`는 `null`이다.

그 주에 실제로 퍼진 공개 밈 3~5개를 고른다. 각 항목의 `short_id`와 수기 해설 `why_now`(150~300자), 확인한 원문 링크 배열 `sources`(1개 이상)를 기록한다. [기획 문서의 6.3절](../../../docs/adsense/renewal-2026-12/02-plan.md)과 [작업 문서의 L3 4단계](../../../docs/adsense/renewal-2026-12/03-tasks.md)를 따른다.
