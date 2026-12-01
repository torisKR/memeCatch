# 밈캐치 리뉴얼 — 개발 레인과 작업 (03-tasks)

기준 문서: `02-plan.md`(절 번호는 이 문서를 가리킨다). 검증: `04-qa-plan.md`. 수치 기준: T1 감사
`01-audit.md`(운영 DB 스냅숏 2026-12-01 14:03 KST).

## 0. 공통 규칙

- **레인 4개**: L1 밈 상세 · L2 공개 판정·데이터 · L3 허브·IA·편집 콘텐츠 · L4 신뢰·정책 문서·광고.
- **파일 소유는 겹치지 않는다**(1절 표). 남의 파일이 필요하면 2절의 계약(함수·데이터 형식)만 쓴다. 계약을 바꿔야 하면
  코디네이터에게 알리고 소유 레인이 바꾼다.
- **기반 PR 3개를 먼저 머지한다**(하루 안, 작게): `L2-0`, `L3-0`, `L4-0`. 나머지 작업은 이 위에서 병렬로 한다.
- 브랜치: `renewal/l1-detail`, `renewal/l2-gate`, `renewal/l3-hubs`, `renewal/l4-trust-ads`(기반 PR은 `-base` 접미사).
- 검사(레인마다 PR 전):
  ```bash
  node server/scripts/build-ui.mjs --check
  (cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings)
  (cd server && DATABASE_URL="$(scripts/test-db.sh up)" cargo test)
  npx pnpm@10 test                                   # vitest (scripts/*.test.mjs 포함)
  E2E_BASE_URL=http://127.0.0.1:<로컬 포트> npx pnpm@10 test:e2e -- e2e/renewal-<lane>.spec.ts
  ```
- CSS는 Tailwind 유틸리티만 쓴다. 공용 CSS(`server/ui/site.css`, `globals.css`)는 L4 소유 — 새 규칙이 꼭 필요하면 L4에 요청.
- 화면 문구 규칙: 빈·로딩·자리표시 문구를 서버 HTML에 쓰지 않는다(02 §6.9). 아이콘은 `kit.rs`로만, 라벨과 함께.
- **마이그레이션 금지**(`db/migrations/` 변경 없음). 운영 DB 쓰기는 L2-6만, 02 §11.4 절차로.
- 배포 순서: 02 §12의 단계 1 → 2 → 3 → 4. 머지는 레인 PR 단위, 배포는 main 머지 시 자동(CI `deploy`).

## 1. 레인 요약과 파일 소유

| 레인 | 목표 | 소유 파일(이 레인만 수정) |
|---|---|---|
| **L1 밈 상세** | 02 §6.2 템플릿, 리디렉션(통합), 날짜 값, 외국어 상세 문구·게이트 적용, 원본 장면·작품 정보 호출·표준 사전 블록 배치 | `server/src/pages/meme_detail/**`(T4의 사전 모듈·호출 제외), `server/i18n/meme-edition.json`, `server/ui/embed.js`, `server/tests/renewal_detail.rs`(새로), `e2e/renewal-detail.spec.ts`(새로) |
| **L2 공개 판정·데이터** | `is_publishable`, 목록·사이트맵 게이트, 감사 엔드포인트, 배치 B1~B5, 자동 강등, 공개 가드 | `server/src/pages/content_depth.rs`, `server/src/pages/meme_card.rs`, `server/src/pages/directory.rs`, `server/src/pages/directory_order.rs`, `server/src/routes/public/sitemap.rs`, `server/src/routes/public/localized.rs`, `server/src/routes/public/explore_previews.rs`, `server/src/routes/public/robots.rs`, `server/src/routes/ops.rs`, `server/src/routes/ops/content_audit.rs`(새로), `server/src/routes/sources/dead_link_sweep.rs`, `server/src/routes/admin/meme_editor.rs`, `scripts/renewal/**`(새로), `data/editorial/2026-12-renewal/**`(새로), `server/tests/renewal_publication.rs`(새로), `e2e/renewal-links.spec.ts`(새로) |
| **L3 허브·IA·편집 콘텐츠** | 홈, 「이번 주 밈」, 분류 허브, 연표, 모음 재구성, 닫는 페이지, 내비, 외국어 홈·탐색 | `server/src/pages/home/**`, `weekly.rs`, `timeline.rs`, `slang.rs`, `collections.rs`, `news.rs`, `rankings.rs`, `community/**`, `explore/**`, `locale_explore.rs`, `locale_search.rs`, `search.rs`, `quiz.rs`, `meme_cards.rs`, `global.rs`, `documents/originals.rs`, `chrome/**`, `kit.rs`, `labels.rs`, `i18n/**`, `pages/mod.rs`(라우트 표), `server/src/routes/public/feeds.rs`, `server/i18n/*.json`(단 `meme-edition.json` 제외), 모음 카탈로그 데이터 파일, `server/ui/{home,timeline,slang,explore,menu,quiz,daily-quiz-widget,meme-cards,community,community-new}.js`, `data/editorial/weekly/**`(새로), `server/tests/renewal_hubs.rs`(새로), `e2e/renewal-hubs.spec.ts`(새로) |
| **L4 신뢰·정책·광고** | 편집자 표기·소개·편집 원칙·정정 기록·개인정보, JSON-LD, 광고 로더·슬롯·플래그, PRODUCT/DESIGN 개정 | `server/src/pages/about.rs`, `server/src/pages/documents/**`(단 `originals.rs` 제외), `server/src/pages/json_ld.rs`, `server/src/pages/document.rs`, `server/src/config.rs`, `server/src/pages/ads.rs`(새로), `server/src/pages/editor.rs`(새로), `server/ui/page.js`, `server/ui/site.css`, `server/ui/globals.css`, env 매니페스트(`scripts/check-env-manifest.mjs`가 읽는 목록), `data/editorial/corrections.json`(새로), `PRODUCT.md`, `DESIGN.md`, `server/tests/renewal_trust_ads.rs`(새로), `e2e/renewal-ads.spec.ts`(새로) |
| **T3 작품** | 작품 데이터·정보 블록·작품 허브 | `server/src/pages/works.rs`, `data/works/**`, `pages/mod.rs`의 `works` 모듈·`/works/{slug}` 라우트 |
| **T4 우리말샘** | 검증된 우리말샘 인용 | `data/external/urimalsaem.json`, `server/src/pages/meme_detail/dictionary_citation.rs`와 상세 호출 한 줄, 산문 길이 제외 테스트 |
| **T5 스튜디오·고전짤** | `/studio` noindex·비노출, 고전짤 | `server/src/pages/studio.rs`, `server/ui/studio.js`, `components/studio/**` |

`pages/mod.rs`에 `ads`·`editor` 선언은 L3-0에서 추가한다. 코디네이터가 T3·T4·T5 결과를 이 기반 위로 통합한다.

