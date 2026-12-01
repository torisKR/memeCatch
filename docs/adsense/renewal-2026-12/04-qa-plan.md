# 밈캐치 리뉴얼 — QA 계획 (04-qa-plan)

기준: `02-plan.md`(설계), `03-tasks.md`(수용 기준 AC-*), T1 감사 `01-audit.md`(현재값). QA는 이 문서의 절 ID(A·D·S·C·E·M·X·P·R)로
결과를 보고한다. 읽기만 한다(운영 DB 쓰기·배포·광고 계정 조작 없음). 운영 사이트는 GET만.

## 0. 실행 환경과 단계별 게이트

### 0.1 준비

```bash
# 저장소 루트
npx pnpm@10 install --frozen-lockfile
export SITE=https://catchmeme.com                      # 운영(단계 배포 후). 로컬이면 http://127.0.0.1:<포트>
export UA='Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36'
# 감사 엔드포인트(L2). CRON_SECRET은 VM .env에만 있다 — 값을 문서·로그에 남기지 않는다
curl -s -H "Authorization: Bearer $CRON_SECRET" "$SITE/api/ops/content-audit" > /tmp/audit.json
# 로컬 서버: cd server && DATABASE_URL="$(scripts/test-db.sh up)" cargo run   (포트는 서버 설정값)
```

QA 전용 스크립트는 `scripts/qa-renewal/`(새 폴더, QA 소유)에 둔다. 크롤은 동시 4개 이하, 요청 사이 0.15초, 리디렉션은 따로 기록.

### 0.2 단계별 게이트

| 단계 | 끝나야 하는 검사 | 통과 조건 |
|---|---|---|
| 1 (상세·판정 코드·외국어 홈 배포) | S-2·S-3·S-4, E-1·E-5·E-6·E-7·E-8, X, M(상세) | 해당 AC 전부, 회귀 R 통과 |
| 2 (데이터 배치) | D-1~D-5, E-1 재실행 | AC-L2-01·02·03·05·09·10 |
| 3 (허브·신뢰 문서·로더) | 전 절(광고 슬롯 제외) | 아래 0.3 최종 게이트 |
| 4 (승인 후 슬롯 켬) | A-AD 절, P-4 | AC-L4-06·07 |

### 0.3 재심사 요청 전 최종 게이트 (모두 참이어야 소유자에게 "요청 가능"을 보고)

1. A절 73개 ID 중 Fail 0. Unknown은 05-user-decisions의 소유자 확인 항목만.
2. 공개 한국어 밈 100% `is_publishable`, 사이트맵 noindex 0, 사이트맵 안 유사 그룹 0(`keep_both` 근거 제외).
3. 상세 같은 문장 3회 이상 0, 빈·로딩·자리표시 문구 0(전 사이트).
4. 외국어 홈 링크 404 0, 깨진 내부 링크 0.
5. 「이번 주 밈」 2호 발행, 각 호 날짜가 실제 발행일.
6. 개인정보 방침 9.6 문장 전부, ads.txt·메타 일치.
7. 모바일 p75 CWV 실험값(LCP < 2.5s, CLS < 0.1) — 상세·홈·주간 호.
8. GA4 최근 2주 오가닉 세션이 기준선보다 늘었는지 숫자로 보고(목표 미달이어도 보고만 — 요청 판단은 소유자).

---

## A. AdSense 요구사항 73개 매핑

판정: `Pass` / `Fail` / `Unknown`(소유자·계정 확인 필요) / `N/A`(이유 필수). "T1"은 2026-12-01 감사 판정, "목표"는 단계 3 뒤 기대 판정.

