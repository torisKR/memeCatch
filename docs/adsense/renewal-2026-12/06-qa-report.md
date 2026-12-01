# 밈캐치 리뉴얼 — 사전 배포 QA 보고 (06-qa-report)

**판정 · Go with fixes** (배포 가능, 재심사 요청은 아직 아님)

2026-12-01 KST · `torisKR/renewal-integration` @ `47c427aa1` · 04-qa-plan 전 절 + AdSense 73개 재감사

통합본 코드를 운영 DB 사본 위에서 띄워 B1~B5 배치를 적용한 상태를 로컬에서 재현해 검사했다. 크롤·SEO·광고 슬롯·개인정보·접근성은 계획의 통과 조건을 거의 모두 넘었다.
T1 감사의 Fail 14개 중 11개가 해소됐다. 배포를 막는 결함은 없다.

다만 재심사 요청 전에 고칠 것이 둘 있다(높음 H-1·H-2). 둘 다 **공개 문서가 /editorial에 적은 기준과 다르다**는 문제다. 영상 기준(공식·원본 채널, HD)을 지키지 않은 공개 밈이 있고, 화면에 없는 기능(본문 출처 번호, 편집자가 정하는 유행 단계)을 편집 원칙이 설명한다.
ADS-PUB-05(오해를 부르는 표시)가 이 때문에 Fail이다. H-2는 문구 수정이라 이번 배포에 함께 넣기를 권한다. H-1은 데이터 정리라 배치 뒤 후속 작업으로 해도 된다.

04 0.3 최종 게이트는 아직 통과하지 않았다. 남은 것은 A절 Fail(PUB-05, ELIG-03 연쇄, SITE-01 계정 상태), 「이번 주 밈」 2호, 필드 CWV, GA4 오가닉 수치다.

## 1. 실행 환경 (운영 쓰기 0)

| 항목 | 값 |
|---|---|
| 데이터 | 운영 Postgres에서 공개 화면이 읽는 11개 표만 `pg_dump --data-only`(세션 `default_transaction_read_only=on`, 18:34 KST): `memes`, `meme_sources`, `meme_contents`, `meme_translations`, `meme_media`, `media_sources`, `tags`, `meme_tags_map`, `meme_market_profiles`, `meme_variant_links`, `meme_collectible_cards`. 사용자·커뮤니티·세션 표는 덤프하지 않았다. 덤프 파일은 워크트리 밖 임시 폴더에 두었고 QA 뒤 삭제했다 |
| DB | `server/scripts/test-db.sh`(저장소 마이그레이션) 컨테이너에 복원. 행 수는 L2와 같다: memes 5,255 · sources 7,615 · contents 7,039 · translations 1,476, 공개 원본 3,721 |
| 배치 | `scripts/renewal/build-batches.mjs`의 임시 사본(B1 상한만 1,500 → 1,700, 코디네이터 결정)으로 생성, `backup.sql` → `targets.jsonl` 3,214행 → 재생성 → B5·B3·B4·B1·B2 순서 적용. 저장소 스크립트는 건드리지 않았다 |
| 적용 결과 | B5 46 · B3 8 · B4 26 · B1 1,648 · B2 1,486. 공개 507 = keep 503 + 자체 제작(H) 4. 감사 재실행 `all(keep→G·V·S or H)` 참, limited 0, event 0 |
| 서버 | 릴리스 바이너리(47c427aa1, `build-ui --check` 통과). behaviour `run.sh`와 같은 방식: `NODE_ENV=production`, `NEXT_PUBLIC_ADSENSE_CLIENT=ca-pub-3004906966180197`, `NEXT_PUBLIC_COMMUNITY_ENABLED=false`, 테스트용 GA ID. ① 광고 기본(꺼짐) ② `ADS_LOADER=on ADS_SLOTS=on` + 가짜 슬롯 ID `1111111111`(인아티클)·`2222222222`(디스플레이) |
| 브라우저 | Playwright 1.65(Chromium). `googlesyndication`·`doubleclick`·`googletagmanager`·`google-analytics` 요청은 모두 막았다. 가짜 광고 요청이나 분석 요청은 밖으로 나가지 않았다 |
| 외부 GET | YouTube oEmbed·썸네일 HEAD(공개 영상 503개), 운영 `catchmeme.com` GET 3회(`/search` robots, `/`, `ads.txt` 스크립트) |

검사 스크립트는 [`qa/scripts/`](qa/scripts/), 수치 원자료는 [`qa/data/`](qa/data/), 캡처는 [`qa/screens/`](qa/screens/)에 있다.

## 2. 발견 (심각도 순)