## 2. 레인 사이 계약

L1은 작품 블록 호출과 우리말샘 블록 위치를 맡고, L3는 스튜디오 내비 링크 제거를 맡는다.

| 계약 | 소유 | 사용 | 형식 |
|---|---|---|---|
| 공개 판정 | L2 (`content_depth.rs`) | L1, L3 | `pub fn has_verified_video(contents: &[ContentRow]) -> bool` · `pub fn has_two_sources(sources: &[SourceRow]) -> bool` · `pub fn is_publishable(input: &DepthInput<'_>) -> bool` (= `is_indexable && has_verified_video && has_two_sources`) · `pub struct LocalizedText<'a> { description, origin, usage_note, caution, usage_examples }` · `pub fn localized_prose_chars(t: &LocalizedText<'_>) -> usize`. `ContentRow`에 `platform: Option<String>`, `kind: Option<String>`(`#[serde(rename = "type")]`) 추가, `DEPTH_COLUMNS`·`depth_embeds!`가 두 필드를 싣는다 |
| 통합 목록 | L2 (`data/editorial/2026-12-renewal/merge.json`) | L1 (리디렉션) | 02 §4.4 JSON. 기반 PR에서 `{"version":1,"decided_at":null,"merges":[],"keep_both":[]}` |
| 카테고리 → 분류 허브 경로 | L3 (`labels.rs`) | L1 (breadcrumb) | `pub fn category_hub(category: &str) -> Option<(&'static str /*label*/, &'static str /*path*/)>` |
| 작품 | T3 (`data/works/works.json`, `works.rs`) | L1 (작품 정보 블록), L2 (사이트맵) | 02 §10 JSON. `pub fn work_for(short_id: &str) -> Option<&'static Work>` · `pub fn hub_slugs() -> impl Iterator<Item=&'static str>` · `pub fn work_block(work: &Work, hub_href: Option<&str>) -> Markup`. `hub_slugs`는 데이터 파일의 후보만 낸다(DB를 모른다). "공개 밈 3개 이상"은 DB를 읽는 쪽이 거른다: 작품 허브 라우트(T3)와 사이트맵(L2)이 같은 조건을 쓴다 |
| 우리말샘 인용 | T4 | L1 (블록 위치) | 데이터·렌더 함수·상세 호출은 T4가 맡는다. 인용은 `content_depth` 산문 길이에 포함하지 않는다 |
| 스튜디오 | T5 | L3 (내비) | T5가 `/studio` noindex·비노출을 맡고 L3가 내비 링크를 제거한다 |
| 주간 호 | L3 (`data/editorial/weekly/*.json`, `weekly.rs`) | L2 (사이트맵), L1 ("실린 호" 링크) | `pub struct Issue { slug, number, title, published: Date, modified: Option<Date>, items: Vec<Item> }` · `pub fn issues() -> &'static [Issue]` · `pub fn issues_for(short_id: &str) -> Vec<&'static Issue>` |
| 광고 슬롯 | L4 (`ads.rs`) | L1, L3 | `pub enum Placement { DetailAfterMeaning, DetailBeforeRelated, WeeklyAfterItem(u8), GuideSection(u8), WorkAfterList, HomeAfterRecent }` · `pub fn slot(site: &Site, placement: Placement, eligible: bool) -> Markup` — 플래그가 꺼져 있거나 `eligible == false`면 빈 마크업 |
| 편집자 | L4 (`editor.rs`) | L1, L3 | `pub const NAME: &str = "토리스";` · `pub const URL: &str = "/about#editor";` · `pub fn byline(published: Option<&str>, reviewed: Option<&str>) -> Markup` |
| 정정 기록 | L4 (`data/editorial/corrections.json`) | L1 (건수) | `pub fn corrections_for(short_id: &str) -> usize` (`documents/editorial.rs`) |
| 아이콘 | L3 (`kit.rs`) | 모두 | 기반 PR에서 `Newspaper, Clock, ShieldCheck, PenLine, Users, Film, Quote` 변형 추가 |
| 날짜 | L1 | L4 (`json_ld.rs`) | L1이 `MemeTerm.updated_at`에 **02 §4.8의 내용 검토일**(또는 `None`)을 넣는다. 필드 이름은 그대로 두고 의미만 바꾼다 |
| 설정 | L4 (`config.rs`) | L2, L3 | `ads_loader: bool`(`ADS_LOADER`), `ads_slots: bool`(`ADS_SLOTS`), `adsense_slot_inarticle/display: Option<String>`, `publish_guard: bool`(`PUBLISH_GUARD`, 기본 켬) |

## 3. 기반 PR (먼저, 하루 안)

| PR | 내용 | 테스트 |
|---|---|---|
| `L2-0` | 2절 공개 판정 함수 + `ContentRow` 필드 + SQL 컬럼, 빈 `merge.json`·`sensitive.json`. 아직 어디에도 적용하지 않음 | `content_depth.rs` 단위 테스트: 영상 플랫폼·상태 조합 8가지, 출처 2곳(위키만 2개면 거짓, 같은 문서 다른 앵커는 1개), 번역 산문 길이 |
| `L3-0` | 아이콘 7개, `labels::category_hub`, `weekly.rs`의 데이터 읽기 함수와 빈 주간 호 디렉터리, `pages/mod.rs`에 `ads`·`editor` 모듈 선언 | `kit.rs` 기존 아이콘 라벨 테스트에 새 변형 추가 |
| `L4-0` | `config.rs` 플래그, `ads.rs` 골격(항상 빈 마크업), `editor.rs` 상수·`byline`, 빈 `corrections.json` + `corrections_for` | 플래그 기본값 테스트, `byline` 출력 테스트 |

---

## L1 — 밈 상세

### 단계

1. **반복·틀 제거**(02 §6.2 표): `view.rs` 정답 카드의 사용 메모 줄 삭제, "메신저 시뮬레이션"·"추천 활용 예시"·"…모범 용례"
   라벨 삭제, `appendix.rs`의 `safety_rationale`·`lifecycle_guide` 삭제, 상황별 신호를 "값 2종 이상일 때 칩만"으로 교체,
   `sections.rs`의 `auth_invite` 삭제, 댓글 블록 항상 숨김.
2. **유래 중복 생략**: 정규화(공백·문장부호 제거) `origin`이 `description`에 포함되거나 앞 25자가 같으면 유래 섹션을 그리지 않는다.
3. **출처 하나로**: `sources.rs`의 `panel`과 `evidence`를 하나의 "출처" 목록으로(번호·매체·제목·수집일·도메인), 서지 상태 문구 삭제,
   "Web" 대신 도메인.
