#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { createOpenDictSearch } from "./opendict-client.mjs";

const LICENSE = "CC BY-SA 2.0 KR";
const MAP_FILE = new URL("./opendict-pilot.tsv", import.meta.url);
const MAP_HEADER = "meme_id\tshort_id\tslug\tquery\tdefinition_pattern";

export function readPilot(source = readFileSync(MAP_FILE, "utf8")) {
  const [header, ...lines] = source.trimEnd().split(/\r?\n/);
  if (header !== MAP_HEADER || lines.length !== 30) {
    throw new Error("시범 매핑 표는 30개의 행이 필요합니다");
  }
  const ids = new Set();
  const shortIds = new Set();
  return lines.map((line) => {
    const [memeId, shortId, slug, query, pattern, ...extra] = line.split("\t");
    if (
      !/^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/.test(memeId) ||
      !/^[a-z0-9]{8}$/.test(shortId) || !slug?.trim() || !query?.trim() || !pattern?.trim() ||
      extra.length || ids.has(memeId) || shortIds.has(shortId)
    ) {
      throw new Error("우리말샘 시범 매핑 행이 올바르지 않습니다");
    }
    ids.add(memeId);
    shortIds.add(shortId);
    return { memeId, shortId, slug, query, definitionPattern: new RegExp(pattern, "u") };
  });
}

function normalizeHeadword(word) {
  // 우리말샘 uses hyphens and carets to mark word boundaries in headwords.
  return word.normalize("NFC").replace(/[\s^-]+/gu, "");
}

export function selectSense({ query, definitionPattern }, { total, entries }) {
  const matching = entries.filter((entry) =>
    entry.category === "일반어" &&
    normalizeHeadword(entry.headword) === normalizeHeadword(query) &&
    definitionPattern.test(entry.definition)
  );
  return {
    citation: total === entries.length && matching.length === 1 ? matching[0] : null,
    matchingCodes: matching.map((entry) => entry.targetCode),
  };
}

function sqlValue(value) {
  if (value == null) return "null";
  if (typeof value === "number") return String(value);
  return "'" + value.replaceAll("'", "''") + "'";
}

const COLUMNS = [
  "meme_id", "search_term", "headword", "target_code", "sense_no", "definition",
  "part_of_speech", "original_word", "dictionary_url", "category", "fetched_at", "license",
];

export function citationSql(citations) {
  const entries = citations.map(({ memeId, query, citation, fetchedAt }) => {
    const values = [
      memeId, query, citation.headword, citation.targetCode, citation.senseNo, citation.definition,
      citation.partOfSpeech, citation.originalWord, citation.link, citation.category, fetchedAt, LICENSE,
    ];
    return "  (" + values.map(sqlValue).join(", ") + ")";
  });
  if (entries.length === 0) return "-- No dictionary senses matched the pilot.\n";
  const updates = COLUMNS.slice(1).map((column) => "  " + column + " = excluded." + column);
  return [
    "-- Review the selected dictionary senses against their meme pages before applying.",
    "begin;",
    "set local standard_conforming_strings = on;",
    "insert into public.meme_opendict_citations (" + COLUMNS.join(", ") + ") values",
    entries.join(",\n"),
    "on conflict (meme_id) do update set",
    updates.join(",\n"),
    "where meme_opendict_citations.fetched_at <= excluded.fetched_at;",
    "commit;",
    "",
  ].join("\n");
}

async function main() {
  const search = createOpenDictSearch(process.env.OPENDICT_API_KEY?.trim());
  const pilot = readPilot();
  const citations = [];
  for (const meme of pilot) {
    const page = await search(meme.query);
    const { citation, matchingCodes } = selectSense(meme, page);
    if (citation) {
      citations.push({ ...meme, citation, fetchedAt: new Date().toISOString() });
      continue;
    }
    const codes = matchingCodes.join(", ") || "없음";
    console.error(meme.shortId + " " + meme.query + " 보류 (전체 " + page.total + "건, 일치 코드 " + codes + ")");
  }
  console.error("시범 " + pilot.length + "개 중 " + citations.length + "개 인용 SQL 생성");
  process.stdout.write(citationSql(citations));
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  main().catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
  });
}
