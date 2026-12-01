import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { createOpenDictSearch, parseSearchResponse } from "./opendict-client.mjs";
import { citationSql, readPilot, selectSense } from "./opendict-pilot-to-sql.mjs";

const fixture = JSON.parse(readFileSync(new URL("./fixtures/opendict-search.synthetic.json", import.meta.url), "utf8"));
const syntheticSense = fixture.channel.item[0].sense;

test("parses the synthetic word response and keeps the definition verbatim", () => {
  const { total, entries } = parseSearchResponse(fixture);
  assert.equal(total, 2);
  assert.deepEqual(entries[0], {
    headword: "시험^어휘",
    targetCode: 910000001,
    senseNo: 1,
    definition: syntheticSense.definition,
    partOfSpeech: "명사",
    originalWord: "試驗",
    link: syntheticSense.link,
    category: "일반어",
  });
  assert.equal(entries[1].senseNo, 2);
  assert.equal(entries[1].partOfSpeech, null);
  assert.deepEqual(parseSearchResponse({ channel: { total: 0, start: 0, num: 0 } }), { total: 0, entries: [] });
});

test("validates API errors, missing fields, and links bound to the target code", () => {
  assert.throws(() => parseSearchResponse({ error: { error_code: "020", message: "redact this" } }), /^Error: 우리말샘 API 오류 20$/);
  assert.throws(() => parseSearchResponse({ channel: { total: 1, start: 1, num: 1 } }), /항목 수/);
  const broken = structuredClone(fixture);
  broken.channel.item[0].sense.link = "https://opendict.korean.go.kr/dictionary/view?sense_no=910000009";
  assert.throws(() => parseSearchResponse(broken), /원문 링크/);
  broken.channel.item[0].sense.link = syntheticSense.link;
  delete broken.channel.item[0].sense.definition;
  assert.throws(() => parseSearchResponse(broken), /필수 텍스트/);
});

test("selects only a unique exact headword and a matching definition from complete results", () => {
  const page = parseSearchResponse(fixture);
  const query = "시험 어휘";
  const pick = selectSense({ query, definitionPattern: /확인/ }, page);
  assert.equal(pick.citation?.targetCode, 910000001);
  assert.equal(selectSense({ query, definitionPattern: /가상의/ }, page).citation, null);
  assert.equal(selectSense({ query, definitionPattern: /확인/ }, { ...page, total: 1000 }).citation, null);
  assert.equal(selectSense({ query: "시험", definitionPattern: /확인/ }, page).citation, null);
});

test("keyless CLI exits without SQL or network", () => {
  const program = fileURLToPath(new URL("./opendict-pilot-to-sql.mjs", import.meta.url));
  const result = spawnSync(process.execPath, [program], {
    encoding: "utf8",
    env: { ...process.env, OPENDICT_API_KEY: "" },
  });
  assert.equal(result.status, 1);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /OPENDICT_API_KEY/);
});

test("requests only exact word senses with a timeout and respects retry delay and pacing", async () => {
  const urls = [];
  const waits = [];
  let now = 0;
  const search = createOpenDictSearch("synthetic-key", {
    now: () => now,
    pause: async (ms) => {
      waits.push(ms);
      now += ms;
    },
    request: async (url, options) => {
      urls.push(url);
      assert.ok(options.signal instanceof AbortSignal);
      assert.equal(options.redirect, "error");
      return urls.length === 1
        ? new Response(null, { status: 429, headers: { "Retry-After": "2" } })
        : Response.json(fixture);
    },
  });
  assert.equal((await search("시험 어휘")).entries.length, 2);
  await search("둘째 검색");
  assert.equal(urls[0].origin, "https://opendict.korean.go.kr");
  assert.equal(urls[0].pathname, "/api/search");
  assert.equal(urls[0].searchParams.get("q"), "시험 어휘");
  assert.equal(urls[0].searchParams.get("target"), "1");
  assert.equal(urls[0].searchParams.get("method"), "exact");
  assert.equal(urls[0].searchParams.get("sort"), "dict");
  assert.equal(urls[2].searchParams.get("q"), "둘째 검색");
  assert.deepEqual(waits, [2000, 500]);
});

test("retries transient transport failures without leaking the URL or error body", async () => {
  let attempts = 0;
  const search = createOpenDictSearch("synthetic-key", {
    pause: async () => {},
    request: async () => {
      attempts++;
      throw new Error("discard synthetic-key");
    },
  });
  await assert.rejects(search("검색"), /^Error: 우리말샘 연결 또는 응답 시간 초과$/);
  assert.equal(attempts, 3);
});

test("builds idempotent SQL for the 30-row pilot with escaped verbatim text and licensing", () => {
  const pilot = readPilot();
  assert.equal(pilot.length, 30);
  assert.equal(new Set(pilot.map((meme) => meme.memeId)).size, 30);
  const citation = parseSearchResponse(fixture).entries[0];
  const sql = citationSql([{ ...pilot[0], citation, fetchedAt: "2026-12-01T06:00:00Z" }]);
  assert.ok(sql.includes(syntheticSense.definition.replaceAll("'", "''")));
  assert.match(sql, /on conflict \(meme_id\) do update set/);
  assert.match(sql, /fetched_at <= excluded.fetched_at/);
  assert.match(sql, /'CC BY-SA 2\.0 KR'/);
  assert.doesNotMatch(sql, /meme_sources|meme_contents|synthetic-key/);
});