4. **편집 정보 블록**: `editor::byline` + 처음 공개일 + 내용 검토일(02 §4.8) + 정정 건수 링크 + 접힌 "출처·예문 보태기".
5. **관련 밈 실관계만**: `related.rs`의 `trend_score` 대체(`continue_stream`의 fallback) 삭제, 같은 작품(`works::work_for`) 관계 추가,
   2개 미만이면 섹션 없음. "이어서 읽을 밈"(`neighbour_links`) 삭제, breadcrumb에 `labels::category_hub`.
6. **원본 장면 블록**(`embed.rs`, `ui/embed.js`): facade(정지 이미지 + 재생 버튼, `aspect-ratio:16/9`), 클릭 시 1280×720 논리 iframe +
   `transform: scale`, `caption`·채널명·원본 링크, 재생 시 GA4 `meme_video_play`(`{short_id}`만). 글자 카드(`meme-card-art`)를 대표로
   그리는 분기는 공개 문서에서 오지 않게 남겨 두되(비공개 미리보기용) 공개 경로 테스트로 막는다. OG 공유 이미지는 대표 영상 썸네일 기반.
7. **작품 정보·표준 사전 블록**: 작품 정보는 `works::work_block`을 호출한다. 우리말샘 인용 블록은 T4가 구현하고 L1이 위치를 정한다.
8. **레이아웃**: 데스크톱 왼쪽 고정 열 제거 → 768px 단일 열, 관련 밈만 `max-w-site`.
9. **광고 자리**: `ads::slot(DetailAfterMeaning, eligible)`·`ads::slot(DetailBeforeRelated, eligible_long)`. `eligible` = 기존
   `may_carry_ads` + `is_publishable` + `safety_level != "red"` + 뜻 ≥ 150자, `eligible_long` = `eligible` + 고유 산문 ≥ 600.
10. **날짜**: `MemeTerm.updated_at` = `content_reviewed_at`(그 값이 `published_at` 이상일 때만, 아니면 `None`). 화면 "내용 검토"도 같은 값.
    `updated_at` 컬럼을 상세 어디에서도 읽지 않는다.
11. **통합 리디렉션**: `mod.rs`가 `include_str!`로 `merge.json`을 읽어 `loser` → 승자 정규 경로 **301**(공개 행 조회 전, 쿼리 유지).
    외국어 경로(`edition.rs`)는 승자의 같은 언어 번역이 4.6을 통과하면 그 경로, 아니면 한국어 승자로 301.
12. **외국어 상세**(`edition*.rs`, `meme-edition.json`): "Ratings by context haven't been confirmed yet." 계열 키 삭제·미렌더,
    출처 라벨 언어별(`나무위키` → Namu Wiki / ナムウィキ / 纳木维基 / 納木維基), 4.6 미통과면 `noindex, follow`,
    hreflang은 통과한 짝만. 위 1~5와 같은 블록 규칙을 외국어 상세에도 적용.
13. **제목**: `seo.rs` 패턴 `{제목} 뜻과 유래 — 원본 장면·쓰는 법 | 밈캐치`(길면 기존 축약 규칙).

### 추가할 테스트

- `server/tests/renewal_detail.rs`(Docker 테스트 DB, 레인 전용 시드 `server/tests/fixtures/renewal_l1_seed.sql`):
  - `no_sentence_repeats_three_times`: 주의·사용 메모가 있는 픽스처 밈 HTML에서 문장 단위 최대 반복 ≤ 2.
  - `removed_template_phrases_are_absent`: "메신저 시뮬레이션", "모범 용례", "트렌드 수명 분석", "실전 사용 제안", "이 판정의 근거",
    "어디서 써도 될까요", "로그인하면 밈캐치를 200%", "서지 확인 중", "근거 출처 준비 중", "이어서 읽을 밈"이 0회.
  - `blocks_render_only_with_data`: 상황별 값이 모두 같으면 상황 칩 없음 / 2종이면 4칩 · 유래가 뜻에 포함되면 유래 없음 ·
    관련 밈 실관계 1개면 섹션 없음 · 작품 매핑 없으면 작품 블록 없음.
  - `related_has_no_trend_fallback`: 관계 없는 밈의 관련 섹션이 비어 있다(인기 밈이 끼지 않음).
  - `date_modified_follows_content_reviewed_at`: (a) `content_reviewed_at` 있음 → JSON-LD `dateModified` = 그 값, (b) 없음 → 키 없음,
    (c) `content_reviewed_at < published_at` → 키 없음, (d) `updated_at`만 바뀐 픽스처 → 출력 불변.
  - `merged_loser_redirects_301_once`: ko·en 패자 경로 → 301 → 승자 200.
  - `public_detail_never_shows_card_art`: 공개 픽스처 상세의 대표 자리 `/api/media/meme-card-art/` 0.
  - `edition_has_no_unconfirmed_or_korean_labels`: en·ja·zh·zh-tw에서 미완 문구 0, "나무위키" 0.
  - `edition_noindex_below_localized_gate`: 번역 산문 249 → `noindex, follow`, 250 → index.
  - `ad_slots_follow_eligibility`: 플래그 켠 설정에서 red 밈 슬롯 0, 뜻 149자 D1 0, 산문 599자 D2 0.
- `e2e/renewal-detail.spec.ts`(390·1280):
  - 상세 3종(유행어·챌린지·드라마 명대사)에서 블록 순서가 02 §6.2와 같다, 가로 넘침 0.
  - 원본 장면: 클릭 전 `iframe` 0 → 클릭 후 1, 재생 버튼 이름 있음, 키보드(Enter)로 재생.
  - 관련 밈 카드 hover 재생(§20) 회귀 없음(`data-quality`가 `hd720` 이상).
  - 모든 아이콘이 `aria-hidden`이고 같은 버튼·제목에 텍스트 라벨이 있다.

### 수용 기준

| ID | 기준 | 측정 |
|---|---|---|
| AC-L1-01 | 공개 상세 전수(크롤)에서 같은 문장 3회 이상 반복 0, 02 §6.2 삭제 문구 0 | 04 S-4 |
| AC-L1-02 | 데이터 없는 블록이 HTML에 없다(위 테스트 통과) | cargo test |
| AC-L1-03 | 상세 본문/컨테이너 텍스트 비율 중앙 ≥ 0.70 (현재 0.53) | 04 S-4 |
| AC-L1-04 | 공개 상세 대표 자리 글자 카드 0 (T1: 57), OG 이미지가 글자 카드인 공개 상세 0 | 04 S-3 |
| AC-L1-05 | JSON-LD `dateModified` = 4.8 규칙, `dateModified < datePublished` 0 (T1: 117) | 04 E-5 |
| AC-L1-06 | `merge.json` 패자 전부 301 한 번 → 승자 200 (ko·외국어) | 04 E-6 |
| AC-L1-07 | 관련 밈 슬롯 중 "고정 인기 9개" 비율 24% → 실관계 아닌 카드 0 | 04 S-4 |
| AC-L1-08 | 외국어 상세 미완 문구 0, 한국어 출처 라벨 0, 4.6 미통과 번역은 noindex | 04 E-7 |
| AC-L1-09 | 원본 장면 facade: 첫 화면 iframe 0, 재생 시 이벤트 1회, 영상 블록과 광고 슬롯 사이 섹션 ≥ 1 | e2e, 04 A절 |
| AC-L1-10 | 표준 사전 블록 30건 이하, 각 블록에 링크·라이선스 문구, 산문 길이에 포함되지 않음(단위 테스트) | cargo test |
| AC-L1-11 | 모바일 375·1280에서 가로 넘침 0, 터치 대상 44px 이상, axe 심각 0 | 04 M·X절 |

