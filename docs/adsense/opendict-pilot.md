# 우리말샘 사전 뜻 인용 시범

2026년 12월 1일 감사 CSV에서 `sitemap_included=true`, `locale=ko`, `status=approved`인 상세 30개를 골랐다. 매핑표 각 행에 밈 ID, 짧은 ID, 슬러그, 찾을 표현, 뜻풀이 확인 패턴을 적었다. 검색어가 제목의 구성어인 경우 화면에 해당 표제어를 표시한다. [시범 매핑표](../../scripts/opendict-pilot.tsv)

## 인증키 발급과 SQL 생성

1. 소유자가 우리말샘에 가입하고 로그인한 뒤 **개발 지원(Open API) → 오픈 API 사용 신청**에서 인증키를 발급받는다. [회원 가입](https://opendict.korean.go.kr/sign/joinMemberShip) · [오픈 API 사용 신청](https://opendict.korean.go.kr/service/openApiRegister) · [API 안내](https://opendict.korean.go.kr/service/openApiInfo)
2. 승인받은 키를 로컬 실행 환경의 `OPENDICT_API_KEY`로 주입한다. 이 키는 SQL 생성 프로세스에서만 사용한다.
3. 저장소 루트에서 아래 명령을 실행한다. 표제어 일치 검색을 30개만 수행하고, 전체 검색 결과에서 문맥에 맞는 후보가 한 개일 때 그 뜻을 초안에 담는다. 검색 결과가 없거나 여러 개라 판단할 수 없으면 stderr에 보류 사유를 남긴다.

```sh
node scripts/opendict-pilot-to-sql.mjs > /tmp/memecatch-opendict-pilot.sql
```

출력된 SQL과 원문 링크를 밈 문맥에 맞춰 대조한다. 캐시 마이그레이션을 적용한 로컬 DB에서 검토한 SQL을 사용한다. 로컬 서버의 `MEME_OPENDICT_CITATIONS_ENABLED=true`를 설정하고 재시작하면 승인된 한국어 밈 상세에서 인용을 볼 수 있다. 플래그 기본값은 `false`다. [인용 캐시 마이그레이션](../../db/migrations/20261201143000_opendict_citations.sql)

인용은 뜻풀이 원문, 국립국어원 우리말샘 표시, 원문 링크와 CC BY-SA 2.0 KR 링크를 함께 표시한다. 용례는 제외한다. 인용 캐시는 콘텐츠 충실도 점수와 산문 길이 집계에서 제외한다. [우리말샘 저작권 정책](https://kdict.korean.go.kr/info/copyright) · [CC BY-SA 2.0 KR](https://creativecommons.org/licenses/by-sa/2.0/kr/)

## 로컬 검증

```sh
node --test scripts/opendict-pilot-to-sql.test.mjs
cd server
export DATABASE_URL="$(scripts/test-db.sh up)"
cargo test --test pages meme_db_dictionary_quote_renders_without_adding_content_depth
scripts/test-db.sh down
```

수집기 테스트는 합성 응답으로 파싱, 키 미설정 동작, 요청 간격, 재시도와 SQL 생성을 확인한다. 상세 페이지 테스트는 임시 DB의 합성 인용으로 켜짐, 꺼짐, 빈 캐시, 색인 조건을 확인한다. [합성 응답](../../scripts/fixtures/opendict-search.synthetic.json)