| ID | 심각도 | 관련 | 관찰 · 재현 | 조치 | 담당 |
|---|---|---|---|---|---|
| H-1 | 높음 | ADS-PUB-05, ADS-PUB-01, 소유자 규칙 "미리보기는 공식 채널 HD만"(05 참고), 04 S-2 | 공개 503개의 대표 영상을 oEmbed와 `maxresdefault`로 전수 확인했다. ① **65/503(12.9%)이 HD 썸네일 없음**(프로젝트 검사 도구 `check-preview-candidates.mjs`와 같은 기준. 2000년대 공식 영상 포함, 예: `hnvnf5z5` 서태지 공식 MV, `6bq59hy5` SBS). ② **임베드 금지 2건**(oEmbed 401, 시청 페이지는 재생됨): `4dns5nsm` 이상한 변호사 우영우 밈(영상 1개뿐)과 `3vqp7qzr` 이을용 프리킥(대표 영상만 막힘). 사이트에서 재생 버튼을 눌러도 재생되지 않는다. ③ 표본 25개 중 3개가 개인·비공식 업로드다: `t8wncvva` BTS 다이너마이트 챌린지(대학 동아리 커버 공연), `94yjvum2`(개인 계정 참여 영상), `ntryvds9`(개인 how-to). 1개는 재업로드 의심이다(`mchqdgs2` 채널 "it's Live"). ④ `manual_video_verified` 0/503. ⑤ `h4w6zhbr` 「아프냐 나도 아프다」의 "원본 장면"은 〈다모〉 장면이 아니다. MBC every1 〈대한외국인〉이 이 대사를 다룬 퀴즈 회차다. /editorial에는 "공식 또는 원본 채널에서 장면과 HD 화질(720p 이상)을 확인", "다시 올린 사본은 기준 미충족", "매일 링크를 확인"이라고 적혀 있다 | V 판정에 oEmbed 200(임베드 가능)과 `maxresdefault` 존재를 더하거나, 해당 문서의 대표 영상을 공식 HD로 바꾸거나, 영상 확인 전까지 비공개로 둔다. 2000년대 이전 공식 영상처럼 HD 원본이 없는 경우를 허용할지는 소유자 기준이 필요하다. 채널 목록 [`qa/data/video503.csv`](qa/data/video503.csv)(331개 채널)를 검토한다 | L2(데이터)·소유자 |
| H-2 | 높음 | ADS-PUB-05, 04 C-4("화면에 없는 기능 서술 0"), AC-L4-08 | /editorial이 화면과 다른 것을 말한다. ① "출처가 뒷받침하는 문장 끝에 번호를 붙여" → 상세 503개의 뜻 섹션에 본문 출처 번호 **0/503**(주간 호에만 있음). ② "유행 단계: 편집자가 최근에 확인한 용례…를 보고 구분" → 실제로는 DB 함수(`20260715003000_content_quality_ranking.sql`)가 자동으로 정한다(`trend_score > 300` 그리고 공개 14일 이내면 `rising`). 그래서 2009년 「엣지 있게」(`rkwmwu9y`)와 2016년 「날이 좋아서」(`fwwf8kyh`)가 "급상승"으로 나온다. ③ "편집자 검수를 거쳐 공개" → 공개 503개 중 `content_reviewed_at` 없는 문서 188개 | 편집 원칙 문구를 실제 동작으로 고친다(번호 → "출처 목록", 유행 단계 → "사이트 조회 신호로 자동 표시, 편집자가 바로잡음"). 또는 기능을 화면에 구현한다. 유행 단계를 그대로 둘 거면 공개일 기준 `rising`을 고친다 | L4(문구)·L1 |
| M-1 | 보통 | AC-L1-04(OG 절반), 04 S-3 | 공개 상세 503개의 OG 이미지를 모두 받아 봤다. **61개(12.1%)가 글자만 있는 카드다**(13~18KB PNG. 사진 기반은 57KB 이상). 예: `frts2rns`, `46m5czgv`. `og_share`가 `media_sources` 검수 사진이 없으면 글자 카드를 그린다(L1 보고에 남은 항목) | 사진이 없으면 대표 영상 `maxresdefault`(없으면 `hqdefault`)를 배경으로 쓴다. 목록 [`qa/data/og-text-card-short-ids.txt`](qa/data/og-text-card-short-ids.txt) | L1 |
| M-2 | 보통 | 04 S-2(원본 장면 "장면 설명"), ADS-CONTENT-02 | 대표 영상의 `caption`이 빈 문서가 **343/503(68%)**이다. 화면에는 "원본 장면 · 채널명 · 원본에서 보기"만 나오고 무슨 장면인지 설명이 없다 | 우선 표본 문서부터 장면 설명 한 줄을 넣는다(데이터 작업) | L2·편집 |
| M-3 | 보통 | ADS-CONTENT-01, ADS-PUB-05 | 출처 2,266건 중 **639건(28%)**의 제목이 맨 도메인이다(`youtube.com ↗ youtube.com · 수집 2026년 7월 14일`). 이런 출처가 391/503 문서에 있다. 심사자에게는 자리표시 출처처럼 보인다. 표본 `rk3w632x`는 같은 `youtube.com` 출처가 두 번 나온다 | 제목 없는 YouTube 출처는 oEmbed 제목·채널로 채우거나, 대표 영상과 같은 URL이면 출처 목록에서 합친다 | L1·L2 |
| M-4 | 보통 | 04 P-1, 0.3 게이트 7 | 로컬 Lighthouse 12(모바일 시뮬레이션)는 LCP 홈 3.9s · 상세 4.4s · 주간 호 3.8s, CLS 0, TBT 0~10ms였다. **로컬 서버는 압축을 하지 않는다**(운영은 Cloudflare br). 그래서 CSS·JS 각 156KB가 원본 크기로 계산돼 실제보다 나쁘게 나온다. 다만 원인 둘은 운영에도 그대로 있다. 상세 LCP 요소는 1280×720 `maxresdefault` 정지 이미지인데 378px 칸에 쓰인다. 모든 페이지가 마스코트 GIF 124KB(`mascot-wave.gif`)를 받는다 | 배포 뒤 운영에서 P-1을 다시 잰다. 정지 이미지에 `srcset`(`hqdefault`/`sddefault`)을 쓰고 마스코트는 정적 이미지 또는 지연 로드로 바꾼다 | L1·L4 |
| M-5 | 보통 | 02 §5("검색 noindex 확인") | `/search`, `/search?q=…`가 noindex가 아니다(메타·헤더 모두 없음, canonical `/search`). 운영도 같아서 회귀는 아니다 | `noindex, follow` 추가 | L3 |
| M-6 | 보통 | ADS-CONTENT-01, 표본(5절) | 표본 25개 중 4개에 사실·분류 오류가 있다. `f8ttp9w6` 정답 카드 "22세" ↔ 본문 "만 19세". `hnvnf5z5` 카드 "발매 첫날 90만 장" 단정 ↔ 주의 "추정치라 단정 금지". `988c3sj5` 제목의 "카놀라유" ↔ 주의 "확인되지 않은 부캐". 분류 오류: `f8ttp9w6`·`988c3sj5`가 "드라마 장면", `ntryvds9`(AI 사진 트렌드)가 "챌린지 댄스" | 해당 문서 편집. 요약(summary)과 본문이 다른지 자동 검사(숫자·연도 불일치)를 감사 엔드포인트에 넣을지 검토 | 편집·L2 |
| M-7 | 보통 | E-3·8.3, 구조화 데이터 | 상세 503개의 `BreadcrumbList` JSON-LD 2단계가 `/explore?category=…`(noindex, canonical `/explore`)다. 화면 breadcrumb는 분류 허브(`/slang`, `/collections/*`)로 맞게 간다 | JSON-LD 2단계를 화면과 같은 분류 허브로 | L1 |
| L-1 | 낮음 | E-10 고아 페이지 | 2단계 링크까지 따라가도 영어 상세 4개는 들어오는 `<a>`가 없다(`ah2zk3m5`, `qnpmy8rf`, `jgrnwbj7`, `xyfnse8f`). `/en/explore`는 33개 중 24개만 보여 주고 다음 쪽 링크가 없다. `/originals`는 오리지널 회차 페이지에서만 링크된다. `/works` 목록은 색인 가능하지만 본문 135자에 사이트맵에도 없다 | 외국어 탐색에 다음 쪽 또는 전체 목록, `/works`에 소개 문단 또는 noindex | L3 |
| L-2 | 낮음 | AC-L3-08(작품 허브 ≥ 8) | 배치 뒤 조건(공개 영상 밈 3개 이상)을 채운 작품 허브는 **6개**다(우영우·개콘·무도·1박2일·런닝맨·오징어게임). 소개·출처·"작품 정보" 표기·스틸 0은 모두 통과 | 데이터 보강으로 늘거나 기준 8개를 6개로 조정 | T3·코디네이터 |
| L-3 | 낮음 | X절 | axe 심각 1건: `/privacy` 375px의 가로 스크롤 영역이 키보드로 포커스되지 않는다(`scrollable-region-focusable`). 헤더 언어 `select` 13px·높이 42px(iOS 확대). 푸터 "문의" 32px·"RSS" 35px 폭, breadcrumb "홈" 12px 폭(높이는 44). 로고 SVG에 `aria-hidden` 없음. 외국어 상세 97개에 `<main>` 랜드마크 없음 | `tabindex="0"`+`role="region"`, select 16px, 링크 최소 폭 | L3·L4 |
| L-4 | 낮음 | E-4 | `/explore`·`/en/explore` HTML에 hreflang이 없다(사이트맵에는 ko/en 짝 있음). 사이트맵만으로 유효하지만 둘이 일치하지 않는다 | HTML에도 같은 짝 | L3 |
| L-5 | 낮음 | C-2, 0.3 게이트 5 | 「이번 주 밈」 1호의 발행일이 `2026-12-01`로 고정돼 있다. 배포가 12월 2일 이후면 발행일이 실제 공개보다 이르다(C-2 "발행일 = 실제 머지일"). 재심사 전 2호 필요 | 배포일에 맞춰 날짜 확인, 2호 | L3·편집 |
| L-6 | 낮음 | 02 §4.3 | red 7건이 공개 중이다(광고 0, 홈·관련·주간에는 안 나오고 목록·허브에서만 링크). 셋은 실존 인물 사건 문서다: 강정호 음주운전, 2026 롯데 원정 도박(경찰 수사 중이었다고 본문에 적음), 피식대학 지역비하. `doc_class=meme`이라 사건 기록 비공개(B3)에서 빠졌다. 읽어 보니 사실·주의 문단이 있다 | 편집자 판단으로 유지 또는 비공개. 2026년 진행 중 사건은 비공개 권장 | 편집 |
| L-7 | 참고 | 8.6 내부 링크 | 관련 밈 섹션이 있는 상세는 **48/503**이다(실관계 2개 이상일 때만). 카드 240개는 모두 실관계(같은 작품 180, 태그 2개 이상 60). 나머지 455개 상세에서 다른 상세로 가는 길은 breadcrumb 허브뿐이다 | 같은 분류 최근 문서처럼 "실관계" 밖 연결을 허용할지 결정(현재 계획은 의도적으로 제외) | L1 |