### 운영 DB 쓰기

없음.

---

## L2 — 공개 판정 · 데이터

### 단계

1. `L2-0` 기반 PR(3절).
2. **목록 게이트 적용**: `localized.rs` discovery(`DiscoveryRow::is_indexable` → `is_publishable`), `meme_card.rs`의 목록 쿼리,
   `directory.rs`의 `indexable_ids`, `explore_previews.rs`가 모두 `is_publishable`을 쓴다. 외국어 목록은 4.6.
   `house_original`도 같은 판정으로 목록에서 거른다(DB는 손대지 않음).
3. **사이트맵**(`sitemap.rs`): 02 §8.1 포함·제외 목록, `STATIC_PAGES`에서 `/news`·`/community`·`/rankings` 제거, `/weekly` 호(`weekly::issues()`),
   작품 허브(`works::hub_slugs()` 중 공개 밈 3개 이상), `/memes?page>1` 제외, 외국어 상세 4.6, lastmod 4.8(밈은
   `content_reviewed_at` 또는 `published_at`, 번역은 번역 `updated_at`이 한국어 `published_at` 이상일 때만).
4. **감사 엔드포인트** `GET /api/ops/content-audit`(`CRON_SECRET` Bearer, anon 읽기, 쓰기 없음). 응답 JSON:
   ```json
   { "generated_at": "…", "public_total": 3721,
     "memes": [ { "id": "…", "short_id": "…", "title": "…", "status": "approved", "origin_kind": "catalog",
                  "doc_class": "meme", "safety_level": "green", "G": true, "V": false, "S": true,
                  "prose_chars": 412, "score": 7, "source_count": 2, "published_at": "…", "content_reviewed_at": null,
                  "action": "B1" } ],
     "duplicate_candidates": [ { "a": "…", "b": "…", "rule": "title|jaccard|video", "score": 0.61 } ],
     "localized": [ { "short_id": "…", "locale": "en", "prose_chars": 233, "passes": false } ] }
   ```
   `action`은 02 §4.3 처리표의 첫 일치 줄(`H`·`B5`·`B3`·`B4`·`B1`·`B2`·`keep`). `merge.json`·`sensitive.json`을 읽어 반영.
5. **판정 파일 작성**:
   - `merge.json`: 감사의 `duplicate_candidates` 중 사이트맵 URL이 2개 이상인 그룹(T1: 49)부터 쌍마다 "같은 대상인가"를 판정해
     `merges`/`keep_both`에 한 줄 근거와 함께 적는다. T1 확인 10건과 기존 308 2건(`cssqxwmb`, `9ajbp6w6` → `gnact78h`)은 `merges`.
     양쪽 어느 하나라도 `house_original`이면 넣지 않는다. 승자 규칙 02 §4.4.
   - `sensitive.json`: red 문서 전부(공개 71)와 제목·태그에 성·폭력·참사·특정 개인이 드러나는 문서를 읽고 02 §4.7 기준으로 판정,
     `{short_id, reason}`.
6. **배치 B1~B5**(아래 "운영 DB 쓰기").
7. **자동 강등**(`dead_link_sweep.rs`): dead로 표시한 뒤 그 밈에 V 영상이 하나도 남지 않고 공개이며 `house_original`이 아니면
   `fact_checking`으로 내리고 `job_runs.detail`에 `{demoted: [short_id…]}`. 한 실행에서 20건을 넘으면 강등하지 않고 경고만(오탐 폭주 방지).
8. **공개 가드**(`meme_editor.rs`): `approved`(또는 `limited`)로 가는 전이 전에 대상 행을 읽어 `is_publishable` 검사. 거짓이면
   "공개 조건 미달: 영상 없음 / 출처 2곳 미만 / 설명 부족(산문 N자·점수 M)" 메시지로 거부. `config.publish_guard == false`면 건너뜀.
   `publish_house_original` 경로는 바꾸지 않는다. 4.4 유사 후보가 있으면 경고 문구만 붙인다.
9. **robots** 확인 테스트만 추가(`Mediapartners-Google` 미차단).

### 추가할 테스트

- `content_depth.rs` 단위 테스트(기반 PR).
- `server/tests/renewal_publication.rs`(시드 `fixtures/renewal_l2_seed.sql`: 영상 없음·TikTok만·dead 영상·출처 1개·위키 2개·
  house_original·event·limited·red·정상 각 1건 이상):
  - `lists_and_sitemap_show_only_publishable`: 사이트맵·`/memes`·탐색 카드·홈 최근 목록에 비통과 밈 0, 통과 밈 전부.
  - `sitemap_excludes_closed_pages_and_page_n`: `/news`·`/community`·`/rankings`·`/quiz`·`/studio`·`/meme-cards`·`/global`·`/memes?page=2` 0.
  - `sitemap_lastmod_rule`: 내용 검토일 있음/없음/게시일보다 이름 3경우.
  - `localized_gate`: 번역 산문 249/250, 원문 비공개면 외국어도 제외, hreflang 짝.
  - `content_audit_requires_secret_and_is_read_only`: 토큰 없으면 401, 호출 전후 DB 행 해시 같음, `action` 분류가 처리표 순서대로.
  - `dead_link_sweep_demotes_last_video_only`: 영상 2개 중 1개 dead → 유지, 마지막 dead → 강등, house_original → 유지, 21건 → 강등 0.
  - `publish_guard_rejects_unpublishable`: 영상 없음 밈 `rights_checking → approved` 거부 + 메시지, 통과 밈은 성공, 플래그 끄면 통과.
- `scripts/renewal/build-batches.test.mjs`(vitest): 감사 JSON 픽스처 → 생성 SQL에 `house_original` 제외 조건이 모든 UPDATE에 있고,
  `meme_contents`에 대한 쓰기가 0이며, 기대 행 수 검사가 들어가고, rollback이 두 단계 전이 + 값 복원인지.
- `e2e/renewal-links.spec.ts`: 사이트맵 URL 전수(또는 300개 표본) GET 200·noindex 0·canonical 자기 자신, 외국어 홈 4개의 본문 링크 전수 200.

