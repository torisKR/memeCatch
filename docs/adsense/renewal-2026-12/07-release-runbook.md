# 07 — 리뉴얼 운영 적용 런북 (2026-12)

코디네이터가 이 순서대로 실행한다. 모든 명령은 **로컬 저장소 루트**(운영에 배포된 main과 같은 커밋)의 Bash에서 복사해 실행한다. VM 작업은 `ssh oci-tailscale`로 원격 실행한다. 비밀값은 VM 안에서만 읽고 화면이나 파일에 출력하지 않는다.

- 단계마다 **기대 결과**를 확인한다. **멈출 조건**에 해당하면 다음 단계로 가지 않는다. 이미 바꾼 것이 있으면 7절 되돌리기로 간다.
- DB를 바꾸는 단계는 2, 3-5, 4뿐이다. 각 단계는 자체 트랜잭션이며 실패하면 그 단계 전체가 취소된다.
- 근거 문서
  - 공개 규칙: 02-plan §4.2(G·V·S)
  - 배치 생성기·래퍼: `scripts/renewal/build-batches.mjs`, `scripts/renewal/run-batch.mjs`
  - 배치 절차 요약: [l2-operation-sequence.md](l2-operation-sequence.md)
  - 영상·본문 감사: [qa/video-content-audit.md](qa/video-content-audit.md)
  - 대안 영상 재검사: `data/editorial/2026-12-renewal/video-alternatives/check.md`
- 운영 구성: 체크아웃 `/opt/memecatch`, Compose 프로젝트 `memecatch`(`memecatch-app-1`, `memecatch-postgres-1`), 앱 원본 `127.0.0.1:12730`(shared proxy). 응답 헤더 `X-MemeCatch-Release-Sha`(docs/oci-setup.md).

## 예상 수치 (2026-12-01 감사 기준, 운영 변화만큼 달라질 수 있음)

| 항목 | 값 | 근거 |
|---|---:|---|
| 대안 영상 적용 행 | 41 (42건 중 이미 붙은 1건 건너뜀) | video-content-audit.md 리허설 |
| B1 영상 없음 | 약 1,777 | QA 스냅숏 1,648 + 영상 감사로 영상을 잃는 129(대안 적용 뒤) |
| B2 설명·출처 미달 | 약 1,486 | L2 dry-run |
| B3 사건 기록 | 약 8 | L2 dry-run |
| B4 제한·민감 | 약 27 | L2 26 + `d4wb5ew8` |
| B5 통합 | 약 47 | L2 46 + `umbkdcjs → bbncxqzh` |
| 적용 뒤 keep(G·V·S) | 약 372 | video-content-audit.md, 자체 제작 4건(H) 별도 |
| 본문 수정 | 밈 102행 + 출처 1행 | content-fixes/apply.sql |

**B1 상한 1,800**(`build-batches.mjs`): 예상값 1,777에 대한 여유가 23건이다. 대안을 먼저 넣지 않으면 1,819가 되어 상한을 넘으므로 생성기가 멈춘다(2단계를 건너뛸 수 없게 막는 장치). 상한을 넘으면 값을 올리지 말고 원인부터 확인한다(3-2 멈출 조건).

## 공통 준비 (한 번)

필요한 것: `ssh oci-tailscale` 접속, `node` 22, `jq`, `gh`, 저장소 `npx pnpm@10 install --frozen-lockfile`.