| ID | 검사 방법 | 목표 | T1 | 레인·AC |
|---|---|---|---|---|
| ADS-ELIG-01 | 소유자 확인(05 U-6) | Unknown→소유자 확인 | Unknown | 소유자 |
| ADS-ELIG-02 | 소유자 확인: 같은 게시자 계정에 사이트 추가 상태 | Unknown→소유자 확인 | Unknown | 소유자 |
| ADS-ELIG-03 | 이 표의 C~I 절 Fail 0 | Pass | Fail | 전 레인 |
| ADS-ELIG-04 | 독립 도메인 확인 | N/A(호스팅 제품 아님) | N/A | — |
| ADS-OWN-01 | `curl -s $SITE \| grep -o 'google-adsense-account[^>]*'`, `document.rs` 메타 경로 | Pass | Pass | L4 |
| ADS-OWN-02 | 메타·ads.txt 같은 ID | Pass | Pass | L4 AC-L4-09 |
| ADS-OWN-03 | 브라우저로 상세·홈 렌더, 콘솔 오류 0 | Pass | Pass | R |
| ADS-SITE-01 | 소유자: AdSense 사이트 화면 상태 | 재심사 후 Pass | Fail | 단계 4 |
| ADS-SITE-02 | 메타 85/85 + ads.txt 200 | Pass | Pass | L4 |
| ADS-TXT-01 | `node scripts/audit-adsense-readiness.mjs` | Pass | Pass | L4 AC-L4-09 |
| ADS-TXT-02 | 같은 스크립트(text/plain, 200) | Pass | Pass | L4 |
| ADS-CONTENT-01 | D-1(공개 100% 판정 통과) + S-4(반복 0, 고유 비율 ≥ 0.70) + C-2(주간 호) | Pass | Fail | L1·L2·L3 |
| ADS-CONTENT-02 | D-3(유사 그룹 0) + S-2(원본 장면에 장면 설명·해설이 붙음, 영상만 있는 문서 0) | Pass | Fail | L2 AC-L2-03, L1 |
| ADS-CONTENT-03 | 허브별 고유 텍스트(C-3), 상세 고유 비율(S-4) | Pass | Fail | L3 AC-L3-07·10 |
| ADS-CONTENT-04 | C-1 자리표시 문구 크롤 0 | Pass | Fail | L3 AC-L3-01 |
| ADS-CONTENT-05 | A-AD-3 콘텐츠 대 광고 면적(슬롯 켠 뒤): 첫 화면 광고 0, 전체 광고 면적 < 본문 면적의 30% | Pass | Pass | L4 |
| ADS-CONTENT-06 | `html lang`과 본문 언어 일치(E-8 한국어 문단 0) | Pass | Pass | L3 AC-L3-06 |
| ADS-CONTENT-07 | 커뮤니티 noindex·비노출 확인, 신고 경로 존재, 공개 UGC가 색인 페이지에 없음 | Pass(공개 UGC 비노출) | Unknown | L3 |
| ADS-CONTENT-08 | 제목·H1 중복 0, 키워드 반복 없음(E-11), 유사 그룹 0 | Pass | Fail | L2·L1 |
| ADS-UX-01 | M절 내비(헤더·하단 탭·드롭다운·푸터) 전 뷰포트 | Pass | Fail | L3 AC-L3-09 |
| ADS-UX-02 | 홈 → 분류 → 상세 → 관련 → 주간 호 흐름, breadcrumb | Pass | Fail | L3·L1 |
| ADS-UX-03 | E-10 내부 링크 전수 404 0, 가짜 버튼 0 | Pass | Fail | L3 AC-L3-06, L2 |
| ADS-UX-04 | 로드·클릭 때 예상 밖 리디렉션·다운로드·팝업 0(설치 배너·챗 런처가 본문을 가리지 않음) | Pass | Pass | R |
| ADS-UX-05 | /about·/editorial·/contact·/privacy·/terms 200, 개정 내용 | Pass | Pass | L4 |
| ADS-UX-06 | 심사 중 슬롯 0, 승인 후 라벨·간격(A-AD-2) | Pass | Pass | L4 |
| ADS-CRAWL-01 | E-1 사이트맵 전수 200, E-10 링크 404 0 | Pass | Fail | L2·L3 |
| ADS-CRAWL-02 | robots.txt에 Mediapartners-Google 차단 없음(E-2). 실제 크롤러 접근은 소유자가 AdSense "크롤러 오류" 확인 | Pass + 소유자 확인 | Unknown | L2, 소유자 |
| ADS-CRAWL-03 | 상세·허브가 GET만으로 본문 렌더(JS 끈 curl 본문 확인) | Pass | Pass | R |
| ADS-CRAWL-04 | E-6 리디렉션 한 번, 체인 0 | Pass | Pass | L1·L3 |
| ADS-CRAWL-05 | canonical 자기 자신, 세션 쿼리 없음(E-3) | Pass | Pass | L2 |
| ADS-CRAWL-06 | P-2 TTFB p95 < 1s(VM 경유), 30분 동안 5분 간격 200 | Pass(관찰 범위) | Unknown | R |
| ADS-CRAWL-07 | 사이트맵 lastmod 규칙(E-5), 새 주간 호가 사이트맵에 있음 | Pass | Pass | L2 |
| ADS-PROG-01 | 소유자 확인(본인 클릭 없음, 자동 트래픽 없음) | Unknown→소유자 | Unknown | 소유자 |
| ADS-PROG-02 | A-AD-4 슬롯 주변 문구 검사 | Pass | Pass | L4 AC-L4-06 |
| ADS-PROG-03 | A-AD-2 "광고" 라벨·구분 | Pass(슬롯 켠 뒤) / N/A(심사 중) | N/A | L4 |
| ADS-PROG-04 | GA4 획득 채널에 유료 트래픽·트래픽 교환 0, 소유자 확인 | Pass + 소유자 | Unknown | 소유자 |
| ADS-PROG-05 | `page.js`가 표준 로더만, 광고 코드 변형 0 | Pass | Pass | L4 |
| ADS-PROG-06 | 화이트리스트 밖 페이지에 로더·슬롯 0(A-AD-1) | Pass | Pass | L4 AC-L4-06 |
| ADS-PROG-07 | 웹뷰 앱 없음 | N/A | N/A | — |
| ADS-PUB-01 | 영상은 공식 채널 임베드만(D-1의 V), 파일 저장 0, 출처 표기 | Pass | Unknown | L2·L1 |
| ADS-PUB-02 | 임베드·링크만, 스틸·포스터 0(C-3), 우리말샘 라이선스 표기(C-3) | Pass | Unknown | L1·L3 |
| ADS-PUB-03 | red 공개 문서 목록 읽기: 교육적 설명 + 광고 0 + 추천 제외, 민감 목록 비공개(D-1) | Pass | Unknown | L2 AC-L2-01, L1 |
| ADS-PUB-04 | 표본 검토 | Pass | Pass | — |
| ADS-PUB-05 | byline·소개·편집 원칙이 실제와 일치(C-4), 출처 2곳 100%(D-1) | Pass | Fail | L4·L2 |
| ADS-PUB-06 | 폼·CTA 목적 일치 | Pass | Pass | R |
| ADS-PUB-07 | 표본 검토 | Pass | Pass | — |
| ADS-PUB-08 | 민감 목록 검토 결과 확인, 성적 콘텐츠 공개 0 | Pass | Unknown | L2 |
| ADS-PUB-09 | 메타·ads.txt·사이트 도메인 일치 | Pass | Pass | L4 |
| ADS-PUB-10 | A-AD-5 슬롯이 내비·영상과 떨어짐, 고정 광고 0 | Pass(켠 뒤) / N/A(심사 중) | N/A | L4 |
| ADS-PUB-11 | 화이트리스트·eligible 조건(A-AD-1) | Pass | Unknown | L4·L1 |
| ADS-PUB-12 | 화면 밖·백그라운드 슬롯 0, 지연 push | Pass(켠 뒤) / N/A | N/A | L4 |
| ADS-PUB-13 | 선거·건강·과학 주장이 있는 공개 문서 표본 출처 확인 | Pass | Unknown | L2(민감 검토 때 함께) |
| ADS-PUB-14 | AI 생성 그림이 공개 상세 대표 자리에 0(S-3), 오리지널은 라벨 | Pass | Unknown | L1·L3 |
| ADS-PUB-15 | 아동 관련 공개 문서 표본 검토 | Pass | Unknown | L2 |
| ADS-PUB-16 | 사건 기록 비공개(D-1), 참사 관련 민감 목록 | Pass | Unknown | L2 |
| ADS-REST-01 | 민감 목록 결과 | Pass | Unknown | L2 |
| ADS-REST-02 | red 8건(사이트맵) 개별 확인 | Pass | Unknown | L2 |
| ADS-REST-03 | 표본 | Pass | Pass | — |
| ADS-REST-04 | 표본 | Pass | Pass | — |
| ADS-REST-05 | 표본 | Pass | Pass | — |
| ADS-REST-06 | 밈 카드 무료 수집 그대로 | Pass | Pass | — |
| ADS-REST-07 | 표본 | Pass | Pass | — |
| ADS-REST-08 | A-AD-5 영상과 슬롯 사이 섹션 ≥ 1, 영상 위 오버레이 0, 자동재생 0 | Pass(켠 뒤) / N/A | N/A | L4·L1 |
| ADS-PRIV-01 | /privacy 문장 검사(웹 비콘·IP·쿠키 배치·읽기·Google 파트너 링크) | Pass | Fail | L4 AC-L4-05 |
| ADS-PRIV-02 | 같은 검사(제3자 쿠키·맞춤 광고 해제) | Pass | Fail | L4 AC-L4-05 |
| ADS-PRIV-03 | 브라우저 네트워크: 광고·GA 요청 URL에 이메일·검색어 0(`/search`엔 광고 없음), `meme_video_play` 파라미터는 `short_id`만 | Pass | Unknown | L4·L1 |
| ADS-PRIV-04 | 소유자: 유럽 규정 메시지 켬. QA: EEA 위치 VPN 없이 판정 불가 → 소유자 화면 캡처로 확인 | Unknown→소유자 | Unknown | 소유자(05 U-3) |
| ADS-PRIV-05 | 위치 수집 없음(Permissions-Policy) | N/A | N/A | — |
| ADS-PRIV-06 | 일반 대중 대상, 아동 대상 지정 안 함(02 §9.6), 소유자가 계정 설정 확인 | Pass + 소유자 | Unknown | L4, 소유자 |
| ADS-PRIV-07 | Google 쿠키를 다루는 코드 0 | Pass | Pass | L4 |
| ADS-PRIV-08 | GA4 잠재고객·광고 개인화 연동 설정 소유자 확인, 민감 이벤트 0 | Unknown→소유자 | Unknown | 소유자 |
| ADS-PRIV-09 | 해당 광고 집행 없음 | N/A | N/A | — |
| ADS-PRIV-10 | 맞춤 광고 해제 링크 + 동의 메시지 | Pass + 소유자 | Unknown | L4, 소유자 |

