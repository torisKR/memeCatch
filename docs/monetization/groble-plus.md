# MemeCatch Plus (Groble 정기결제)

2026-12-17부터의 유료 구독. 2026-11-15에 종료한 이전 Plus(`memecatch-plus.md`, Unifi·Fairy·Latpeed)와
코드·테이블을 공유하지 않는다. 기본 기능(사전·검색·커뮤니티)은 계속 무료다.

## 상품

| 항목 | 값 |
| --- | --- |
| 혜택 | 광고 없는 화면, 워터마크 없는 기본/HD 밈 카드 내보내기, 시간당 60회 시도(무료는 기본 화질 30회) |
| 결제 | Groble 결제창, 서비스형 정기결제 1개월 주기 |
| 가격 | VM `.env`의 `GROBLE_PLUS_PRICE_KRW` — Groble에 등록한 금액과 같아야 한다(판매자 약관 제8조) |
| 진입 페이지 | `https://catchmeme.com/plus` (누구나 열람) |
| 진입 경로 | 헤더 메뉴·계정 메뉴, 내 계정(`/my`), 밈 카드 저장 패널의 Plus 혜택 안내(다국어), 푸터, 이용약관 |
| 비교 화면 | `/plus`의 "무엇이 달라지나요": 무료↔Plus 스위치로 광고 자리, 카드 워터마크, 내보내기 한도와 HD 선택을 보여 준다. 화면별 광고 자리 수는 `server/src/pages/plus/compare.rs`의 `SCREENS`에 적혀 있으므로 `pages/ads.rs`의 배치를 바꾸면 함께 고친다. `ADS_SLOTS`가 꺼져 있으면 "지금은 무료 화면에도 광고가 없다"는 안내가 함께 나온다 |
| 결제 후 이동 | `https://catchmeme.com/plus?paid=1` — 권한이 아직 없으면 `/api/plus/status`를 3초마다 확인해 화면을 바꾼다. 2분이 지나도 없으면 "아직 확인되지 않았어요"와 결제하지 않은 사람이 돌아갈 링크(`/plus`)를 보여 준다 |
| 로그인 경유 | 로그아웃 상태의 "로그인하고 구독하기"는 `/login?next=/api/plus/checkout`: 로그인하면 `/plus`를 다시 거치지 않고 결제창으로 이어진다. 이메일로 새로 가입하면 가려던 곳을 그 브라우저에 하루 동안 기억해 두고(`memecatch:signup-next`), 인증 메일의 링크가 돌아오는 `/login?verified=1`에서 되살린다 |
| 결제 후 복귀 | 밈 카드 저장 패널의 Plus 링크로 들어왔으면 그 밈 주소를 하루 동안 기억해 두고(`memecatch:plus-from`), 결제 확인 화면의 버튼이 그 밈으로 돌아간다. 없으면 "밈 보러 가기"(`/explore`) |
| 내 계정 | `/my`의 Plus 카드가 구독 상태(이용 중·해지 예정·결제 확인 필요)와 날짜를 보여 준다 |

## 흐름

1. `/plus`의 구독하기(패널과 비교 구역 아래, 두 곳) → `GET /api/plus/checkout`(로그인 필요, 없으면 로그인을 거쳐 다시 여기로) → `GROBLE_PLUS_PAYMENT_URL?ref=v1.<회원 id>.<nonce>.<태그>`로 303.
   태그는 서버 비밀값으로 만든 HMAC이라, 주소의 ref를 바꿔도 다른 계정에 권한을 줄 수 없다.
2. Groble이 `POST /api/webhooks/groble`로 이벤트를 보낸다. 서버는 원본 바이트의 HMAC-SHA256 서명과 ±5분을 확인하고,
   `X-Groble-Idempotency-Key`와 본문의 이벤트 `id`(서명 범위 안)로 한 번만 처리하며, `content.id`가 `GROBLE_PLUS_PRODUCT_ID`인 이벤트만 저장한다
   (같은 스토어의 다른 상품 이벤트는 200 `ignored`).
3. 권한은 `groble_subscriptions`에서만 읽는다: `status <> 'terminated' and access_until > now()`.

| 이벤트 | 처리 |
| --- | --- |
| `subscription_payment.completed` | `active`, `access_until` = 다음 결제일 + 10일(재시도 2일 + 유예 7일 + 여유) |
| `subscription_payment.failed` | `past_due`(권한 유지) |
| `subscription.cancel_requested` | `cancel_requested`(권한 유지) |
| `subscription.terminated` | `terminated`, 즉시 종료 |
| 그 밖(회차 환불 등) | 기록만. 회차 환불은 Groble 기준으로 해지가 아니다 |

순서가 뒤바뀌어도 `occurredAt`이 더 이른 이벤트는 반영하지 않는다(응답 `stale`). 결제보다 먼저 도착한 해지 요청·결제 실패는
저장하지 않고 500으로 답해 Groble이 다시 보내게 한다. ref의 태그는 `BETTER_AUTH_SECRET`으로 만들지만, 이 값을 교체해도
이미 시작된 구독의 갱신·해지는 `groble_subscriptions`에 남은 ref로 회원을 찾는다(교체 전에 발급돼 아직 결제하지 않은 ref만 미연결이 된다).