## 3. 수치 요약

| 지표 | T1(리뉴얼 전) | 이번 QA | 목표 |
|---|---|---|---|
| D-1 공개 한국어 원본(자체 제작 제외) | 3,721 | **503**(모두 G·V·S) | 480~560 |
| 사이트맵 URL / 한국어 상세 / 외국어 상세 | 859 / 647 / 165 | **635 / 503 / 97**(en 33·ja 22·zh 20·zh-tw 22) | 상세 = 공개 수 |
| 사이트맵 URL 200 · noindex · canonical 불일치 | — | **635/635 · 0 · 0** | 전부 · 0 · 0 |
| 사이트맵의 비공개 밈 / 빠진 공개 밈 | — | **0 / 0** | 0 |
| hreflang 짝 깨짐(사이트맵 기준) | — | **0**(HTML 불일치 2: `/explore`·`/en/explore`) | 0 |
| 내부 링크 고유 경로 404 / 5xx | 외국어 홈 16 | **0 / 0**(1,329 경로 + 2단계 682쪽) | 0 |
| 리디렉션 02 §5.2 | — | 7/7 **301 한 번** → 200 | 전부 |
| `merge.json` 패자(ko·en·ja) | — | 138/138 **301 한 번 → 승자 200** | 전부 |
| B1~B4 표본 16개 | — | 16/16 **404 + noindex** | 404 |
| 같은 문장 3회 이상 문서 | 367/437 | **0**(채널명 캡션 반복 3건은 문장 아님) | 0 |
| 02 §6.2 삭제 문구·C-1 금지 문구 | 다수 | **0**(예외: 본문 "○○" 15쪽 = 밈 틀 표기, `/explore` 숨은 빈 결과 템플릿 "아직 없어요") | 0 |
| 본문/컨테이너 비율 중앙(nav·aside·관련·폼 제외 / `<main>`) | 0.53 | **0.89**(p10 0.82, 머리·발·대화상자까지 분모 0.64) | ≥ 0.70 |
| 문서 간 3곳 이상 공유 문장 비율 | 59%(수명 문장) | **0.26%** | — |
| 대표 자리 글자 카드 / OG 글자 카드 | 57 / — | **0 / 61** | 0 / 0 |
| dateModified 규칙 위반 / dateModified < datePublished | — / 117 | **0 / 0**(dateModified 있는 문서 315) | 0 |
| 사이트맵 lastmod 규칙 위반 | — | **0** | 0 |
| 관련 밈 "고정 9개" 카드 | 24% | 28/240, **전부 같은 작품(개그콘서트) 실관계** | 비실관계 0 |
| 유사 후보 두 쪽 공개 | 49그룹 | 24쌍, **전부 `keep_both` 근거 있음** | 근거 없는 쌍 0 |
| 대표 영상 oEmbed 실패 / HD 썸네일 없음 / 캡션 없음 | — | **2 / 65 / 343** | 0 / 0 / — |
| 보호 행 해시(자체 제작 17행·meme_contents 7,039행) | — | 적용 전·후·롤백 후 **동일** | 동일 |
| 롤백 리허설(B2→B1→B4→B3→B5) | — | 대상 3,214행 전 컬럼 **차이 0**, B5 출처 380행 원래 소유로 복귀 | 차이 0 |
| HTML 크기 홈 / `/timeline` / `/slang` / 상세 중앙(최대) | — / 1.18MB / 485KB / — | **97.7KB / 225.7KB / 160.0KB / 89.1KB(172KB)** | ≤150 / ≤300 / ≤300 / ≤150KB |
| TTFB(로컬 루프백, 사이트맵 635쪽 1회) | VM 경유 0.2s | p50 **13ms**, p95 **44ms**, 최대 139ms | p95 < 1s(운영 재측정 필요) |
| LCP(로컬 브라우저, 스로틀 없음) | — | 48~260ms, CLS 전부 **0.000** | — |
| LCP(로컬 Lighthouse 모바일 시뮬레이션, 압축 없음) | — | 홈 3.9s · 상세 4.4s · 주간 3.8s, CLS 0 | < 2.5s(M-4) |

원자료: [`qa/data/crawl-summary.json`](qa/data/crawl-summary.json), [`qa/data/merge-redirects.tsv`](qa/data/merge-redirects.tsv), [`qa/data/lighthouse-local.jsonl`](qa/data/lighthouse-local.jsonl).

## 4. 절별 결과

### D. 데이터 무결성

| ID | 결과 | 근거 |
|---|---|---|
| D-1 | Pass(로컬 재현) | 감사 `keep` 503 전부 G·V·S, `H` 4, limited 0, event 0, 출처 최소 2, 산문 최소 250, 점수 최소 5. 운영 적용 뒤 재실행 필요 |
| D-2 | Pass(로컬) | `house_original` 17행 `c3d83281…`, `meme_contents` 7,039행 `32e2e623…` 해시가 적용 전·후·롤백 후 같다 |
| D-3 | Pass | 두 쪽 공개인 유사 후보 24쌍 모두 `merge.json keep_both`에 근거가 있다 |
| D-4 | Pass | L2 리허설 기록 확인. 직접 리허설: 롤백 뒤 대상 3,214행이 `targets.jsonl`과 전 컬럼 일치(표본 10행이 아니라 전수), B5 출처 380행 소유 원복, 상태 분포 approved 3,717·limited 4로 복귀 |
| D-5 | 운영 확인 대기 | `job_runs.detail.demoted`는 운영 배포·첫 sweep 뒤에만 볼 수 있다. 가드 테스트는 T7-2 보고(cargo 890 통과)를 인용한다. 이번 QA에서 cargo를 다시 돌리지는 않았다 |
| D-6 | 해당 없음(아직) | 운영 백업은 적용 Task에서 생긴다 |

### E. SEO