**완전성 검사**: 표의 ID 수 = 73(A 4 · B 7 · C 8 · D 6 · E 7 · F 7 · G 16 · H 8 · I 10). QA 보고서에도 73행 전부, 누락·중복 0을 적는다.

### A-AD. 광고 검사 (단계 3: 로더만 / 단계 4: 슬롯)

| ID | 검사 | 방법 | 통과 |
|---|---|---|---|
| A-AD-1 | 로더 화이트리스트 | 페이지 종류 20개 URL에서 `main[data-ads]`·`adsbygoogle.js` 요청 유무 | 상세(광고 가능)·주간 호·가이드·작품 허브·홈만 있음, `/search`·`/explore`·허브·도구·정책·계정·404·외국어·red 상세 0 |
| A-AD-2 | 라벨·구분 | 슬롯마다 바로 위 "광고"(13px), 배경 `--surface-2`, 위아래 여백 ≥ 24px | 전부 |
| A-AD-3 | 면적 | 375·1280에서 첫 화면(정답 카드까지) 광고 0, 페이지 전체 광고 면적/본문 면적 < 0.3 | 전부 |
| A-AD-4 | 유도 문구 | 슬롯 앞뒤 200자에 "클릭", "눌러", "후원", "도와", 화살표 문자(→↓▼) 0 | 0 |
| A-AD-5 | 겹침·근접 | 원본 장면 블록과 첫 슬롯 사이 `section` ≥ 1, 헤더·하단 탭·breadcrumb·검색창 바로 옆 슬롯 0, `position: sticky/fixed` 슬롯 0 | 전부 |
| A-AD-6 | 개수 상한 | 상세 ≤ 2, 주간 호 ≤ 2, 가이드 ≤ 3, 홈 ≤ 1, 작품 ≤ 1 | 전부 |
| A-AD-7 | CLS | 슬롯 켜고(채워지지 않은 상태 포함) 상세·주간·홈 모바일 CLS < 0.1 | 전부 |
| A-AD-8 | 개인정보·동의 | /privacy 9.6 문장, ads.txt, 메타 ID, 광고 요청 URL에 개인정보 0 | 전부 |