결제창에서 돌아온 것(`?paid=1`)이나 `mc_plus` 쿠키는 권한 근거가 아니다. 각 화면은 기존 `get-session` 응답의 `X-MemeCatch-Plan`을 기다린다. 일반(`free`)은 혜택 비교와 카드 출처 표시를 안내하고, Plus(`plus`)는 아바타 배지와 구독 관리, 워터마크 없이 저장된다는 안내를 보여 준다. 해지 예정도 이용 기한까지 Plus다.
조회에 실패하면 등급을 단정하지 않고 광고 로드에만 쿠키를 참고한다. PNG는 다운로드 시 서버가 권한을 다시 확인한다. `reserve_meme_export_for_quality(boolean)`는 로그인한 계정의 실제 이용 기한을 같은 예약 트랜잭션에서 확인한다. 무료는 시간당 30회, Plus는 기본/HD 합쳐 시간당 60회 시도다. 기존처럼 실패한 문서 조회·렌더도 예약된 시도로 센다. 무료 또는 권한 확인 불가 계정의 HD 요청은 예약하지 않는다. 권한 확인 실패 시 기본 화질에는 워터마크를 유지하고 무료 한도를 적용한다. 단, DB 전체가 응답하지 않으면 내보내기는 일시 실패한다.

HD는 고정 크기(카드 1600×840, 스토리 1440×2560)로 벡터를 직접 그린다. 작업량을 제한하려고 기존 공유 렌더 허가 두 개를 모두 사용하고, 바쁜 경우 큐에 HD를 추가하지 않는다. 사용자가 연결을 끊어도 이미 시작한 렌더가 끝날 때까지 허가를 유지한다.

**배포 전 DB:** `20270102090000_meme_export_entitlement.sql`의 새 예약 함수만 추가한다. 이전 인자 없는 함수·테이블·구독/결제 데이터는 유지하므로 이전 서버도 30회 기본 예약을 계속할 수 있다. 실제 DB에 적용하기 전에는 배포하지 않으며 기존 운영자 마이그레이션 승인을 그대로 사용한다. 롤백은 먼저 이전 서버로 되돌린 뒤, 필요하면 새 함수만 제거한다(이미 예약된 시도 및 결제 기록은 보존).
웹훅 payload에서 구매자 이름·이메일·전화번호는 저장하지 않는다.

## 설정 (VM `/opt/memecatch/.env`)

`GROBLE_WEBHOOK_SECRET`, `GROBLE_PLUS_PRODUCT_ID`, `GROBLE_PLUS_PAYMENT_URL`, `GROBLE_PLUS_PRICE_KRW`.
넷이 모두 있어야 `/plus`에 구독 버튼이 나온다. 비밀값이 없으면 웹훅은 503(Groble이 재시도)이다.
신규 판매를 멈추려면 `GROBLE_PLUS_PAYMENT_URL`만 비우고 앱을 재생성한다. 웹훅은 계속 받아 기존 구독의 갱신·해지를 반영한다.

`GROBLE_PLUS_PRODUCT_ID`는 상품 관리에 보이는 ID(`pceY39`), `GROBLE_PLUS_PAYMENT_URL`은 `https://www.groble.im/payment/<상품 ID>`다.
`.env`만 바꾼 뒤에는 실행 중인 이미지 그대로 앱을 재생성한다:
`RELEASE_SHA=<배포 sha> MEMECATCH_SERVER_IMAGE=<실행 중 이미지> docker compose -p memecatch -f docker-compose.yml -f docker-compose.own-caddy.yml up -d --no-deps app`.

Groble 쪽(2026-12-18 설정): 내 스토어 > 연동의 웹훅 엔드포인트는 스토어당 하나뿐이다(추가는 없고 수정만 된다).
그 하나가 `https://catchmeme.com/api/webhooks/groble`이고, 정기결제 이벤트 5종(`subscription_payment.*`, `subscription.*`)만 켜 두었다.
일반결제 3종은 꺼 두어 같은 스토어의 다른 상품 구매 정보가 이 서버로 오지 않는다. 다른 정기결제 상품의 이벤트는 오지만 200 `ignored`로 버린다.

- 시크릿 키는 콘솔에서 다시 볼 수 없고 재발급만 된다. 재발급한 키는 발급 직후 한 번만 보이고, 24시간 동안은 다시 재발급할 수 없다.
  그 24시간은 이전 키 서명도 함께 유효하므로 무중단으로 바꿀 수 있다.
- 연동 화면의 테스트 발송은 상품 ID가 달라 `200 ignored`가 정상이다. 서명이 틀리면 401, 비밀값이 없으면 503이다.
- 버린(`ignored`) 이벤트는 저장하지 않지만 로그에는 남는다(이벤트 종류와 상품 ID). 서명 거부·형식 오류·처리 결과도 로그에 남는다: VM에서 `docker logs memecatch-app-1 | grep -i groble`. 결제했는데 권한이 붙지 않으면 이 로그의 `product_id`가 `GROBLE_PLUS_PRODUCT_ID`와 같은지 먼저 본다. 그로블 콘솔에는 발송 내역 화면이 없다.

## 운영

- 미연결 결제: `select * from groble_webhook_events where user_id is null order by received_at desc` — ref 없이 결제창에 직접 들어온 결제다.
  Groble 판매 관리의 주문자와 대조해 환불하거나, 해당 회원으로 `groble_subscriptions` 행을 직접 넣는다.
- Groble Pro 멤버십이 만료되면 정기결제 상품이 판매 종료되고 기존 구독도 다음 회차부터 끊긴다(판매자 약관 제11조).
- 환불은 Groble 판매 관리에서 처리한다. 권한을 즉시 끊으려면 같은 화면에서 해당 정기결제를 해지한다(`subscription.terminated`).
- 시험: `server/tests/groble_plus.rs`, `server/tests/meme_export.rs`, 공유 렌더 시험은 `server/src/og/mod.rs`, DB 장애는 기존 격리된 `scripts/postgres/db-missing-functions.test.sh` 컨테이너에서만 확인한다.