```bash
set -euo pipefail
umask 077
git fetch origin
git checkout --detach origin/main
export RUN_TS="$(date -u +%Y%m%dT%H%M%SZ)"
export STAGE="$HOME/memecatch-renewal-runs/$RUN_TS"
export VM_BACKUP="backups/renewal-2026-12/$RUN_TS"   # VM의 $HOME 아래
mkdir -p "$STAGE"
cat > "$STAGE/session.sh" <<'SH'
# 새 셸에서 이어서 할 때: RUN_TS·STAGE·VM_BACKUP을 export한 뒤 source "$STAGE/session.sh"
pg() {  # 운영 psql. stdin으로 SQL을 받는다.
  ssh -o BatchMode=yes oci-tailscale docker exec -i memecatch-postgres-1 \
    psql -X -U postgres -d memecatch -v ON_ERROR_STOP=1 "$@"
}
ops() {  # 운영 앱 원본 호출. CRON_SECRET은 VM 안에서만 헤더로 넘긴다(출력 없음).
  ssh -o BatchMode=yes oci-tailscale bash -s -- "$1" "$2" <<'REMOTE'
set -euo pipefail
docker exec memecatch-app-1 sh -c 'test -n "$CRON_SECRET" && printf "Authorization: Bearer %s\n" "$CRON_SECRET"' |
  curl -fsS --max-time 300 -H @- -X "$1" "http://127.0.0.1:12730$2"
REMOTE
}
origin() {  # 원본의 상태와 이동 주소 (CDN을 거치지 않음)
  ssh -o BatchMode=yes oci-tailscale curl -sS -o /dev/null -w '%{http_code} %{redirect_url}\n' "http://127.0.0.1:12730$1"
}
origin_body() { ssh -o BatchMode=yes oci-tailscale curl -fsS "http://127.0.0.1:12730$1"; }
SH
source "$STAGE/session.sh"
ssh -o BatchMode=yes oci-tailscale "umask 077; mkdir -p ~/$VM_BACKUP && echo ok"
```

기대 결과: `ok`. 멈출 조건: ssh 실패.

## 0) 배포 전·후 확인

배포 전(main 머지와 CI는 GitHub에서 처리):

```bash
before_sha="$(curl -sI https://catchmeme.com | tr -d '\r' | awk 'tolower($1)=="x-memecatch-release-sha:"{print $2}')"
echo "running: $before_sha  main: $(git rev-parse HEAD)"
git diff --stat "$before_sha" HEAD -- db/migrations | tail -1        # 출력 없음이어야 한다
gh run list --branch main --limit 3 --json headSha,conclusion,name | jq -r '.[] | "\(.headSha[0:9]) \(.conclusion) \(.name)"'
```

자동 배포가 끝난 뒤:

```bash
after_sha="$(curl -sI https://catchmeme.com | tr -d '\r' | awk 'tolower($1)=="x-memecatch-release-sha:"{print $2}')"
test "$after_sha" = "$(git rev-parse HEAD)" && echo "release matches"
local_hash="$(shasum -a 256 data/editorial/2026-12-renewal/video-audit.json | cut -d' ' -f1)"
remote_hash="$(ops GET /api/ops/content-audit | jq -r .video_audit_sha256)"
test "$local_hash" = "$remote_hash" && echo "video audit matches"
```

기대 결과: `db/migrations` 차이 없음, main CI `success`, `release matches`, `video audit matches`.
멈출 조건: 마이그레이션 차이가 있음(배포 게이트가 별도로 필요함), CI 실패, 릴리스 SHA 불일치, 영상 감사 해시 불일치(배치 생성기도 거부한다).

## 0-2) 검색 등록 키 (IndexNow·Daum) — 배포 뒤, 데이터 작업 전

근거: renewal-seo(T11) 보고. 키와 PIN은 VM `.env`에만 두고 화면·로그·커밋에 남기지 않는다.