---

## D. 데이터 무결성 (단계 2)

| ID | 검사 | 명령·방법 | 통과 |
|---|---|---|---|
| D-1 | 공개 판정 100% | `jq '[.memes[] \| select(.status=="approved" and (.origin_kind!="house_original")) \| select((.G and .V and .S)\|not)] \| length' /tmp/audit.json` → 0. 같은 방식으로 `V==false` 0, 출처 1개 이하 0, `doc_class=="event"` 공개 0, `status=="limited"` 0, 민감 목록 공개 0. 공개 수가 480~560 밖이면 이유 확인 | 전부 0, 범위 안 |
| D-2 | 건드리면 안 되는 것 | VM에서 배치 전후 해시 비교: `select md5(string_agg(row_to_json(m)::text, '' order by id)) from memes m where origin_kind='house_original'` 와 `select md5(string_agg(row_to_json(c)::text, '' order by id)) from meme_contents c` (읽기 전용 세션: `set default_transaction_read_only = on`) | 전후 같음 |
| D-3 | 유사 그룹 | 감사 JSON `duplicate_candidates` 중 두 쪽 모두 공개인 쌍 → `merge.json`의 `keep_both`에 근거와 함께 있는 것만 남아야 함 | 근거 없는 쌍 0 |
| D-4 | rollback 리허설 | L2가 남긴 리허설 기록(로컬 DB 복원본에서 apply → rollback → 대상 행 컬럼 비교)을 읽고, 표본 10행을 직접 비교 | 차이 0 |
| D-5 | 자동 강등·가드 | 운영 `job_runs`에서 `dead_link_sweep` 최근 실행 `detail.demoted` 존재(0건이어도 키 존재), 관리자 화면에서 영상 없는 테스트 밈 공개 시도는 하지 않는다(운영 쓰기 금지) → cargo test 결과로 대신 | 기록 있음, 테스트 통과 |
| D-6 | 백업 존재 | L2 `applied.json`의 백업 경로에 `tables.dump`·`targets.jsonl`·`SHA256SUMS`(VM `ls -l`, 내용은 열지 않음) | 있음 |