| ID | 결과 | 근거 |
|---|---|---|
| E-1 | Pass | 635/635 200, noindex 0, 한국어 상세 503 = keep 503, 제외 목록(`/news`·`/community`·`/rankings`·`/quiz`·`/studio`·`/meme-cards`·`/global`·`/search`·`?page=`) 0, `/weekly/2026-w49`·`/works/*` 6개 포함 |
| E-2 | Pass | robots.txt에 `Mediapartners-Google`·`Google-Display-Ads-Bot` 차단 없음, `Sitemap:` 줄 있음 |
| E-3 | Pass(예외 M-5) | 사이트맵 전 URL canonical 자기 자신. `/explore?category=…` → 200 `noindex, follow` + canonical `/explore`. `/search`는 noindex 아님(M-5) |
| E-4 | Pass(L-4) | 사이트맵 짝 양방향, 대상 모두 사이트맵·200·index, 상세 x-default = 한국어 원문, 홈 x-default `/en`(8.4 현행). 미통과 번역 6개 표본은 404 + noindex |
| E-5 | Pass | 상세 503개 `datePublished` = `published_at`, `dateModified` = 4.8 규칙(위반 0), 사이트맵 lastmod 위반 0(밀리초 절삭만 다름) |
| E-6 | Pass | 02 §5.2 7개 + 패자 46×3 언어 모두 301 한 번 → 200. `/memes/<short_id>`만 친 주소는 슬러그 경로로 308 |
| E-7 | Pass | 외국어 상세 97개 모두 감사 `localized.passes`, 미완 문구·"나무위키" 0, 한글 연속은 원제 칩뿐 |
| E-8 | Pass | `/en` 5개·`/ja`·`/zh`·`/zh-tw` 각 4개 본문 링크 전부 200, 한국어 문장 0(T1: 404 16) |
| E-9 | Pass(로컬) | JSON-LD 파싱 오류 0(642쪽). 상세 503 `WebPage`+`author` Person `/about#editor`+`publisher` 전부, 주간 호·가이드 5·작품 6 `Article`. Rich Results Test는 공개 URL이 있어야 해서 배포 뒤 소유자/QA가 한다. breadcrumb 대상은 M-7 |
| E-10 | Pass(L-1) | 404 0. 고아: 영어 상세 4개 |
| E-11 | Pass | `<title>` 중복 0, H1 하나(사이트맵 635쪽), 상세 제목 `{제목} 뜻과 유래 — 원본 장면·쓰는 법 \| 밈캐치`, 주간 호·작품·분류 허브 패턴 일치 |

### S · C. 화면·콘텐츠

| ID | 결과 | 근거 |
|---|---|---|
| S-1 | Pass | 홈 순서: H1 "그 밈, 원본 장면부터." → 검색 → 이번 주 밈 → 최근 정리한 밈 → 어떤 밈을 찾나요?(분류·작품) → 이렇게 만듭니다. 밈대결·퀴즈·"0일 연속"·커뮤니티 0. 최근 6개에 같은 분류 3연속 없음(챌린지가 4/6). 헤더: 이번 주 밈·밈 찾기·분류▾(유행어·챌린지·밈송·짤·연표·작품)·검색·언어·로그인. 하단 탭 4개(홈·이번 주·찾기·MY). 푸터는 02 §5.1과 같음. 헤더·탭·푸터에 커뮤니티·순위·소식·퀴즈·스튜디오 0. 언어 메뉴 19개 값 |
| S-2 | Pass(M-2) | 상세 블록 순서가 02 §6.2와 같다: `scene → (other-scenes) → (work) → meaning → (origin) → usage → (caution) → (contexts) → sources → editorial → (related)`, 12가지 조합 모두. 재생 전 iframe 0 → 클릭·Enter 뒤 1. 편집 정보에 byline `/about#editor`. 장면 설명 빈 문서 343(M-2) |
| S-3 | Fail(M-1) | 대표 자리 `meme-card-art` 0/503(T1 57). 허브·홈 0. OG 글자 카드 61/503 |
| S-4 | Pass | 반복 0, 삭제 문구 0, 비율 0.89, 관련 카드 비실관계 0 |
| C-1 | Pass | 금지 문구 18개 × 642쪽: 보이는 텍스트 일치는 "○○" 15쪽뿐(밈 틀, 예: 「날이 좋아서 ○○했다」), 숨은 템플릿 "아직 없어요" 1쪽(`/explore` 필터 빈 결과) |
| C-2 | Pass(L-5) | 2026-w49: 항목 4개, 해설 165~180자, 출처 9개(항목마다 1개 이상, L3가 3개 원문 대조), 링크 4개 모두 공개 밈, `Article`+byline |
| C-3 | Pass(L-2) | 분류 허브 소개 462~513자(공백 포함, 저장소 산문 측정과 같은 방식), 연대 소개 345~383자, 작품 허브 6개(소개 약 300자·공식 사실 출처·"작품 정보: …" 표기·스틸 0), 우리말샘 블록 27개(≤30) 모두 원문 링크 + "CC BY-SA 2.0 KR" |
| C-4 | **Fail(H-2)** | /about 7절·`#editor`, /editorial 10절·`#corrections` 표에 실제 항목 1개(2026-12-01). 단, 화면에 없는 기능 서술 있음(H-2). PRODUCT.md·DESIGN.md에 "원본 장면" 정체성 있음 |
| C-5 | Pass | 주간 해설 4·분류 소개 4·연대 소개 4·작품 소개 6 사이 문자 3-gram Jaccard 최대 0.367(0.5 이상 쌍 0), 반복 문장 0 |

### M · X. 모바일·접근성 (375·1280, 14개 화면 × 2, 광고 끈/켠 상태 각각)

| 확인 | 결과 |
|---|---|
| 가로 넘침 | 0/56 |
| axe 심각·중대 | 1(`/privacy` 375 `scrollable-region-focusable`, L-3), 나머지 0 |
| H1 하나·보이는 제목 건너뛰기 | 전부 통과 |
| 빈·로딩 문구(보이는 텍스트) | 0 |
| 콘솔 오류 | 0 |
| 아이콘 | 버튼·링크 아이콘은 `aria-hidden` + 텍스트 라벨. 예외는 로고 SVG(라벨 "밈캐치"는 있음)와 장식 SVG 일부(L-3) |
| 터치 44px | 하단 탭·헤더·칩·재생 버튼·슬롯 주변 통과. 좁은 링크와 언어 select(L-3) |
| 입력 16px | 홈·모바일 검색창 16px. 데스크톱 헤더 검색 14px(iOS 해당 없음), 언어 select 13px(L-3) |
| 키보드 | 상세: Tab 15번에 재생 버튼, Enter로 iframe 로드. 홈: Tab 5번에 분류▾, Enter로 드롭다운 열림 |
| `prefers-reduced-motion` | 실행 중 애니메이션 0 |
| 하단 탭·챗 런처 | 하단 탭은 세이프에어리어 패딩. 챗 런처(마스코트)가 375에서 본문 오른쪽 끝을 조금 가린다(슬롯은 안 가림) |

캡처: [`qa/screens/`](qa/screens/) — `<화면>-375.jpg`, `<화면>-1280.jpg`(첫 화면 28장), `ads-<화면>-375.jpg`(슬롯 켠 전체 화면 7장). 화면: home, detail-phrase(`79vksgy4` 너 혹시 뭐 돼?), detail-challenge(`u8jjnzwd` 최예나 캐치캐치), detail-drama(`h4w6zhbr` 아프냐 나도 아프다), weekly-issue, work-hub(`squid-game`), works, slang, timeline, guide(`checking-meme-sources`), about, editorial, privacy, studio-classics.

### A-AD. 광고 (`ADS_LOADER=on ADS_SLOTS=on`, 가짜 슬롯 ID)