1. Daum: [다음 웹마스터도구](https://webmaster.daum.net/)의 **PIN코드 발급받기**에 `https://catchmeme.com`을 넣고 PIN을 설정한다. 발급 화면의 URL 인증 문자열에서 `#DaumWebMasterTool:` 뒤 전체가 PIN 값이다.
2. VM `.env`에 두 값을 넣는다(있으면 그 줄을 바꾼다). IndexNow 키는 VM에서 만든다. PIN은 아래 명령을 실행하면 묻는다(입력이 화면에 나오지 않음).

```bash
ssh -t oci-tailscale 'set -eu; f=/opt/memecatch/.env; cp "$f" "$f.bak-renewal"
  grep -q "^INDEXNOW_KEY=" "$f" || echo "INDEXNOW_KEY=$(openssl rand -hex 16)" >> "$f"
  printf "DAUM PIN: "; stty -echo; read -r pin; stty echo; echo
  grep -v "^DAUM_WEBMASTER_PIN=" "$f" > "$f.tmp" && printf "DAUM_WEBMASTER_PIN=%s\n" "$pin" >> "$f.tmp" && cat "$f.tmp" > "$f" && rm "$f.tmp"
  grep -c "^INDEXNOW_KEY=\|^DAUM_WEBMASTER_PIN=" "$f"'
```

기대 결과: 마지막 줄 `2`.

3. 앱을 `.env`와 함께 다시 만든다. 환경 변수는 `restart`로는 반영되지 않는다. **실행 중 이미지를 그대로** 넘긴다(넘기지 않으면 compose 기본값 `memecatch-server:local`로 바뀔 수 있다). 파일 목록은 배포 스크립트와 같다(shared proxy 모드).

```bash
ssh -o BatchMode=yes oci-tailscale 'cd /opt/memecatch && grep -q "^MEMECATCH_CADDY=own" .env && echo "own caddy: use -f docker-compose.own-caddy.yml" && exit 1
  MEMECATCH_SERVER_IMAGE="$(docker inspect memecatch-app-1 --format "{{.Config.Image}}")" \
    docker compose -p memecatch -f docker-compose.yml -f docker-compose.shared-proxy.yml up -d --no-deps --force-recreate app'
for i in $(seq 1 30); do s="$(ssh -o BatchMode=yes oci-tailscale docker inspect -f '{{.State.Health.Status}}' memecatch-app-1)"; [ "$s" = healthy ] && break; sleep 5; done; echo "app: $s"
origin_body /robots.txt | grep -c 'DaumWebMasterTool'
ssh -o BatchMode=yes oci-tailscale 'k="$(grep "^INDEXNOW_KEY=" /opt/memecatch/.env | cut -d= -f2-)"; curl -s -o /dev/null -w "%{http_code}\n" "http://127.0.0.1:12730/$k.txt"'
```

기대 결과:
- `app: healthy`
- robots.txt의 Daum 줄 `1`
- 키 파일 `200`

이어서 다음 웹마스터도구에서 사이트 인증을 누른다.
멈출 조건:
- own caddy 모드라는 메시지가 나온다. 파일 목록을 `-f docker-compose.yml -f docker-compose.own-caddy.yml`로 바꾼다.
- healthy가 되지 않는다. `.env.bak-renewal`로 되돌리고 같은 명령으로 다시 만든다.
- 키 파일이 404다.

## 1) 운영 백업

```bash
cat > "$STAGE/protected.sql" <<'SQL'
begin read only;
select 'house_original', count(*), md5(string_agg(row_to_json(m)::text, '' order by id))
  from public.memes m where origin_kind = 'house_original';
commit;
SQL
pg -qAt -f - < "$STAGE/protected.sql" > "$STAGE/protected-before.txt"
cat "$STAGE/protected-before.txt"
origin_body /sitemap.xml > "$STAGE/sitemap-before.xml"     # 6-2의 IndexNow 차집합에 쓴다

ssh -o BatchMode=yes oci-tailscale bash -s -- "$VM_BACKUP" <<'REMOTE'
set -euo pipefail
umask 077
cd "$HOME/$1"
docker exec memecatch-postgres-1 pg_dump -U postgres -d memecatch -Fc --data-only \
  -t public.memes -t public.meme_sources -t public.meme_contents -t public.meme_translations \
  -t public.meme_public_change_events -t private.meme_semantic_embeddings > tables.dump
sha256sum tables.dump > SHA256SUMS
sha256sum -c SHA256SUMS
ls -l tables.dump
REMOTE
```

기대 결과: `tables.dump: OK`, 크기 0이 아님. 멈출 조건: pg_dump 또는 체크섬 실패.
이 덤프는 표 단위 복구용이다. 전체 복구는 기존 R2 야간 백업과 `deploy/backup/restore.sh`(빈 DB 대상)를 쓴다.

## 2) 대안 영상 42건 — B1 배치 생성 전에

```bash
node scripts/check-preview-candidates.mjs data/editorial/2026-12-renewal/video-alternatives/candidates.json | tail -1
```

기대 결과: 끝 줄 `{"memes":42,"none":0,"candidates":42,"failed":0}`, 종료 코드 0.
멈출 조건: `FAIL` 줄이 있음. check.md 1절대로 그 영상을 `apply.sql`과 `rollback.sql`의 값 목록에서 빼고 다시 검사한 뒤 진행한다.

```bash
pg -f - < data/editorial/2026-12-renewal/video-alternatives/apply.sql > "$STAGE/alt-inserted.csv"
echo "inserted: $(tail -n +2 "$STAGE/alt-inserted.csv" | wc -l | tr -d ' ')"
scp "$STAGE/alt-inserted.csv" "oci-tailscale:$VM_BACKUP/alt-inserted.csv"
```

기대 결과: `inserted: 41`. 이미 붙은 1건은 건너뛴다. NOTICE에 이미 공개가 아닌 밈이 나오면 기록한다.
멈출 조건: 오류로 트랜잭션이 취소됨(넣은 행 0). 0이 아니고 41과 다르면 NOTICE와 CSV를 확인한 뒤 판단한다(42 초과는 스크립트가 거부한다).

## 3) 감사 → 배치 생성 → 대상 백업 → 적용 (B5 → B3 → B4 → B1 → B2)

3-1. 감사(대안이 반영된 상태)

```bash
ops GET /api/ops/content-audit > "$STAGE/audit.json"
jq -r '[.memes[].action] | group_by(.) | map("\(.[0]) \(length)") | .[]' "$STAGE/audit.json"
```

3-2. 계획(새 실행 폴더, manifest에 감사·병합 결정·영상 감사·SQL 해시 기록)

```bash
node scripts/renewal/build-batches.mjs "$STAGE/audit.json" --out "$STAGE/run" > "$STAGE/plan.json"
jq '{counts, projectedPublic, projectedPublishable}' "$STAGE/plan.json"
```

기대 결과: 위 예상 수치와 비슷한 counts(B1 약 1,777), `projectedPublishable` 약 372.
멈출 조건:
- 생성기가 `Batch caps exceeded`로 종료 코드 1을 낸다. 상한을 올리지 말고 `alt-inserted.csv`의 행 수와 운영 변화를 확인한다.
- `Audit was taken with a different video-audit.json`이 나온다. 0단계의 해시를 다시 맞춘다.
- B1이 1,700 미만이거나 B2·B4·B5가 예상과 크게 다르다. 감사 원인을 확인한다.

3-3. 대상 백업과 준비(롤백 SQL 생성)

```bash
pg -qAt -f - < "$STAGE/run/backup.sql" > "$STAGE/run/targets-backup.jsonl"
expected="$(jq '[.counts[]] | add' "$STAGE/plan.json")"
test "$(wc -l < "$STAGE/run/targets-backup.jsonl" | tr -d ' ')" -eq "$expected" && echo "targets backed up: $expected"
node scripts/renewal/build-batches.mjs --prepare "$STAGE/run" --backup "$STAGE/run/targets-backup.jsonl" > "$STAGE/prepare.json"
scp -r "$STAGE/run" "oci-tailscale:$VM_BACKUP/run"
```

기대 결과: `targets backed up: <합계>`. `$STAGE/run/prepared/`에 `B*.apply.sql`·`B*.rollback.sql`·`manifest.json`이 생긴다.
멈출 조건: 행 수가 다름, `Backup mismatch`(감사와 백업 사이 운영이 바뀜). 이때는 3-1부터 새 실행 폴더로 다시 한다.

3-4. (선택) 리허설: 운영 덤프를 로컬 폐기용 DB에 복원해 같은 래퍼로 돌려 본다. L2·T10에서 같은 SQL 형식으로 리허설을 마쳤으므로 필수는 아니다.

3-5. 적용(래퍼가 매번 해시와 순서를 확인하고 실제 변경 행을 영수증으로 남긴다)

```bash
for b in B5 B3 B4 B1 B2; do
  node scripts/renewal/run-batch.mjs "$STAGE/run" "$b" apply -- \
    ssh -o BatchMode=yes oci-tailscale docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch
done
scp "$STAGE/run/prepared/"B*.applied.* "oci-tailscale:$VM_BACKUP/run/prepared/"
```

기대 결과: `B5: N changed rows`부터 `B2: N changed rows`까지 다섯 줄. N은 plan의 counts와 같거나, 그 사이 새 영상이 붙은 B1 행만큼 적다.
멈출 조건:
- 래퍼 오류(`psql did not confirm commit`, `Checksum mismatch`)가 난다. 남은 배치를 실행하지 않는다.
- `*.pending` 또는 `operation.lock`이 남았다. DB와 실행 로그로 커밋 여부를 확인할 때까지 그 실행을 멈춘다.

## 4) 본문·분류 수정 (backup 먼저)

```bash
pg -f - < data/editorial/2026-12-renewal/content-fixes/backup.sql > "$STAGE/content-fixes-backup.jsonl"
echo "backup rows: $(wc -l < "$STAGE/content-fixes-backup.jsonl" | tr -d ' ')"
scp "$STAGE/content-fixes-backup.jsonl" "oci-tailscale:$VM_BACKUP/content-fixes-backup.jsonl"
pg -f - < data/editorial/2026-12-renewal/content-fixes/apply.sql
```

기대 결과: backup은 memes 102행과 `988c3sj5`의 기존 출처 3행, 합계 105줄. apply는 오류 없이 끝난다(내부에서 102행·출처 1행을 확인). 출처가 이미 있으면 NOTICE와 함께 건너뛴다.
멈출 조건:
- `expected 1 row, got 0` 같은 예외가 난다. 운영 값이 감사 이후 바뀐 것이다. 전체가 취소되므로 원인 행을 확인한다.
- `content fixes touch an active SEO holdout`이 난다. 해당 캠페인을 먼저 정리한다.

부수 효과(의도됨):
- 텍스트를 바꾼 밈의 번역은 `stale`이 된다. `reviewed` 번역이 있는 대상은 `by5gkxee` 하나다.
- 임베딩이 무효화된다.
- `meme_public_change_events`에 행이 쌓인다.
- 같은 apply를 다시 실행하면 전체가 취소된다(한 번만 실행).

## 5) 캐시 무효화 (앱 재시작)

저장소 절차(l2-operation-sequence.md 6)대로 앱 컨테이너만 재시작한다. 실행 중 이미지와 설정을 그대로 쓰며 프로세스 캐시(디렉터리·사이트맵·홈·허브·작품 공개 여부)가 비워진다.

```bash
ssh -o BatchMode=yes oci-tailscale 'cd /opt/memecatch && docker compose -p memecatch restart app'
for i in $(seq 1 30); do
  s="$(ssh -o BatchMode=yes oci-tailscale docker inspect -f '{{.State.Health.Status}}' memecatch-app-1)"
  [ "$s" = healthy ] && break; sleep 5
done; echo "app: $s"
```

기대 결과: `app: healthy`(수 초 동안 응답이 끊김). 멈출 조건: 2분 안에 healthy가 되지 않음. `docker logs --tail 100 memecatch-app-1`로 원인을 본다.

`MEMECATCH_SERVER_IMAGE=<실행 중 이미지> docker compose -p memecatch up -d --no-deps app`은 이 단계에 쓰지 않는다. 이 명령은 설정이 달라졌을 때만 컨테이너를 새로 만들고 배포 스크립트의 `-f` 파일 목록이 필요하므로 캐시를 비우는 용도가 아니다(scripts/deploy-oci.sh). 재시작 없이 비우려면 `ops POST /api/cron/source-refresh`(목록·사이트맵 캐시)도 쓸 수 있다.

CDN에 이전 응답이 남아 있으면 `/sitemap.xml`, `/memes`, `/`, `/works`를 퍼지한다(Cloudflare 대시보드). 6단계의 원본 확인은 CDN과 무관하다.

## 6) 확인

```bash
ops GET /api/ops/content-audit > "$STAGE/audit-after.json"
jq -e 'all(.memes[]; .action == "keep" or .action == "H")' "$STAGE/audit-after.json" && echo "all keep/H"
keep="$(jq '[.memes[] | select(.action == "keep")] | length' "$STAGE/audit-after.json")"
echo "keep: $keep  planned: $(jq .projectedPublishable "$STAGE/plan.json")"

origin_body /sitemap.xml > "$STAGE/sitemap.xml"
echo "sitemap urls: $(grep -c '<loc>' "$STAGE/sitemap.xml")  korean details: $(grep -cE '<loc>https://catchmeme.com/memes/' "$STAGE/sitemap.xml")"
grep -cE '<loc>[^<]*/(news|community|rankings|quiz|studio|meme-cards|global)(/|<)' "$STAGE/sitemap.xml" || true

pg -qAt -f - < "$STAGE/protected.sql" > "$STAGE/protected-after.txt"
cmp "$STAGE/protected-before.txt" "$STAGE/protected-after.txt" && echo "house originals unchanged"
```

기대 결과:
- `all keep/H`. keep은 planned와 같거나 본문 수정 영향만큼 근소하게 다르다.
- 한국어 상세 수가 keep과 같다.
- 닫힌 페이지 URL은 0이다.
- `house originals unchanged`.

배치별 표본(B5는 301 뒤 승자 200, B1~B4는 404):

```bash
for b in B5 B3 B4 B1 B2; do
  jq -r --arg b "$b" '.memes[] | select(.action == $b) | .short_id' "$STAGE/audit.json" | head -3 |
    while IFS= read -r id; do printf '%s %s ' "$b" "$id"; origin "/memes/$id"; done
done
```

주간 1호, 작품 허브, 금지 문구:

```bash
origin /weekly/2026-w49
for id in g2ubgtj4 qzn5gs9f 6mshw7z9 xb493bq3; do printf '%s ' "$id"; origin "/memes/$id"; done
origin_body /weekly/2026-w49 | grep -oE 'href="/memes/(g2ubgtj4|qzn5gs9f|6mshw7z9|xb493bq3)-[^"]*"' | sort -u | wc -l
origin /works
origin_body /works | grep -oE 'href="/works/[a-z0-9-]+"' | sort -u | sed 's/href="//; s/"$//' |
  while IFS= read -r p; do printf '%s ' "$p"; origin "$p"; done
for p in / /weekly /weekly/2026-w49 /slang /collections /collections/challenge /collections/song /collections/image /timeline /works /memes; do
  n="$(origin_body "$p" | grep -cE '아직 없어요|곧 열려요|집계 중|자동으로 모았어요|가져오고 있어요|0일 연속|○○|표본 적음|아직 정리 중인 문서예요' || true)"
  echo "$p forbidden=$n"
done
```

기대 결과:
- 주간 1호 200, 항목 4개 각각 200, 링크 4개.
- `/works` 200, 각 허브 200. 공개 허브가 없으면 `/works`는 404이고 사이트맵·헤더에도 없다(정상).
- 모든 페이지 `forbidden=0`.

본문 수정 표본:

```bash
origin_body /memes/988c3sj5 | grep -c '텐아시아'      # 1 이상
pg -qAt -c "select short_id, category from public.memes where short_id in ('3pr36rva','28v42j4m')"
```

멈출 조건(7절 되돌리기를 검토):
- keep/H 밖의 action이 있다.
- 한국어 상세 수가 keep과 크게 다르다.
- 주간 항목이 404다.
- 금지 문구가 1 이상이다.
- house original 해시가 바뀌었다.

기록: `$STAGE`(감사 전·후, plan, 영수증, 백업 경로 `~/$VM_BACKUP`)를 보관한다. 필요하면 l2-operation-sequence.md 형식으로 `data/editorial/2026-12-renewal/applied.json`을 만들어 커밋한다.

## 6-2) IndexNow 통지 — 배치·본문 수정·앱 재시작·확인을 마친 뒤

배치 전후 사이트맵 URL의 차집합 가운데 원본에서 404·301·410이 확인된 주소를 모은다. 여기에 새 사이트맵을 함께 보낸다. 키는 VM `.env`에서 환경 변수로만 읽는다(출력하지 않음). 스크립트는 키 파일이 200으로 제공되는지 확인한 뒤에만 제출한다.

```bash
grep -oE '<loc>[^<]+</loc>' "$STAGE/sitemap-before.xml" | sed -E 's#</?loc>##g' | sort -u > "$STAGE/loc-before.txt"
grep -oE '<loc>[^<]+</loc>' "$STAGE/sitemap.xml" | sed -E 's#</?loc>##g' | sort -u > "$STAGE/loc-after.txt"
comm -23 "$STAGE/loc-before.txt" "$STAGE/loc-after.txt" > "$STAGE/removed-candidates.txt"
ssh -o BatchMode=yes oci-tailscale 'while IFS= read -r u; do
    c="$(curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:12730${u#https://catchmeme.com}")"
    case "$c" in 404|301|410) echo "$u";; esac; done' < "$STAGE/removed-candidates.txt" > "$STAGE/removed-urls.txt"
wc -l "$STAGE/removed-candidates.txt" "$STAGE/removed-urls.txt"
node scripts/renewal/indexnow-submit.mjs --dry-run --urls "$STAGE/removed-urls.txt" --sitemap https://catchmeme.com/sitemap.xml
INDEXNOW_KEY="$(ssh -o BatchMode=yes oci-tailscale "grep '^INDEXNOW_KEY=' /opt/memecatch/.env | cut -d= -f2-")" \
  node scripts/renewal/indexnow-submit.mjs --apply --urls "$STAGE/removed-urls.txt" --sitemap https://catchmeme.com/sitemap.xml
```

기대 결과:
- 후보 수는 배치로 내려간 밈의 한국어·번역 상세 수와 비슷하다.
- removed-urls는 후보와 같거나 조금 적다.
- dry-run의 건수를 확인한 뒤 apply한다.
- 엔진별 응답은 200 또는 202(통지 수신)다.

멈출 조건:
- `The configured IndexNow key file is not served yet`이 나온다. 0-2의 키 파일 200을 다시 확인한다.
- 429가 나온다. 시간을 두고 다시 보낸다. 같은 목록을 다시 보내도 된다.

## 7) 되돌리기 (역순)

DB를 바꾼 단계만, 마지막에 한 것부터 되돌린다. 각 단계 뒤 5단계(재시작)를 한 번 실행한다.

7-1. 본문·분류 수정 되돌리기(4단계를 했을 때)

```bash
pg -f - < data/editorial/2026-12-renewal/content-fixes/rollback.sql
jq -r 'select(.table == "memes") | .row |
  "update public.memes set content_reviewed_at = \(if .content_reviewed_at then "'"'"'" + .content_reviewed_at + "'"'"'" else "null" end)::timestamptz, safety_reviewed_at = \(if .safety_reviewed_at then "'"'"'" + .safety_reviewed_at + "'"'"'" else "null" end)::timestamptz where id = '"'"'\(.id)'"'"'::uuid;"' \
  "$STAGE/content-fixes-backup.jsonl" > "$STAGE/content-fixes-dates.sql"
wc -l "$STAGE/content-fixes-dates.sql"
pg -1 -f - < "$STAGE/content-fixes-dates.sql"
```

- 기대 결과: rollback은 오류 없이 끝나고 날짜 복원은 102줄이다.
- rollback.sql은 적용 직후 값과 같은 행만 되돌리며, 다르면 전체 취소한다.
- 되돌릴 수 없는 것
  - `stale`이 된 번역(`by5gkxee`는 다시 검수해야 함)
  - 변경 이벤트 행
  - 무효화된 임베딩(다음 임베딩 작업이 다시 만든다)

7-2. 배치 되돌리기(B2 → B1 → B4 → B3 → B5, 적용한 배치만)

```bash
for b in B2 B1 B4 B3 B5; do
  [ -e "$STAGE/run/prepared/$b.applied.sha256" ] || continue
  node scripts/renewal/run-batch.mjs "$STAGE/run" "$b" rollback -- \
    ssh -o BatchMode=yes oci-tailscale docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch
done
```

- 래퍼가 순서를 강제하고 영수증에 있는 행만 되돌린다.
- 기대 결과는 배치별 오류 없음이다. `rollback skipped N conflicts`가 나오면 그 사이 바뀐 행이 있다는 뜻이며, `prepared/B*.rollback.jsonl`의 밈을 검토한다(나머지 행은 커밋됨).

7-3. 대안 영상 되돌리기(2단계를 했을 때)

```bash
inserted="$(tail -n +2 "$STAGE/alt-inserted.csv" | cut -d, -f1 | paste -sd, -)"
pg -v inserted="$inserted" -f - < data/editorial/2026-12-renewal/video-alternatives/rollback.sql
```

기대 결과: 넣은 41행만 삭제된다. 지운 수가 id 수와 다르면 전체가 취소된다.

7-4. 확인: 5단계 재시작 뒤 `ops GET /api/ops/content-audit`의 `public_total`이 적용 전 `audit.json`과 같은지, 사이트맵 URL 수가 적용 전과 같은지 본다.

최후 수단(위 SQL 되돌리기가 실패할 때): 1단계 `tables.dump`로 표 단위 복구를 하거나 R2 전체 백업을 복원한다. 둘 다 서비스를 멈추고 데이터를 덮어쓰므로 소유자 확인 뒤에만 한다(`deploy/backup/restore.sh`는 빈 DB가 대상).