### 수용 기준

| ID | 기준 (T1 수치 → 목표) | 측정 |
|---|---|---|
| AC-L2-01 | 공개 한국어 밈 100% `is_publishable`. live 영상 없는 공개 1,396 → 0, 사이트맵 66 → 0, 출처 1개 이하 사이트맵 35 → 0 | 감사 엔드포인트, 04 D-1 |
| AC-L2-02 | 사이트맵 한국어 밈 URL 수 = 공개 통과 밈 수, 사이트맵 안 noindex 0, 비공개 밈 0 | 04 E-1 |
| AC-L2-03 | 사이트맵 URL 2개 이상 유사 그룹 49 → 0 (`keep_both` 근거 있는 쌍 제외), `merge.json` 패자 전원 비공개 | 04 D-3 |
| AC-L2-04 | 감사 엔드포인트: 비밀 없으면 401, 읽기 전용, 처리표 순서 | cargo test |
| AC-L2-05 | B1~B5 rollback을 로컬 Docker DB(운영 덤프 복원본)에서 실행해 대상 행이 적용 전과 컬럼 단위로 같다 | 04 D-4 |
| AC-L2-06 | 외국어 사이트맵 URL 전부 4.6 통과(번역 산문 250 미만 29 → 0), hreflang 짝이 양방향 | 04 E-7 |
| AC-L2-07 | 사이트맵 lastmod가 4.8 규칙과 100% 일치, lastmod < 게시일 0 | 04 E-5 |
| AC-L2-08 | 자동 강등·공개 가드 테스트 통과, 운영 첫 실행 `job_runs` 기록 확인 | cargo test, 04 D-5 |
| AC-L2-09 | 배치 전후 `house_original` 행과 `meme_contents` 전체의 해시가 같다 | 04 D-2 |
| AC-L2-10 | 공개 밈 수가 02 §4.3 예상 범위(약 480~560) 안. 벗어나면 원인을 감사 JSON으로 설명 | 04 D-1 |

### 운영 DB 쓰기 (L2-6)

**누가·언제.** L2 담당이 단계 2에서, L2 코드(단계 1)가 운영에 배포되고 04 S·E 1차가 통과한 뒤. 소유자 위임으로 별도 확인을 기다리지
않는다. VM 접근은 기존 경로(`ssh oci-tailscale`, `docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch`). 접근이 막히면
코디네이터에게 escalation.

**절차.**

1. **dry-run**: `curl -H "Authorization: Bearer $CRON_SECRET" https://catchmeme.com/api/ops/content-audit > audit.json` →
   `node scripts/renewal/build-batches.mjs audit.json --out data/editorial/2026-12-renewal/sql/<UTC>` → 배치별 대상 수 확인.
   상한(B1 ≤ 1,500 · B2 ≤ 2,200 · B3 ≤ 200 · B4 ≤ 100 · B5 ≤ 60)을 넘으면 멈추고 보고. 먼저 `select lower(platform), type,
   availability, count(*) from public.meme_contents group by 1,2,3`로 V 조건의 실제 값 표기를 확인(대소문자).
2. **리허설**: 운영 덤프를 로컬 Docker DB에 복원해 apply → 검증 → rollback → 대상 행 비교(AC-L2-05).
3. **백업**(VM):
   ```bash
   ts=$(date -u +%Y%m%dT%H%M%SZ); dir=~/backups/renewal-2026-12/$ts; mkdir -p "$dir"
   docker exec memecatch-postgres-1 pg_dump -U postgres -d memecatch -Fc --data-only \
     -t public.memes -t public.meme_sources -t public.meme_translations > "$dir/tables.dump"
   # 배치 대상 행 원본값(JSONL) — 생성기가 만든 backup.sql이 \copy로 저장
   docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch -v ON_ERROR_STOP=1 -f - < backup.sql > "$dir/targets.jsonl"
   sha256sum "$dir"/* > "$dir/SHA256SUMS"; ls -l "$dir"
   ```
   `targets.jsonl` 행 수 = 배치 대상 합계인지 확인. 다르면 멈춤.
4. **적용**(배치 순서 B5 → B3 → B4 → B1 → B2, 배치마다 한 트랜잭션):
   `docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch -v ON_ERROR_STOP=1 -1 -f - < B5.apply.sql`
5. **확인**: 감사 엔드포인트 재실행(`action`이 모두 `keep` 또는 `H`), 사이트맵 URL 수, 표본(배치마다 3개) 주소 404/301, `/memes` 개수.
6. **기록**: `data/editorial/2026-12-renewal/applied.json`(배치별 대상 short_id·건수·UTC 시각·백업 경로)을 커밋. L4가 이 파일로 정정 기록을 만든다.

**SQL 범위**(생성기가 id 목록을 리터럴로 넣는다. 모든 UPDATE는 `m.origin_kind is distinct from 'house_original'`과 현재 상태 조건을 함께 건다.
`meme_contents`는 어떤 배치도 쓰지 않는다):

```sql
-- 공통 머리
set local lock_timeout = '15s';
set local statement_timeout = '5min';

-- B1 영상 없음 / B2 기준 미달 / B3 사건 기록 / B4 제한 공개·민감 : 상태만 바꾼다
do $$ declare n int; begin
  update public.memes m set moderation_status = 'fact_checking'
   where m.id = any('{<uuid>,…}'::uuid[])
     and m.moderation_status in ('approved','limited')
     and m.origin_kind is distinct from 'house_original';
  get diagnostics n = row_count;
  if n <> <expected> then raise exception 'B1 expected % rows, got %', <expected>, n; end if;
end $$;
-- B1은 같은 문장에 V 재확인 조건을 덧붙인다(그 사이 영상이 붙은 밈은 건너뛰고 기대 수를 넘지 않게):
--   and not exists (select 1 from public.meme_contents c where c.meme_id = m.id and c.moderation_status = 'approved'
--        and c.availability in ('live','unchecked') and lower(c.platform) in ('youtube','youtube_shorts')
--        and c.type in ('video','embed'))
--   이 경우 기대 행 수 검사는 "≤ expected"로 한다.

-- B5 통합(쌍마다)
update public.meme_sources s set meme_id = '<winner>'
 where s.meme_id = '<loser>' and coalesce(s.hidden_from_public, false) = false
   and not exists (select 1 from public.meme_sources w
                    where w.meme_id = '<winner>' and lower(btrim(w.source_url)) = lower(btrim(s.source_url)));
update public.memes set aliases = array_append(aliases, '<loser title>')
 where id = '<winner>' and not ('<loser title>' = any(aliases)) and origin_kind is distinct from 'house_original';
update public.memes set moderation_status = 'fact_checking'
 where id = '<loser>' and moderation_status in ('approved','limited') and origin_kind is distinct from 'house_original';
```

