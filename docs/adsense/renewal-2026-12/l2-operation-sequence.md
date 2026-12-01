# L2 배치 운영 순서

1. 적용할 `video-audit.json`을 포함한 서버에서 최신 `/api/ops/content-audit` 응답을 받아 점검한다. `build-batches.mjs`에 기존에 없는 실행 디렉터리를 지정한다. 생성기가 감사 JSON, 영상 감사 파일, 병합 결정, SQL의 SHA-256과 순서를 기록한다. 서버 감사의 영상 파일 해시가 달라지면 다시 감사한다. 승자가 다른 배치 대상이면 편집 결정부터 고친 뒤 새로 계획한다.
2. 로컬 폐기용 DB에서 같은 순서로 리허설한다. 운영에서는 별도의 테이블 덤프를 보관하고 해시를 같이 기록한다.
3. 준비 단계에서 같은 실행 디렉터리의 `backup.sql`로 대상 스냅숏을 읽고 `--prepare`로 묶는다. `prepared/manifest.json`에는 감사·병합 결정·스냅숏과 각 SQL의 해시 및 실행 순서가 있다.

```bash
node scripts/renewal/build-batches.mjs audit.json --out "$run"
docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch -X -qAt -f - \
  < "$run/backup.sql" > "$run/targets-backup.jsonl"
node scripts/renewal/build-batches.mjs --prepare "$run" --backup "$run/targets-backup.jsonl"
```

4. `B5 → B3 → B4 → B1 → B2` 순서대로 실행한다. 래퍼가 매번 해시를 확인하고 PostgreSQL이 성공한 경우 해당 배치의 실제 변경 행을 `prepared/B*.applied.jsonl`에 확정한다. `*.pending` 또는 `operation.lock`이 남으면 DB와 실행 로그로 커밋 여부를 확인할 때까지 그 실행의 작업을 멈춘다.

```bash
node scripts/renewal/run-batch.mjs "$run" B5 apply -- \
  docker exec -i memecatch-postgres-1 psql -U postgres -d memecatch
```

5. 되돌릴 때는 커밋한 배치부터 역순으로 같은 래퍼에 `rollback`을 전달한다. 상태·발행일 복원 대상은 영수증에 기록되고 적용 직후 행과 여전히 일치하는 밈이다. B5는 이동한 출처의 현재 행도 비교하고, 승자에게 배치가 추가한 별칭만 제거한다. `prepared/B*.rollback.jsonl`에 충돌이 기록되면 해당 밈은 검토한다.

6. apply와 rollback 세션에서 DB 변경이 커밋되면 운영 VM의 `/opt/memecatch`에서 아래 명령으로 앱 프로세스 캐시를 비운다. 충돌이 일부 보고된 rollback도 나머지 행은 커밋되므로 같은 절차를 적용한다.

```bash
cd /opt/memecatch
docker compose restart app
```

   앱이 다시 응답하면 원본과 공개 호스트의 `/sitemap.xml` 및 `/memes`, 대상 404·301을 확인한다. 외부 캐시에 이전 응답이 남아 있다면 해당 URL을 퍼지한 뒤 다시 확인한다. 감사 결과와 실제 변경 건수, UTC 시각, 백업 위치를 기록한다.

앱의 `/api/db/query`는 세션 권한으로 동작하는 브라우저 쿼리 API다. 일반 밈 쓰기는 같은 트랜잭션의 공개 가드를 거친다. MPE 공개와 안전 검수 편집은 각각 관리자 액션에서 RPC와 가드를 함께 실행한다. 자체 제작 권리 확인은 기존 전용 경로를 사용한다.