---

## S. 화면

### S-1 홈·허브·내비 (375·1280)

| 확인 | 통과 |
|---|---|
| 홈 순서: H1 "그 밈, 원본 장면부터." → 검색 → 「이번 주 밈」(호 있을 때) → 최근 정리한 밈 → 분류·작품 입구 → 만드는 방법 | 02 §6.1과 같음 |
| 홈에 3D 장면·밈대결·퀴즈·"0일 연속"·TPO 카드·커뮤니티 유도 0 | 0 |
| 최근 정리한 밈 같은 분류 3연속 0 | 0 |
| 헤더: 이번 주 밈·밈 찾기·분류▾·검색·언어·로그인 / 하단 탭 4개(홈·이번 주·찾기·MY) / 푸터 목록 02 §5.1 | 같음 |
| 헤더·하단 탭·푸터·홈에 커뮤니티·순위·소식·퀴즈·스튜디오 링크 0 | 0 |
| 언어 메뉴 20개 그대로, 14개는 화면 언어만 바꿈(404 아님) | 그대로 |
| `/weekly`, 호 페이지, `/slang`, `/collections`, 분류 허브 4개, `/timeline`, `/works/*`가 02 §6.3~6.7 와이어와 같은 순서 | 같음 |

### S-2 밈 상세 블록 (유행어·챌린지·드라마 명대사·영화 대사 각 2개 = 8개, 375·1280)