**rollback SQL 범위**(생성기가 백업값으로 만든다, 배치 역순 B2 → B1 → B4 → B3 → B5):

```sql
-- 상태: 전이 트리거가 한 단계씩만 허용 → 두 번
update public.memes m set moderation_status = 'rights_checking'
  from (values ('<uuid>'::uuid), …) v(id)
 where m.id = v.id and m.moderation_status = 'fact_checking';
update public.memes m
   set moderation_status = v.status::public.moderation_status,
       published_at = v.published_at, content_reviewed_at = v.content_reviewed_at, aliases = v.aliases
  from (values ('<uuid>'::uuid, 'approved', '<ts>'::timestamptz, '<ts>'::timestamptz, '{…}'::text[]), …)
       v(id, status, published_at, content_reviewed_at, aliases)
 where m.id = v.id and m.moderation_status = 'rights_checking';
-- B5 출처 원복: 옮긴 meme_sources.id 목록(백업)으로 meme_id를 패자로 되돌린다
update public.meme_sources set meme_id = '<loser>' where id = any('{<moved source ids>}'::uuid[]);
```

`updated_at`은 어디에도 쓰지 않으므로 복원하지 않는다(트리거가 덮어쓸 수 있음). 최악의 경우 `tables.dump`를 별도 스크래치 DB에
`pg_restore` 해서 필요한 행만 UPDATE로 옮긴다(운영 표를 비우거나 덮지 않는다).

---

## L3 — 허브 · IA · 편집 콘텐츠

### 단계

1. `L3-0` 기반 PR(3절).
2. **외국어 홈 먼저**(단계 1에 같이 배포): `home/edition.rs`가 4.6을 통과한 밈만 링크(현재 404 16건 제거), 한국어 안전 가이드·
   자가진단 블록 제거, 그 언어 문자열만.
3. **홈**(02 §6.1): 3D 장면·"01 발견 02 맥락 03 참여"·퀴즈 위젯("0일 연속" 포함)·TPO 가이드 카드·밈대결·커뮤니티 유도·사용 신호
   펼침 제거. 검색 → 「이번 주 밈」(호가 있을 때만) → 최근 정리한 밈(같은 분류 2연속까지) → `ads::slot(HomeAfterRecent, true)` →
   분류·작품 입구(`kit::chip_link`) → 만드는 방법(`kit::steps` 4단계 + 편집 원칙·편집자 링크).
4. **「이번 주 밈」**(`weekly.rs`, 라우트 `/weekly`, `/weekly/{yyyy}-w{ww}`): 데이터 형식
   ```json
   { "number": 1, "slug": "2026-w49", "title": "이번 주 밈 — 2026년 12월 1주", "published": "2026-12-04",
     "modified": null, "intro": "편집자 소개 2~3문장",
     "items": [ { "short_id": "…", "why_now": "150~300자 수기 해설", "sources": ["https://…"] } ] }
   ```
   항목 뒤 슬롯 W1(2번째 뒤)·W2(4번째 뒤, 항목 4개 이상), byline, 지난 호·다음 호. 호가 0개면 `/weekly`는 지난 호 목록 없이 "이번 주 밈"
   소개 한 문단과 분류 입구만(빈 상태 문구 금지). RSS(`feeds.rs`)에 호 추가.
   **1호(단계 3)와 2호(단계 4) 작성**: 해당 주 실제로 퍼진 밈 3~5개(공개 밈 중), 항목마다 출처 1개 이상을 원문으로 대조,
   해설은 사람이 확인한 사실만. 편집 일정·작성 규칙은 `data/editorial/weekly/README.md`.
5. **작품 허브 연동**: T3가 만든 작품 허브를 홈·내비에 연결한다. 허브 노출은 공개 밈 3개 이상 조건을 따른다.
6. **분류 허브**: `/slang`을 "유행어·줄임말" 허브로(카드 레일 제거, 편집 소개 400~600자, 연대별 텍스트 목록), `/collections/{challenge,song,image}`를
   같은 형식으로. `/collections` 색인은 분류 허브 4개 + 규칙(편집 소개 400자 + 공개 밈 8개 + 필터 결과와 다름) 통과 모음만.
7. **연표**(`timeline.rs`): 연대 소개 4개(각 300~500자, 출처), 해마다 공개 밈 한 줄 목록, 앵커 `#y1990s`…, HTML 300KB 이하.
8. **닫기·리디렉션**(02 §5.2): `/news` → 301 `/weekly`(소식의 상시 팁 3개는 L4 가이드로 넘김 — 본문은 L4가 옮긴다), 모음 `latest`·연대 4·`phrase` 301,
   `/rankings` 표시 스위치 끔 + noindex, `/community*`·`/quiz`·`/meme-cards`·`/global` noindex, `/meme-cards`는 공개 밈 카드만,
   `/quiz` 서버 HTML 로딩 문구 제거, 탐색 쿼리 주소 noindex + canonical.
9. **내비**(`chrome/*`): 02 §5.1. 모바일 하단 탭 홈·이번 주·찾기·MY, 데스크톱 헤더 분류 드롭다운, 푸터 링크 목록. 언어 메뉴 20개 유지.
10. **오리지널**(`documents/originals.rs`): "밈캐치가 만든 캐릭터 콘텐츠" 라벨, 사전 목록과 분리 유지.

### 추가할 테스트

- `server/tests/renewal_hubs.rs`:
  - `hubs_have_no_empty_or_loading_copy`: `/`, `/weekly`, `/slang`, `/collections`, `/timeline`, 외국어 홈 4개에서 "아직 없어요",
    "곧 열려요", "집계 중", "자동으로 모았어요", "가져오고 있어요", "0일 연속", "○○", "표본 적음" 0회.
  - `home_recent_mixes_categories`: 같은 분류 3연속 0.
  - `weekly_issue_items_are_public_and_sourced`: 모든 호 항목이 공개 밈, `why_now` 150~300자, 출처 1개 이상(데이터 파일 검사 — 빌드 시 실패).
  - T3 검증 `works_hub_requires_three_public_memes`: 2개면 404, 3개면 200 + 사실 출처 링크.
  - `retired_routes_redirect_once`: 02 §5.2 표 전부 301 한 번.
  - `closed_pages_are_noindex_and_unlinked`: noindex 대상 페이지 meta, 헤더·하단 탭·푸터·홈에 링크 0.
  - `edition_home_links_resolve`: 외국어 홈 4개의 밈 링크 대상이 모두 200(테스트 DB), 한국어 문장(한글 10자 이상 연속, 밈 원제 칩 제외) 0.
  - `timeline_and_slang_are_light`: HTML 300KB 이하.