| ID | 결과 | 근거 |
|---|---|---|
| A-AD-1 | Pass | 로더 트리거는 `<html data-ads>`다. 상세 419/503(광고 가능 판정), 가이드 5/5, 홈, 주간 호, 작품 6/6에만 있다. `/search`·`/explore`·분류 허브·연표·`/works`·정책·로그인·MY·404·외국어 102쪽·noindex 쪽·비공개 상세·red 7건 0. 광고 끔(기본)에서는 642쪽 모두 0 |
| A-AD-2 | Pass | 슬롯 24개(7화면 × 2뷰포트) 모두 바로 위 "광고" 13px, 배경 `#f4f2ee`(= `--surface-2`), 위 간격 24~32px, 아래 24~48px |
| A-AD-3 | Pass | 375·1280 모두 첫 화면 슬롯 0. 광고 면적/본문 면적 0.083~0.197 |
| A-AD-4 | Pass | 슬롯 앞뒤 200자 유도 문구 0. 단어 일치 9건은 본문 산문("모자를 눌러쓰고", "자동 클릭 프로그램", "도와")이고 화살표 문자 0 |
| A-AD-5 | Pass | 원본 장면과 첫 슬롯 사이 섹션 1개(360쪽)·2개(57)·3개(2), 0인 쪽 없음. 슬롯과 조상 요소 모두 `fixed/sticky` 아님. 헤더·탭·breadcrumb·검색창과 붙은 슬롯 0 |
| A-AD-6 | Pass | 상한 초과 0(상세 최대 2, 주간 2, 가이드 2, 홈 1, 작품 1) |
| A-AD-7 | Pass(로컬) | 슬롯이 안 채워진 상태(로더 차단)에서 상세 3·주간·홈·작품·가이드 CLS 0.000(375·1280). `min-height` 예약 280/250px |
| A-AD-8 | Pass | /privacy 9.6 문장(웹 비콘·IP 주소·기기 식별자·유럽/영국/스위스 동의·`meme_video_play`, partner-sites·adssettings 링크), ads.txt `google.com, pub-3004906966180197, DIRECT, f08c47fec0942fa0`(로컬·운영), 메타 642/642 일치, 재생 이벤트 파라미터는 `short_id`만, `/search`에 광고 없음 |

슬롯 지연 push: `page.js`가 IntersectionObserver(`rootMargin: 200px`)로 화면 근처에서만 push한다(ADS-PUB-12). 원자료: [`qa/data/ads-on-pages.json`](qa/data/ads-on-pages.json), [`qa/data/screens-ads.json`](qa/data/screens-ads.json).

### P. 성능

| ID | 결과 |
|---|---|
| P-1 | 로컬 시뮬레이션 미달(M-4). 운영 측정 필요 |
| P-2 | 로컬 루프백 TTFB p95 44ms. 운영(VM 경유) 측정은 배포 뒤 |
| P-3 | Pass. 홈 97.7KB, `/timeline` 225.7KB, `/slang` 160.0KB, 상세 중앙 89.1KB |
| P-4 | 로컬에서 슬롯 켠/끈 CLS 둘 다 0. LCP 비교는 운영·실광고에서만 의미 있다 |
| P-5 | 소유자(U-5) |

### R. 회귀

`node server/scripts/build-ui.mjs --check` 통과(exit 0). `node scripts/audit-adsense-readiness.mjs`(운영 ads.txt) 통과(`errors: []`). cargo·vitest·e2e는 이번 QA에서 다시 돌리지 않았다. 통합 2차 보고(T7-2: cargo 890/0/6, vitest 646, tsc 0, CI behaviour 503/0, e2e renewal·classic 67/67)를 인용한다. GA4 재생 이벤트는 위 A-AD-8과 같다.

## 5. 콘텐츠 품질 표본 25개 (무작위, `random.seed(20261201)`)

심사자 관점으로 화면 본문 전체(정답 카드·작품·뜻·유래·쓰임·주의·출처)와 대표 영상의 YouTube 제목·채널을 읽고 판정했다.

| # | short_id | 제목 | 판정 | 이유 |
|---|---|---|---|---|
| 1 | `94yjvum2` | 아무것도 모르는 OO vs 모든 걸 찍어 올리는 나 | 얇음(경계) | 출처 2개가 참여 영상 자체와 밈 설명 블로그(인스타공백닷컴). 유래는 "확인되지 않았다". 대표 영상이 개인 계정 업로드 |
| 2 | `8drmrsv9` | 2PM 짐승돌 신드롬 | 유용 | 헤럴드경제·GQ·iMBC로 계보 설명, KBS 영상. 출처 01이 맨 도메인 `youtube.com`(M-3) |
| 3 | `2ka7y6ya` | 소녀시대 다시 만난 세계 | 유용 | 시위곡으로 재조명된 맥락을 출처 5개로 정리, SBS 공식 아카이브 영상 |
| 4 | `f8ttp9w6` | 강호동 최연소 천하장사 | 사실 오류 | 정답 카드 "22세" ↔ 본문 "만 19세". 분류 "드라마 장면" 오분류. 영상은 실제 1990년 결승(맞는 장면) |
| 5 | `e93hb5e6` | 하이닉스를 위해 기도합시다 | 얇음(경계) | 출처가 영상 자체 + 밈 블로그. 영상은 창작자 본인 시리즈(원본). 설명은 정확하지만 맥락이 짧다 |
| 6 | `7v78crmd` | 개그콘서트 렛잇비 | 유용 | 코너 시작일·출연진, KBS 공식 영상, 작품 블록·작품 허브 연결 |
| 7 | `dzxy69n7` | 오마카세 열풍 | 유용 | 신조어 '스강신청'·확산 원인 출처 대조. 영상은 2026년 KBS 뉴스(현상 보도, 원본 "장면"은 아님) |
| 8 | `4d4pm6er` | 눈이 부시게 명대사 밈 | 유용 | JTBC 공식 엔딩 클립(정확한 장면), 백상 수상 소감까지 출처 |
| 9 | `rkwmwu9y` | 엣지 있게 | 유용 | SBS Catch 공식 클립, 2009 유행어 결산 3곳. 유행 단계 "급상승"이 2009년 유행어에 맞지 않음(H-2) |
| 10 | `988c3sj5` | 유산슬·카놀라유 부캐 신드롬 | 사실 문제 | 제목이 "카놀라유"를 단정하지만 주의는 "확인되지 않은 부캐 정보". 분류 "드라마 장면" 오분류. 영상은 공식 MV |
| 11 | `hnvnf5z5` | 서태지 - 울트라맨이야 | 사실 문제(경미) | 카드 "발매 첫날 90만 장 초동" 단정 ↔ 주의 "추정치라 단정 금지". 공식 MV지만 HD 없음 |
| 12 | `vxb6teju` | 미혼 앤 비혼 | 유용 | 2026 몬더그린 밈, 공식 MV, 해석 기사 2개 |
| 13 | `6bq59hy5` | 박인비 골든 커리어 그랜드슬램 | 유용 | 기록·출처 정확. 영상(SBS 2016) HD 없음 |
| 14 | `78smky5p` | 늑구 | 유용(짧음) | 2026 사건과 파생 밈, KBS 뉴스 공식, 출처 2 |
| 15 | `t8wncvva` | BTS 다이너마이트 챌린지 | 영상 문제 | 본문은 TikTok 뉴스룸 수치까지 유용하지만, 대표 영상이 대학 동아리 축제 커버 공연(비공식) |
| 16 | `skhdpv3y` | Be the Reds 티셔츠 | 유용 | 디자인 유래·판결까지, KBS 아카이브 |
| 17 | `tsv8ufqq` | 강남스타일 | 유용 | 기록 시점 명시, 안무가 인터뷰, 공식 MV |
| 18 | `nkq4dtbg` | 나이별 반응 챌린지 | 유용 | 포맷 설명·변주가 구체적. 출처는 뉴스레터 + 블로그로 약함, 영상은 참여 영상(표기됨) |
| 19 | `tyt94hyh` | 조규성 신드롬 | 유용 | 보도마다 다른 수치를 구분해 적음. 영상은 tvN 디글의 유퀴즈 회차(2차 보도) |
| 20 | `mchqdgs2` | 이경규 몰래카메라 | 얇음 | 뜻 2문장, 쓰임 1문장, 출처는 나무위키 + 맨 도메인 `youtube.com`, 유래에 근거 없는 추정("돗키리 영향"). 영상 채널 "it's Live"(재업로드 의심) |
| 21 | `rk3w632x` | 중꺾마 | 유용 | 출처 6개. 같은 `youtube.com` 출처가 두 번(M-3) |
| 22 | `9rv2kgpj` | 르세라핌 CRAZY 챌린지 | 유용 | 공식 MV, 2024 확산과 2025 필리핀 재유행 구분 |
| 23 | `ntryvds9` | 눈 내리는 밤 | 분류·영상 문제 | 본문(AI 사진 앱 트렌드)은 유용. 분류 "챌린지 댄스" 오분류, 대표 영상이 개인 how-to |
| 24 | `es8j9hve` | 부먹 vs 찍먹 | 유용(경계) | 조사 수치 정확. 유래가 "두 출처는 … 밝히지 않는다"는 편집 메모 같은 문장 |
| 25 | `fwwf8kyh` | 날이 좋아서 날이 좋지 않아서 | 유용 | tvN 공식 명장면, KBS 유행어 선정. 유행 단계 "급상승"(2016 대사) |