| 확인 | 통과 |
|---|---|
| 순서: breadcrumb → 정답 카드 → 원본 장면 → (작품 정보) → 뜻 → (유래) → 이렇게 써요 → 쓰면 안 되는 상황 → (상황별 신호) → (표준 사전) → 출처 → 편집 정보 → 관련 밈 | 같음 |
| 원본 장면: 클릭 전 정지 이미지 + 재생 버튼(이름 있음), 클릭 후 720p 재생, 장면 설명·채널명·원본 링크 | 전부 |
| 상황별 신호: 값이 모두 같으면 없음, 다르면 4칩(문장 없음) | 맞음 |
| 유래가 뜻과 겹치는 문서에서 유래 없음 | 맞음 |
| 편집 정보: byline `/about#editor`, 처음 공개, 내용 검토(없으면 줄 없음), 정정 링크(있을 때) | 맞음 |
| 데스크톱 단일 열(768px), 왼쪽 고정 영상 열 없음 | 맞음 |

### S-3 그림·공유 이미지

| 확인 | 방법 | 통과 |
|---|---|---|
| 공개 상세 대표 자리 글자 카드 0 (T1: 57) | 사이트맵 상세 전수에서 대표 블록 `img[src*="/api/media/meme-card-art/"]` | 0 |
| 허브·홈에 글자 카드 0 | 같은 선택자 | 0 |
| OG 이미지가 영상 썸네일 기반 | 표본 20개 `og:image` 열어 보기 | 20/20 |

### S-4 상세 크롤 지표 (사이트맵 한국어 상세 전수)

```bash
python3 -I scripts/qa-renewal/detail_metrics.py "$SITE/sitemap.xml" --out /tmp/detail-metrics.json
```
스크립트가 할 일: 상세마다 `<main>` 텍스트를 문장으로 나눠 (a) 한 문서 안 최대 반복 횟수, (b) 문서 간 3곳 이상에 나오는 문장 비율,
(c) 본문/컨테이너 비율(크롤 보고 정의: nav·aside·관련 카드 제외 / 컨테이너 전체), (d) 관련 밈 카드 제목 중 "고정 9개"(히딩크,
대장금 홍시맛, 얼마면 돼, 홍시맛이 나서, 리중딱, 봉숭아학당 그까이꺼, 너 T야?, 갈갈이 삼형제, 박지성) 비율과 실관계 여부.

| 지표 | 현재 | 통과 |
|---|---|---|
| 한 문서 안 같은 문장 3회 이상인 문서 | 367/437 | 0 |
| 02 §6.2 삭제 문구 | 다수 | 0 |
| 본문/컨테이너 비율 중앙 | 0.53 | ≥ 0.70 |
| 관련 밈 고정 9개 비율 | 24% | 실관계 아닌 카드 0(같은 태그·작품·의미 근접 중 하나) |

---

## C. 콘텐츠

| ID | 검사 | 통과 |
|---|---|---|
| C-1 | 전 사이트 크롤(사이트맵 + 허브 + 외국어 홈)에서 금지 문구: "곧 열려요", "아직 없어요", "확인 전", "기록 없음", "집계 중", "자동으로 모았어요", "가져오고 있어요", "0일 연속", "표본 적음", "○○", "서지 확인 중", "근거 출처 준비 중", "haven't been confirmed", "確認前", "尚未", "Coming soon", "TODO", "lorem". 일치하면 문맥을 사람이 확인(정상 문맥은 예외 목록에 근거와 함께) | 예외 없는 일치 0 |
| C-2 | 「이번 주 밈」: 호마다 항목 3~5개, 해설 150~300자, 항목 출처 ≥ 1을 열어 사실 대조(표본 항목 3개/호), 발행일 = 실제 머지일, 링크 대상 공개 밈 | 전부 |
| C-3 | 허브 고유 텍스트: 분류 허브 4개 소개 ≥ 400자, 연대 소개 4개 ≥ 300자, 작품 허브 ≥ 8개·소개 ≥ 200자·사실 출처 링크·"작품 정보: …" 표기, 스틸·포스터 0, 우리말샘 블록 ≤ 30·각각 링크와 "CC BY-SA 2.0 KR"·출전 용례 0 | 전부 |
| C-4 | 신뢰 문서: /about 02 §7.2 목차·금지 문장 0·`#editor`, /editorial 02 §7.3 목차·`#corrections` 표 ≥ 1 실제 항목, 화면에 없는 기능 서술 0(상황별 4칸·본문 출처 번호·자동 유행 단계), PRODUCT.md·DESIGN.md 새 정체성 | 전부 |
| C-5 | 대량 생성 흔적: 주간 해설·허브 소개·작품 소개 사이 문장 3-gram Jaccard ≥ 0.5 쌍 0, 같은 틀 문장 반복 0 | 0 |