- `e2e/renewal-hubs.spec.ts`(320·375·768·1280·1440):
  - 홈 첫 화면에 H1·검색창·「이번 주 밈」(호 있을 때) 보임, 가로 넘침 0.
  - 하단 탭 4개, 각 44px 이상, 현재 탭이 색+막대로 표시.
  - 헤더 분류 드롭다운 키보드로 열고 닫기, Esc.
  - 외국어 홈 4개에서 첫 카드 클릭 → 200 문서.

### 수용 기준

| ID | 기준 (T1 수치 → 목표) | 측정 |
|---|---|---|
| AC-L3-01 | 허브·홈의 빈·로딩·자리표시 문구 0 (밈대결 빈 문구 3회·퀴즈 로딩·"0일 연속"·주간 "자동으로 모았어요" → 0) | cargo test, 04 S-1 |
| AC-L3-02 | 홈 최근 밈 같은 분류 3연속 0 (현재 6/6 챌린지) | cargo test |
| AC-L3-03 | 「이번 주 밈」 1호(단계 3)·2호(단계 4) 발행, 항목 3~5개, 각 해설 150~300자·출처 ≥ 1, 공개 밈만 | 04 C-2 |
| AC-L3-04 | 허브에 글자 카드 이미지 0(`/slang` 카드 레일 제거) | 04 S-3 |
| AC-L3-05 | 02 §5.2 리디렉션 전부 301 한 번, noindex 표 일치, 소식 정적 9건 비공개 | 04 E-6 |
| AC-L3-06 | 외국어 홈 링크 404 16 → 0, 한국어 문단 0 | 04 E-8 |
| AC-L3-07 | `/timeline`·`/slang` HTML ≤ 300KB(현재 1.18MB·485KB), 연대 소개 4개 각 ≥ 300자 | 04 P-3 |
| AC-L3-08 (T3) | 작품 허브 ≥ 8개(조건 충족), 각 편집 소개 ≥ 200자·사실 출처 링크·라이선스 표기, 스틸·포스터 0 | 04 C-3 |
| AC-L3-09 | 헤더·하단 탭·푸터·홈에 커뮤니티·순위·소식·퀴즈·스튜디오 링크 0, 하단 탭 4개, 언어 메뉴 20개 그대로 | 04 S-1 |
| AC-L3-10 | 분류 허브 4개 각 편집 소개 ≥ 400자, 남은 모음 전부 규칙 충족 | 04 C-3 |

### 운영 DB 쓰기

없음(소식 9건은 코드가 301로 대체, 커뮤니티 글은 그대로 둔다).

---

## L4 — 신뢰 · 정책 문서 · 광고

### 단계

1. `L4-0` 기반 PR(3절).
2. **JSON-LD**(`json_ld.rs`): 밈 상세 `WebPage`에 `author`(Person 편집자)·`publisher`(Organization), `Person`은 `editor.rs` 값과
   `/about#editor`, 가이드·주간 호용 `article(...)` 함수(헤드라인·날짜·author). `dateModified`가 없으면 키를 내지 않는다(이미 그렇게
   동작하는지 테스트로 고정).
3. **소개**(`about.rs`): 02 §7.2 목차로 다시 쓰기, `#editor` 카드(이름·역할·하는 일·GitHub 링크, 사진 없음), 공개 수는 서버가 현재 값으로.
4. **편집 원칙**(`documents/editorial.rs`): 02 §7.3 목차, `#corrections` 표(`corrections.json`). 화면에 없는 기능 서술 삭제("이 판정의 근거"
   상황별 4칸, 조회 추이 기반 게이지 등). 개정일 갱신.
5. **정정 기록 채우기**: L2 `applied.json`이 나오면(단계 2 뒤) 통합 N건·비공개 N건·출처를 고친 문서를 실제 내용대로 `corrections.json`에.
6. **가이드**(`documents/guides.rs`): byline·게시일·수정일·`Article`, 관련 밈 링크(공개 밈만), 소식의 상시 팁 3개를 해당 가이드
   (저작권·출처·AI 합성 확인)에 흡수, 본문 1,000자마다 `ads::slot(GuideSection(n), true)`(최대 3).
7. **개인정보**(`documents/privacy.rs`): 02 §9.6 문장 전부(쿠키 배치·읽기, 웹 비콘·IP·기기 식별자, 파트너 사이트 링크, 맞춤 광고 해제,
   EEA·영국·스위스 동의 메시지, `meme_video_play` 이벤트). 개정일 갱신. `/contact`에 "정정 제보" 유형 안내.
8. **광고**: `config.rs` 플래그(`ADS_LOADER`, `ADS_SLOTS`, 슬롯 ID 2개) — 기존 `ADSENSE_AUTO_ADS_ENABLED`의 로더 역할을 `ADS_LOADER`로
   옮긴다. `document.rs`가 페이지 종류 화이트리스트(상세·주간 호·가이드·작품 허브·홈)일 때만 `data-ads` 출력. `ads.rs`:
   ```html
   <div class="ad-slot" data-ad-placement="detail-after-meaning" style="min-height:280px">
     <p class="ad-slot__label">광고</p>
     <ins class="adsbygoogle" style="display:block" data-ad-client="ca-pub-3004906966180197"
          data-ad-slot="{env}" data-ad-format="fluid|auto" data-full-width-responsive="true"></ins>
   </div>
   ```
   `ui/page.js`: 로더 주입은 현행처럼 `load` 뒤, 슬롯 `push`는 `IntersectionObserver`(rootMargin 200px). `site.css`: `.ad-slot` 배경
   `--surface-2`, 위아래 24px, 라벨 13px muted, 데스크톱 `min-height:250px`, `ins[data-ad-status="unfilled"]`이면 슬롯 접기.
   자동 광고 관련 코드(앵커·전면)는 넣지 않는다.
9. **PRODUCT.md·DESIGN.md**: 02 §3.4 표대로 Users·Purpose·Positioning·Design Principles, DESIGN §1 한 줄·시그니처·§9·§18(단일 열)·
   "광고 슬롯" 절 추가.

### 추가할 테스트

- `server/tests/renewal_trust_ads.rs`:
  - `byline_and_author_everywhere`: 상세·주간 호·가이드·작품 허브 HTML에 byline 링크 `/about#editor`, JSON-LD `author.name`이 같은 값.
  - `about_and_editorial_have_no_stale_claims`: "실시간 밈 사전", "누구나 무료로 쓰는 커뮤니티", "실시간 조회 데이터", "이 판정의 근거" 0,
    `#editor`·`#corrections` 존재.
  - `privacy_discloses_ad_identifiers`: "웹 비콘", "IP 주소", "partner-sites", "adssettings.google.com", "유럽"(또는 EEA) 포함.
  - `loader_only_on_whitelisted_pages`: `ADS_LOADER=on`에서 `/search`·`/explore`·`/slang`·`/timeline`·`/about`·`/privacy`·404·외국어 상세에
    `data-ads` 0, 상세·주간·가이드·작품·홈에 1.
  - `slots_off_by_default_and_capped`: `ADS_SLOTS=off`면 `ins.adsbygoogle` 0. `on`이면 상세 ≤ 2·주간 ≤ 2·가이드 ≤ 3·홈 ≤ 1·작품 ≤ 1,
    모든 슬롯에 라벨 "광고", `min-height`, 슬롯 앞뒤 200자 안에 "클릭", "후원", "눌러" 0.
  - `slot_never_adjacent_to_video_or_nav`: 상세 DOM에서 원본 장면 블록과 첫 슬롯 사이 `section` ≥ 1, `header`·`nav`·breadcrumb 바로 다음 형제가 슬롯이 아님.