**요약.** 문제없이 유용한 문서는 17/25다(경미한 출처 표기 문제 포함). 손볼 문서는 8/25다: 얇음 3(#1·#5·#20), 사실·분류 오류 4(#4·#10·#11·#23), 비공식 대표 영상 1(#15, #1·#20·#23도 영상 문제가 겹침).
표본 안에 같은 대상을 다룬 중복은 0이다. 출처가 본문을 뒷받침하지 못하는 경우는 #1·#5·#20이다(블로그·위키·영상 자체만 있음). 영상이 맞는 장면인지: 원본 장면이 13, 공식 채널의 2차 보도·회고 회차가 5(#7·#13·#14·#19·#24), 비공식이 4다.
T1 이전 상태(공개 81%가 250자 미만)와 비교하면 질이 확실히 올라갔다. 다만 재심사 전에 H-1(영상)과 M-6(사실 불일치)이 걸린 문서는 직접 고치는 편이 안전하다.

## 6. AdSense 73개 재감사

공식 문서는 01-audit가 같은 날(12-01) 다시 대조한 판을 기준으로 했다. 판정은 이번 로컬 재현(배포 + 배치 후 상태)의 근거만 썼다. 운영·계정에서만 볼 수 있는 것은 Unknown과 필요한 것을 적었다. "T1"은 01-audit 판정이다.

| ID | T1 | 이번 | 근거 | 다음 조치 |
|---|---|---|---|---|
| ADS-ELIG-01 | Unknown | Unknown | 신청자 적격성은 계정 정보 | 소유자 U-6 |
| ADS-ELIG-02 | Unknown | Unknown | 중복 계정 여부는 계정 정보 | 소유자 U-6 |
| ADS-ELIG-03 | Fail | **Fail** | C~I 절에 Fail 1개(ADS-PUB-05)가 남음 | H-2·H-1 해결 뒤 Pass |
| ADS-ELIG-04 | N/A | N/A | 독립 도메인 Axum 사이트, 호스팅 제품 아님 | — |
| ADS-OWN-01 | Pass | Pass | `document.rs`가 `<head>`에 메타 출력, 642/642쪽 `ca-pub-3004906966180197` | — |
| ADS-OWN-02 | Pass | Pass | 메타·ads.txt 같은 ID, 저장소·배포 통제 | — |
| ADS-OWN-03 | Pass | Pass | 14화면 × 2뷰포트 × 2모드 렌더, 콘솔 오류 0 | — |
| ADS-SITE-01 | Fail | **Fail** | 계정의 사이트 상태는 12-01 재반려 그대로(코드로 해소 불가) | 0.3 게이트 뒤 U-2 재심사 |
| ADS-SITE-02 | Pass | Pass | 메타 642/642 + ads.txt 200 | — |
| ADS-TXT-01 | Pass | Pass | `audit-adsense-readiness.mjs` 운영 `errors: []`, 로컬도 같은 줄 | — |
| ADS-TXT-02 | Pass | Pass | `text/plain` 200 | — |
| ADS-CONTENT-01 | Fail | **Pass** | 공개 503 전부 산문 ≥ 250·점수 ≥ 5·출처 ≥ 2·영상, 반복 문장 0, 본문 비율 0.89, 표본 17/25 유용 | M-6 문서 편집, H-1 |
| ADS-CONTENT-02 | Fail | **Pass** | 유사 쌍 근거 없는 것 0, 통합 46 → 301, 영상마다 뜻·유래·쓰임 해설 | M-2 장면 설명 보강 |
| ADS-CONTENT-03 | Fail | **Pass** | 분류 허브 소개 462~513자, 연대 345~383자, 작품 허브 소개·출처, `/timeline` 13k자 본문 | L-1 `/works` 목록 |
| ADS-CONTENT-04 | Fail | **Pass** | 금지·빈·로딩 문구 0, 홈 밈대결·퀴즈 제거, 주간 호 실제 편집 | — |
| ADS-CONTENT-05 | Pass | Pass | 슬롯 켠 상태 광고/본문 면적 ≤ 0.197, 첫 화면 0 | — |
| ADS-CONTENT-06 | Pass | Pass | ko·en·ja·zh 모두 지원 언어, 외국어 홈 한국어 문단 0 | — |
| ADS-CONTENT-07 | Unknown | **Pass** | `/community` 200 noindex, 내비·사이트맵·상세에서 링크 0, 상세 댓글 블록 없음, 신고·정정 경로(`/contact#rights`, 틀린 곳 알리기) | 커뮤니티를 다시 열 때 재검사 |
| ADS-CONTENT-08 | Fail | **Pass** | title 중복 0, H1 하나, 유사 그룹 정리, 제목 패턴 일정 | — |
| ADS-UX-01 | Fail | **Pass** | 헤더·분류 드롭다운(키보드 포함)·하단 탭 4·푸터 동작, 외국어 홈 링크 200 | L-3 |
| ADS-UX-02 | Fail | **Pass** | 홈 → 분류 허브 → 상세 → 작품·주간 호, 화면 breadcrumb는 분류 허브 | M-7, L-7 |
| ADS-UX-03 | Fail | **Pass** | 내부 링크 404 0, 가짜 버튼 0, 리디렉션 한 번 | H-1의 임베드 막힌 재생 버튼 2건 정리 |
| ADS-UX-04 | Pass | Pass | 로드·클릭 때 예상 밖 리디렉션·다운로드·팝업 0. 챗 런처는 작고 닫을 수 있음 | — |
| ADS-UX-05 | Pass | Pass | /about·/editorial·/contact·/privacy·/terms 200, 실제 내용(683~2,853자) | H-2 문구 |
| ADS-UX-06 | Pass | Pass | 기본 슬롯 0, 켠 상태 라벨·배경·간격 구분 | — |
| ADS-CRAWL-01 | Fail | **Pass** | 사이트맵 635/635 200, 내부 링크 404 0(T1 외국어 404 16 → 0) | — |
| ADS-CRAWL-02 | Unknown | Unknown | robots.txt 차단 없음. 실제 Google 크롤러·WAF 통과는 계정 "크롤러 오류" 화면에서만 보임 | 소유자: AdSense 크롤러 오류 확인 |
| ADS-CRAWL-03 | Pass | Pass | 상세·허브·주간 GET만으로 본문 렌더(크롤러가 JS 없이 읽은 HTML로 모든 검사 수행) | — |
| ADS-CRAWL-04 | Pass | Pass | 301 한 번, 체인 0 | — |
| ADS-CRAWL-05 | Pass | Pass | canonical 자기 자신, 세션 쿼리 0 | — |
| ADS-CRAWL-06 | Unknown | Unknown | 로컬 TTFB p95 44ms는 운영 가용성 근거가 아님 | 배포 뒤 VM 경유 P-2(30분 5분 간격) |
| ADS-CRAWL-07 | Pass | Pass | lastmod 규칙 위반 0, 주간 호·작품 허브 사이트맵 포함 | — |
| ADS-PROG-01 | Unknown | Unknown | 본인 클릭·자동 트래픽은 계정 정보 | 소유자 U-6 |
| ADS-PROG-02 | Pass | Pass | 슬롯 주변 유도 문구·화살표 0 | — |
| ADS-PROG-03 | N/A | **Pass** | 슬롯 켠 로컬 검사: 모든 슬롯 위 "광고" 13px, `--surface-2` 배경. 심사 중 운영은 슬롯 0 | — |
| ADS-PROG-04 | Unknown | Unknown | 유입 출처는 GA4·계정 정보 | 소유자 U-6 |
| ADS-PROG-05 | Pass | Pass | `page.js`가 표준 로더 + `push({})`만 | — |
| ADS-PROG-06 | Pass | Pass | 로더 화이트리스트(A-AD-1), 비콘텐츠 화면 0 | — |
| ADS-PROG-07 | N/A | N/A | 웹뷰 앱 없음 | — |
| ADS-PUB-01 | Unknown | Unknown | 파일 저장 0, 모두 YouTube 임베드·원본 링크. 다만 공식 채널만이라는 근거가 없다: 331개 채널 중 개인·커버·재업로드 의심 있음(H-1) | `video503.csv` 채널 검토 |
| ADS-PUB-02 | Unknown | **Pass** | 04 방법 기준: 임베드·링크만, 작품 허브 스틸·포스터 0, 우리말샘 27블록 라이선스·원문 링크, `/studio/classics` CC BY 4.0·noindex | 재업로드 여부는 PUB-01에서 |
| ADS-PUB-03 | Unknown | **Pass** | 공개 red 7건을 읽음: 사실 설명 + 주의 문단, 광고 0, 홈·관련·주간 추천 0(목록·허브에서만 링크) | L-6 |
| ADS-PUB-04 | Pass | Pass | 동물 학대·멸종위기종 판매 0(제목·요약 전수 키워드 + 표본) | — |
| ADS-PUB-05 | Fail | **Fail** | byline·소개는 실제와 맞다. /editorial의 영상 기준·본문 출처 번호·편집자 유행 단계·검수 후 공개 문장이 화면·데이터와 다르다(H-2, H-1) | 문구 수정 또는 기능·데이터 정리 |
| ADS-PUB-06 | Pass | Pass | 폼·CTA 목적 일치(검색·저장·정정·검수 요청) | — |
| ADS-PUB-07 | Pass | Pass | 부정행위 도구·튜토리얼 0 | — |
| ADS-PUB-08 | Unknown | **Pass** | 공개 503 제목·요약·뜻 성적 키워드 검사: 성적 콘텐츠 0("섹시 콘셉트" 곡 소개 1건은 일반 가요 설명), 민감 목록 B4 26건 비공개 | — |
| ADS-PUB-09 | Pass | Pass | 메타·ads.txt·도메인 일치 | — |
| ADS-PUB-10 | N/A | **Pass** | 슬롯 켠 검사: 내비·검색·breadcrumb와 붙은 슬롯 0, 고정 광고 0, 영상과 섹션 ≥ 1 | — |
| ADS-PUB-11 | Unknown | **Pass** | 슬롯은 4.7 + 길이 조건을 통과한 상세(419/503)·주간·가이드·작품(밈 6개 이상)·홈에만. 허브·목록·검색·외국어·red 0 | — |
| ADS-PUB-12 | N/A | **Pass** | 첫 화면 슬롯 0, IntersectionObserver 200px 지연 push, 숨은 탭·배경 슬롯 0 | — |
| ADS-PUB-13 | Unknown | **Pass** | 선거·코로나·기후 키워드 문서(덕분에 챌린지·달고나커피 등) 확인: 허위 건강·선거 주장 0, 표본 25 출처 대조 | — |
| ADS-PUB-14 | Unknown | **Pass** | 공개 상세 대표 자리 AI·글자 그림 0, 대표는 YouTube 정지 이미지. AI 사진 트렌드 문서는 AI 사용을 설명하는 글 | — |
| ADS-PUB-15 | Unknown | **Pass** | 아동 관련 키워드 문서(아기상어·차노을 해피·나는 반딧불 등) 확인: 성적·위해 맥락 0 | — |
| ADS-PUB-16 | Unknown | **Pass** | 사건 기록(B3) 8건 404, 참사·민감 B4 비공개, 공개 red 사건 문서는 광고 0 | L-6 진행 중 사건 |
| ADS-REST-01 | Unknown | **Pass** | 성적 상품·성인 카테고리 0(키워드 전수) | — |
| ADS-REST-02 | Unknown | **Pass** | 공개 red 7건 광고 0. 욕설 제목 1건("응 니 애미")은 주의 문단과 함께 설명, 광고 제외 | — |
| ADS-REST-03 | Pass | Pass | 무기 판매·제작 안내 0 | — |
| ADS-REST-04 | Pass | Pass | 담배·약물 안내 0(음주운전 사건은 비판적 서술, 광고 0) | — |
| ADS-REST-05 | Pass | Pass | 술 판매·과음 권장 0("APT." 술게임은 노래 설명) | — |
| ADS-REST-06 | Pass | Pass | 유료 확률 게임 0, 밈 카드 무료 | — |
| ADS-REST-07 | Pass | Pass | 처방약·온라인 약국 0 | — |
| ADS-REST-08 | N/A | **Pass** | 영상과 슬롯 사이 섹션 ≥ 1, 영상 위 오버레이 0, facade로 자동재생 0 | — |
| ADS-PRIV-01 | Fail | **Pass** | /privacy 6절에 Google·제3자 쿠키 배치·읽기, 웹 비콘·IP 주소·기기 식별자, partner-sites 링크 | — |
| ADS-PRIV-02 | Fail | **Pass** | 같은 절에 광고 게재로 인한 제3자 수집, adssettings 해제 링크, EEA·영국·스위스 동의 문장 | — |
| ADS-PRIV-03 | Unknown | **Pass** | 재생 이벤트 `{short_id}`만, `meme_view`는 UUID, `track()`가 `query`를 지움, `/search`에 광고 없음 | — |
| ADS-PRIV-04 | Unknown | Unknown | EEA 동의 메시지는 계정 설정 | 소유자 U-3 캡처 |
| ADS-PRIV-05 | N/A | N/A | 정밀 위치 수집 없음(`Permissions-Policy` geolocation 금지) | — |
| ADS-PRIV-06 | Unknown | Unknown | 일반 대중 대상(코드에 아동 지정 없음). 계정 설정 확인 필요 | 소유자 U-6 |
| ADS-PRIV-07 | Pass | Pass | Google 쿠키 다루는 코드 0 | — |
| ADS-PRIV-08 | Unknown | Unknown | GA4 잠재고객·광고 개인화 연동은 계정 설정 | 소유자 U-6 |
| ADS-PRIV-09 | N/A | N/A | 주택·고용·신용 광고 집행 없음 | — |
| ADS-PRIV-10 | Unknown | Unknown | 해제 링크는 있음. 동의 메시지·개인화 권한은 계정 | 소유자 U-3 |

**분포.** T1 Pass 28 · Fail 14 · Unknown 23 · N/A 8 → 이번 **Pass 55 · Fail 3 · Unknown 11 · N/A 4**.
Unknown 11개 중 9개는 05의 소유자 항목이다(ELIG-01·02, PROG-01·04, PRIV-04·06·08·10, CRAWL-02). CRAWL-06은 배포 뒤 운영 측정, PUB-01은 채널 검토가 필요하다.

**완전성.** 요구사항 파일 ID 73개, 이 표 73행. 누락 0, 중복 0.

### 01-audit Fail 14개 해소 여부

| ID | 이번 | 해소 근거 또는 남은 이유 |
|---|---|---|
| ADS-ELIG-03 | 남음 | PUB-05 하나 때문(연쇄) |
| ADS-SITE-01 | 남음 | 계정 상태. 재심사(U-2)로만 바뀜 |
| ADS-CONTENT-01 | 해소 | 250자 미만 81% → 공개 0%, 공개 503 모두 G·V·S |
| ADS-CONTENT-02 | 해소 | 유사 그룹 49 → 근거 없는 쌍 0, 통합 46 |
| ADS-CONTENT-03 | 해소 | 유래 짧은 문서·정적 소식·카드 허브 → 공개 제외·301·noindex, 허브 편집 소개 |
| ADS-CONTENT-04 | 해소 | 빈 밈대결·주간 "집계 중"·정적 소식 0 |
| ADS-CONTENT-08 | 해소 | 같은 대상 분리 색인 0 |
| ADS-UX-01 | 해소 | 외국어 홈 404 16 → 0, 내비 재구성 |
| ADS-UX-02 | 해소 | 외국어 홈 한국어 블록 0, 홈·허브·상세 흐름 |
| ADS-UX-03 | 해소 | 링크 404 0 |
| ADS-CRAWL-01 | 해소 | 사이트맵·링크 4xx 0 |
| ADS-PUB-05 | 남음(원인 바뀜) | T1: 출처 1개 이하 35건 → 0. 새 원인: 편집 원칙 문구와 화면·데이터 불일치(H-2·H-1) |
| ADS-PRIV-01 | 해소 | 9.6 문장 |
| ADS-PRIV-02 | 해소 | 9.6 문장 |

## 7. 04 0.3 최종 게이트

| # | 조건 | 상태 |
|---|---|---|
| 1 | A절 Fail 0 | ✗ PUB-05·ELIG-03(H-2·H-1로 해소 가능), SITE-01(재심사로만) |
| 2 | 공개 100% 판정 통과, 사이트맵 noindex 0, 유사 그룹 0 | ✓ 로컬 재현. 운영 적용 뒤 재확인 |
| 3 | 반복 0, 빈·로딩·자리표시 0 | ✓ |
| 4 | 외국어 홈 404 0, 깨진 내부 링크 0 | ✓ |
| 5 | 「이번 주 밈」 2호 | ✗ 1호만(L-5) |
| 6 | 개인정보 9.6, ads.txt·메타 일치 | ✓ |
| 7 | 모바일 p75 CWV | ? 필드 자료 없음, 로컬 시뮬레이션 LCP 미달(M-4) |
| 8 | GA4 오가닉 2주 | ? 이번 QA 범위 밖(소유자 U-5) |

## 8. 소유자 확인 필요 (05-user-decisions)

- **U-2**: 재심사는 위 게이트 1·5·7·8 뒤에 한다.
- **U-3**: 자동 광고 끄기·유럽 규정 메시지 화면 캡처(ADS-PRIV-04·10).
- **U-5**: Search Console 색인·CWV(P-5, 게이트 7).
- **U-6**: ADS-ELIG-01·02, PROG-01·04, PRIV-06·08. 더해서 AdSense "크롤러 오류" 화면(ADS-CRAWL-02).
- **새 결정(H-1)**: HD 원본이 없는 오래된 공식 영상(2000년대 MV·방송)을 미리보기로 허용할지. 허용하지 않으면 65건이 영향을 받는다.

## 9. 재현

```bash
# 1) 운영에서 읽기만: 11개 표 데이터 덤프(워크트리 밖)
ssh oci-tailscale "docker exec -e PGOPTIONS='-c default_transaction_read_only=on' memecatch-postgres-1 \
  pg_dump -U postgres -d memecatch -Fc --data-only -t public.memes -t public.meme_sources -t public.meme_contents \
  -t public.meme_translations -t public.meme_media -t public.media_sources -t public.tags -t public.meme_tags_map \
  -t public.meme_market_profiles -t public.meme_variant_links -t public.meme_collectible_cards" > "$DUMP/catalog.dump"
# 2) 마이그레이션 DB + 복원(마이그레이션 시드 행은 먼저 truncate)
TEST_DB_CONTAINER=memecatch-q2-pg server/scripts/test-db.sh up > db-url
docker exec memecatch-q2-pg psql -U postgres -d memecatch -c "truncate <위 11개 표> cascade"
docker exec -i memecatch-q2-pg pg_restore -U postgres -d memecatch --data-only --disable-triggers --single-transaction < "$DUMP/catalog.dump"
# 3) 서버(behaviour run.sh와 같은 env, 광고 검사 때만 ADS_LOADER=on ADS_SLOTS=on ADSENSE_SLOT_INARTICLE=1111111111 ADSENSE_SLOT_DISPLAY=2222222222)
#    감사 → build-batches(B1 상한 1,700 사본) → backup.sql → targets.jsonl → 재생성 → B5 B3 B4 B1 B2 적용 → 서버 재시작
# 4) 검사
python3 -I qa/scripts/crawl.py http://127.0.0.1:3091 sitemap.xml crawl-off <허브 경로들>
python3 -I qa/scripts/deep_links.py crawl-off qa/scripts
python3 -I qa/scripts/analyze.py crawl-off audit-after.json analysis-off.json
python3 -I qa/scripts/content_checks.py            # crawl-off 폴더 옆에서
python3 -I qa/scripts/ads_check.py http://127.0.0.1:3091 sitemap.xml ads-on.json <비사이트맵 경로들>   # 광고 켠 서버
AXE_JS=axe.min.js node qa/scripts/screens.mjs off <out> qa/screens   # axe-core 4.10.2(cdnjs)
AXE_JS=axe.min.js node qa/scripts/screens.mjs ads <out> qa/screens
```

덤프 파일과 로컬 DB 컨테이너는 QA를 마치고 삭제했다.