---

## E. SEO

| ID | 검사 | 명령·방법 | 통과 |
|---|---|---|---|
| E-1 | 사이트맵 | 전 URL GET 200, `meta robots`에 noindex 0, 한국어 밈 URL 수 = D-1 공개 수, 02 §8.1 제외 목록 0, `/weekly/*`·`/works/*` 포함 | 전부 |
| E-2 | robots | `curl -s $SITE/robots.txt`에 `Mediapartners-Google`·`Google-Display-Ads-Bot` Disallow 0, Sitemap 줄 있음 | 맞음 |
| E-3 | canonical | 색인 URL 전부 자기 자신, `/explore?category=…`는 `/explore` + noindex | 맞음 |
| E-4 | hreflang | 짝이 양방향, 대상 200·index, 4.6 미통과 번역은 짝에 없음 | 맞음 |
| E-5 | 날짜 | 상세 JSON-LD `dateModified` = 감사 JSON `content_reviewed_at`(없거나 게시일보다 이르면 키 없음), `dateModified < datePublished` 0(T1: 117), 사이트맵 lastmod 같은 규칙, 가이드·정적 문서 lastmod = 문서 개정일 | 100% |
| E-6 | 리디렉션 | `curl -s -o /dev/null -w '%{http_code} %{redirect_url}\n' -A "$UA" "$SITE/news"` 등 02 §5.2 전부 + `merge.json` 패자 ko·en: 301 한 번, 목적지 200 | 전부 |
| E-7 | 외국어 상세 | 사이트맵 외국어 URL 전부 번역 산문 ≥ 250(감사 JSON `localized`), 미완 문구 0, 한국어 출처 라벨 0, 미통과 번역은 noindex | 전부 |
| E-8 | 외국어 홈 | `/en` `/ja` `/zh` `/zh-tw` 본문 링크 전수 GET 200(T1: 16 404), 한국어 문장(한글 10자 이상 연속, 밈 원제 칩 제외) 0 | 0 |
| E-9 | 구조화 데이터 | 상세 5·주간 호 2·가이드 2·작품 2의 JSON-LD 파싱: 상세 `WebPage`+`author`(Person `url` `/about#editor`)+`publisher`, 가이드·주간 `Article`. 소유자 또는 QA가 Google Rich Results Test(웹)로 10개 확인 | 오류 0 |
| E-10 | 내부 링크 | 크롤한 모든 페이지의 내부 링크 고유 경로 GET: 404 0, 고아 페이지(사이트맵에 있는데 내부 링크 0) 0 | 0 |
| E-11 | 제목·H1 | `<title>` 중복 0, H1 = 화면 제목, 밈 상세 제목 패턴 02 §6.2 | 맞음 |

---

## M. 모바일 · 반응형

```bash
E2E_BASE_URL=$SITE npx pnpm@10 test:e2e -- e2e/renewal-hubs.spec.ts e2e/renewal-detail.spec.ts
```

| 확인 | 대상 | 통과 |
|---|---|---|
| 가로 넘침 0(`scrollWidth === innerWidth`) | 홈·상세 3·주간 호·허브 2·연표·작품·소개 × 320·375·768·1024·1440 + 가로 667×375 | 0 |
| 터치 대상 ≥ 44px | 하단 탭·헤더·칩·카드·재생 버튼·슬롯 주변 링크 | 전부 |
| 입력 16px 이상(iOS 확대 방지) | 검색창 | 전부 |
| 하단 탭·설치 배너·챗 런처가 본문·슬롯을 가리지 않음 | 375 | 맞음 |
| 세이프에어리어 | 하단 탭 | 맞음 |