- `e2e/renewal-ads.spec.ts`(`ADS_SLOTS=on` + 테스트용 가짜 클라이언트 — 실제 광고 요청은 막고 `ins` 크기만 본다, 375·1280):
  - 슬롯 위치가 02 §9.2 표와 같다, 가로 넘침 0.
  - 슬롯이 채워지지 않아도 CLS(`PerformanceObserver` layout-shift 합) < 0.1.
  - 영상 재생 버튼과 슬롯의 세로 거리 ≥ 1개 섹션 높이.

### 수용 기준

| ID | 기준 | 측정 |
|---|---|---|
| AC-L4-01 | 상세·주간 호·가이드·작품 허브 100%에 byline + `/about#editor`, JSON-LD `author` 일치, Rich Results 테스트 오류 0 | cargo test, 04 E-9 |
| AC-L4-02 | /about·/editorial 개정 완료, 금지 문장 0, 화면과 다른 서술 0 | cargo test, 04 C-4 |
| AC-L4-03 | 가이드 `Article` 날짜 = 문서 개정일, 정적 문서 lastmod = 개정일 | 04 E-5 |
| AC-L4-04 | 정정 기록 ≥ 1 실제 항목(리뉴얼 변경), 상세 정정 건수 링크 동작 | 04 C-4 |
| AC-L4-05 | 개인정보: 02 §9.6 문장 전부 → ADS-PRIV-01·02 Pass | 04 A절 |
| AC-L4-06 | 로더 화이트리스트·슬롯 기본 꺼짐·상한·라벨·금지 문구 테스트 통과 | cargo test |
| AC-L4-07 | 슬롯 켠 스테이징에서 모바일 CLS p75 < 0.1, LCP 악화 < 10%, 영상·내비와 떨어짐 | 04 P·A절 |
| AC-L4-08 | PRODUCT.md·DESIGN.md가 새 정체성과 일치 | 04 C-4 |
| AC-L4-09 | `node scripts/audit-adsense-readiness.mjs`(기존) 통과 — ads.txt·메타 ID 일치 | 04 A절 |

### 운영 DB 쓰기

없음. 운영 env 변경(`ADS_LOADER=on`은 단계 3, `ADS_SLOTS=on`은 승인 뒤)은 L4가 VM `.env`를 바꾸고
`MEMECATCH_SERVER_IMAGE=<실행 중 이미지> docker compose -p memecatch up -d --no-deps app`으로 재시작한다. 되돌리기는 같은 방법으로 끔.

---

## 4. 의존과 머지 순서

```
L2-0 ─┐
L3-0 ─┼─▶ (병렬) L1 · L2(코드) · L3(외국어 홈만 먼저) · L4(JSON-LD·편집자·플래그)
L4-0 ─┘
            │
단계 1 배포: L1 + L2 코드 + L3 외국어 홈 ── 04 S·E 1차
            │
단계 2: L2 데이터(dry-run → merge/sensitive → 리허설 → 백업 → B5,B3,B4,B1,B2 → 확인 → applied.json)
            │
단계 3 배포: L3 나머지(홈·주간 1호·작품·허브·내비·닫기) + L4(소개·편집 원칙·정정 기록·개인정보·가이드·로더 on) ── 04 전체
            │
단계 4: 주간 2호(L3) → 소유자 재심사 요청 → 승인 → L4 `ADS_SLOTS=on` → 04 A절 광고 검사
```

L1의 "실린 주간 호" 링크와 작품 정보 블록은 L3의 데이터가 생긴 뒤에야 화면에 나온다(빈 데이터면 블록 없음 — 먼저 머지해도 안전).

## 5. 남은 문제 1~8 대응표

| 문제 | 레인 | 수용 기준 |
|---|---|---|
| 1 얇은 분량(고유 텍스트·유래 짧음, 공개 81%가 250 미만) | L2, L1 | AC-L2-01·02·10, AC-L1-01·03 |
| 2 유사·중복(사이트맵 유사 그룹 49, 챌린지 17%) | L2, L1, L3 | AC-L2-03, AC-L1-06·07, AC-L3-02 |
| 3 글자 카드 대표(사이트맵 57) | L2, L1, L3 | AC-L2-01, AC-L1-04, AC-L3-04 |
| 4 dateModified 몰림(상위 4일 93.2%, 117 역전) | L1, L2, L4 | AC-L1-05, AC-L2-07, AC-L4-03 |
| 5 사용자 관심(커뮤니티 22/23 무반응, 순위·주간 자동) | L3, L1 | AC-L3-01·03·08·09, AC-L1-09(재생 이벤트로 측정) |
| 6 허브 자동·미완 | L3 | AC-L3-01·03·05·07·09·10 |
| 7 외국어(홈 404 16, 번역 미달 29, 미완 문구) | L3, L1, L2 | AC-L3-06, AC-L1-08, AC-L2-06 |
| 8 E-E-A-T | L4, L1 | AC-L4-01·02·04·05·08, AC-L1-05 |

## 6. T1 Fail 14개 → 레인

| T1 Fail | 레인 · 기준 |
|---|---|
| ADS-ELIG-03 | 아래 전부 |
| ADS-SITE-01 | 단계 4(소유자 재심사) |
| ADS-CONTENT-01 | L2 AC-L2-01·10, L1 AC-L1-01·03, L3 AC-L3-03 |
| ADS-CONTENT-02 | L2 AC-L2-03, L1 AC-L1-06 |
| ADS-CONTENT-03 | L3 AC-L3-04·07·10, L1 AC-L1-03 |
| ADS-CONTENT-04 | L3 AC-L3-01·05 |
| ADS-CONTENT-08 | L2 AC-L2-03 |
| ADS-UX-01 · ADS-UX-02 · ADS-UX-03 | L3 AC-L3-06·09, L2 e2e 링크 검사 |
| ADS-CRAWL-01 | L3 AC-L3-06, L2 AC-L2-02 |
| ADS-PUB-05 | L2 AC-L2-01(출처 2곳), L4 AC-L4-01·02 |
| ADS-PRIV-01 · ADS-PRIV-02 | L4 AC-L4-05 |