## X. 접근성

| 확인 | 방법 | 통과 |
|---|---|---|
| axe 심각·중대 0 | Playwright에서 `page.addScriptTag({ url: "https://cdnjs.cloudflare.com/ajax/libs/axe-core/4.10.2/axe.min.js" })` 후 `axe.run()` — 홈·상세 2·주간 호·허브·소개 | 0 |
| 아이콘은 `aria-hidden`이고 텍스트 라벨이 같이 있음(색·아이콘만으로 상태 전달 0) | DOM 검사 | 전부 |
| 키보드만으로: 검색 → 상세 → 재생 → 관련 밈 → 분류 드롭다운 → 주간 호 | 수동 | 완료 |
| 제목 순서(h1 하나, 건너뛰기 없음) | DOM | 맞음 |
| 대비 4.5:1(신호 배지 포함, 라이트·다크) | axe + 수동 표본 | 맞음 |
| `prefers-reduced-motion`에서 애니메이션·hover 재생 꺼짐 | 에뮬레이션 | 맞음 |

## P. 성능

| ID | 검사 | 명령 | 통과 |
|---|---|---|---|
| P-1 | 실험 CWV(모바일) | `npx --yes lighthouse@12 "$SITE/memes/<short_id>" --form-factor=mobile --only-categories=performance --output=json --output-path=/tmp/lh-detail.json` — 홈·상세 3·주간 호 | LCP < 2.5s, CLS < 0.1, TBT < 200ms |
| P-2 | 응답 | 사이트맵 표본 50개 `curl -w '%{time_starttransfer}'` 3회, 동시 4 이하 | TTFB p95 < 1s(측정 경로를 함께 적는다 — 내 맥 경로가 느린 것은 원인이 아님) |
| P-3 | HTML 무게 | `curl -s $SITE/timeline \| wc -c` 등 | `/timeline`·`/slang` ≤ 300KB, 홈 ≤ 150KB, 상세 중앙 ≤ 150KB |
| P-4 | 광고 켠 뒤 비교 | `ADS_SLOTS` 끈/켠 상태 P-1 비교(스테이징 또는 승인 직후 운영) | LCP 악화 < 10%, CLS < 0.1 |
| P-5 | 필드 CWV | 소유자/QA: Search Console CWV 보고서(28일) | "양호" URL 비율 보고 |

## R. 회귀

| 확인 | 명령 | 통과 |
|---|---|---|
| 기존 테스트 | `(cd server && DATABASE_URL="$(scripts/test-db.sh up)" cargo test)`, `npx pnpm@10 test`, `node server/scripts/build-ui.mjs --check`, `cargo clippy --all-targets -- -D warnings` | 전부 통과 |
| 기존 e2e | `npx pnpm@10 test:e2e -- e2e/ko-detail-chrome.spec.ts`(언어 쿠키·헤더) | 통과 |
| 카드 hover 재생 720p(§20) | 탐색·홈 카드 hover 450ms 뒤 `data-quality` ≥ `hd720` | 통과 |
| 로그인·저장·제보·관리자 화면 | 로컬 수동 표본 | 동작 |
| GA4 이벤트 | 상세에서 재생 클릭 → 네트워크 `collect?…en=meme_video_play` 1회, 파라미터에 `short_id`만 | 맞음 |
| AdSense 준비 스크립트 | `node scripts/audit-adsense-readiness.mjs` | ok |

---

## 보고 형식 (QA → 코디네이터)

```markdown
**판정** Ready to request review / Not ready (이유)
**단계** 1·2·3·4 중 검사한 단계, 대상 릴리스 SHA(`curl -sI $SITE | grep -i x-memecatch-release-sha`)
**실패** 절 ID · AC ID · 근거(URL·수치) · 담당 레인
**A절 73행 표** ID | 판정 | 근거 | 다음 조치  (완전성: 73/73, 누락 0, 중복 0)
**수치 표** D-1 공개 수 · 사이트맵 URL 수 · 반복 문서 수 · 본문 비율 · 외국어 404 · CWV
**소유자 확인 필요** 05-user-decisions의 U 번호
```
