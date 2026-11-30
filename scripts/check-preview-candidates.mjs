#!/usr/bin/env node
/**
 * Checks a file of preview-video candidates before anything reaches the
 * database. It needs no API key and writes nothing.
 *
 *   node scripts/check-preview-candidates.mjs <candidates.json>
 *   node scripts/check-preview-candidates.mjs <candidates.json> --batch <input.json>
 *   node scripts/check-preview-candidates.mjs --self-test
 *
 * With --batch, and only when every candidate passed, it prints a batch for
 * scripts/ingest-meme-content.mjs (contents + media links) on stdout, so an
 * unchecked candidate can never be turned into SQL. <input.json> is the slice
 * the candidates were found for; it names the memes the batch may touch.
 *
 * The owner's rules: a meme without a live video is not public, and preview
 * quality never drops. So a candidate passes only when all of these hold:
 *   - its URL is a YouTube watch or Shorts URL whose id equals external_id;
 *   - YouTube's oEmbed answers 200 for it (public and embeddable) and names the
 *     same channel the candidate names;
 *   - the upload has an HD thumbnail (maxresdefault, which exists only for
 *     uploads of 720p or more): an SD upload is not a preview.
 * Exit 1 when the file is malformed or any candidate fails.
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const SOURCE_ROLES = new Set(["original", "official_reupload", "earliest_known", "usage_example"]);
const PLATFORMS = new Set(["youtube", "youtube_shorts"]);
const DECISIONS = new Set(["found", "none"]);
const TIMEOUT_MS = 20_000;

/** The video id of a YouTube watch, Shorts or youtu.be URL; null otherwise. */
export function youtubeId(value) {
  let url;
  try {
    url = new URL(value);
  } catch {
    return null;
  }
  if (url.protocol !== "https:") return null;
  const host = url.hostname.replace(/^www\.|^m\./, "");
  const valid = (id) => (/^[A-Za-z0-9_-]{11}$/.test(id ?? "") ? id : null);
  if (host === "youtu.be") return valid(url.pathname.slice(1));
  if (host !== "youtube.com") return null;
  if (url.pathname === "/watch") return valid(url.searchParams.get("v"));
  const shorts = /^\/shorts\/([^/]+)$/.exec(url.pathname);
  return shorts ? valid(shorts[1]) : null;
}

/** Shape errors of the whole file, as readable lines. */
export function shapeErrors(file) {
  const errors = [];
  if (!file || typeof file !== "object" || !Array.isArray(file.results)) return ["results: must be an array"];
  if (Number.isNaN(Date.parse(file.checked_at))) errors.push("checked_at: must be an ISO 8601 time");
  const seen = new Set();
  file.results.forEach((result, i) => {
    const at = `results[${i}]`;
    if (typeof result.meme_slug !== "string" || !result.meme_slug) errors.push(`${at}.meme_slug: required`);
    if (seen.has(result.meme_slug)) errors.push(`${at}.meme_slug: repeated`);
    seen.add(result.meme_slug);
    if (!DECISIONS.has(result.decision)) errors.push(`${at}.decision: found or none`);
    const candidates = result.candidates ?? [];
    if (result.decision === "found" && candidates.length === 0) errors.push(`${at}: found needs a candidate`);
    if (result.decision === "none" && candidates.length > 0) errors.push(`${at}: none carries no candidate`);
    if (result.decision === "none" && !result.note) errors.push(`${at}.note: say why nothing qualifies`);
    candidates.forEach((candidate, j) => {
      const path = `${at}.candidates[${j}]`;
      const id = youtubeId(candidate.url);
      if (!id) errors.push(`${path}.url: not a YouTube watch or Shorts URL`);
      if (id && candidate.external_id !== id) errors.push(`${path}.external_id: must be ${id}`);
      if (!PLATFORMS.has(candidate.platform)) errors.push(`${path}.platform: youtube or youtube_shorts`);
      if (!SOURCE_ROLES.has(candidate.source_role)) errors.push(`${path}.source_role: ${[...SOURCE_ROLES].join(", ")}`);
      if (candidate.rights_basis !== "official_embed") errors.push(`${path}.rights_basis: official_embed`);
      for (const key of ["title", "channel_name", "why"]) {
        if (typeof candidate[key] !== "string" || !candidate[key].trim()) errors.push(`${path}.${key}: required`);
      }
    });
  });
  return errors;
}

/** What is wrong with one candidate on YouTube itself; empty when it passes. */
async function liveErrors(candidate) {
  const errors = [];
  const id = youtubeId(candidate.url);
  const watch = encodeURIComponent(`https://www.youtube.com/watch?v=${id}`);
  const oembed = await fetch(`https://www.youtube.com/oembed?format=json&url=${watch}`, { signal: AbortSignal.timeout(TIMEOUT_MS) });
  if (oembed.status !== 200) {
    errors.push(`oEmbed ${oembed.status}: not public or not embeddable`);
  } else {
    const author = (await oembed.json()).author_name ?? "";
    if (author.trim() !== candidate.channel_name.trim()) {
      errors.push(`channel is "${author}", the file says "${candidate.channel_name}"`);
    }
  }
  const thumbnail = await fetch(`https://i.ytimg.com/vi/${id}/maxresdefault.jpg`, { method: "HEAD", signal: AbortSignal.timeout(TIMEOUT_MS) });
  if (thumbnail.status !== 200) errors.push(`no HD thumbnail (${thumbnail.status}): the upload is below 720p`);
  return errors;
}

const ROLE_CAPTIONS = {
  original: "원본",
  official_reupload: "공식 클립",
  earliest_known: "남아 있는 가장 이른 공식 업로드",
  usage_example: "공식 채널의 참여 영상 · 최초 원본 아님",
};

/** The ingest batch for a checked file: one embed row and one media link per candidate. */
export function ingestBatch(file, input) {
  const titles = new Map(input.memes.map((meme) => [meme.slug, meme.title]));
  const found = file.results.filter((result) => result.decision === "found");
  const unknown = found.filter((result) => !titles.has(result.meme_slug)).map((result) => result.meme_slug);
  if (unknown.length > 0) throw new Error(`not in the input slice: ${unknown.join(", ")}`);
  const rows = found.flatMap((result) =>
    result.candidates.map((candidate, index) => {
      const id = youtubeId(candidate.url);
      const shorts = candidate.platform === "youtube_shorts";
      const url = shorts ? `https://www.youtube.com/shorts/${id}` : `https://www.youtube.com/watch?v=${id}`;
      return { result, candidate, id, shorts, url, first: index === 0 };
    }),
  );
  return {
    batch_id: `preview-${file.slice ?? "x"}-${file.checked_at.slice(0, 10)}`,
    checked_at: file.checked_at,
    memes: [],
    contents: rows.map(({ result, candidate, id, shorts, url, first }) => ({
      meme_slug: result.meme_slug,
      url,
      type: "embed",
      moderation_status: "approved",
      // The stored still follows the catalog's convention; the page asks YouTube for the HD one.
      thumbnail_url: `https://i.ytimg.com/vi/${id}/hqdefault.jpg`,
      is_representative: first,
      availability: "live",
      platform: shorts ? "YouTube Shorts" : "YouTube",
      caption: `${candidate.channel_name.trim()} · ${ROLE_CAPTIONS[candidate.source_role]}`,
      content_id: id,
    })),
    media: rows.map(({ result, candidate, id, url }) => ({
      meme_slug: result.meme_slug,
      canonical_url: url,
      platform: candidate.platform,
      title: candidate.title.trim(),
      external_id: id,
      source_role: candidate.source_role,
      rights_basis: candidate.rights_basis,
      review_state: "approved",
    })),
    catalog: { memes: found.map((result) => ({ slug: result.meme_slug, title: titles.get(result.meme_slug) })) },
  };
}

function selfTest() {
  const equal = (actual, expected, label) => {
    if (JSON.stringify(actual) !== JSON.stringify(expected)) {
      throw new Error(`${label}: ${JSON.stringify(actual)} is not ${JSON.stringify(expected)}`);
    }
  };
  equal(youtubeId("https://www.youtube.com/watch?v=VysCULEzWuA"), "VysCULEzWuA", "watch");
  equal(youtubeId("https://youtube.com/shorts/N_h7LzJlTaY"), "N_h7LzJlTaY", "shorts");
  equal(youtubeId("https://youtu.be/VysCULEzWuA"), "VysCULEzWuA", "short link");
  equal(youtubeId("http://www.youtube.com/watch?v=VysCULEzWuA"), null, "plain http");
  equal(youtubeId("https://vimeo.com/1"), null, "another site");
  equal(youtubeId("https://www.youtube.com/watch?v=short"), null, "bad id");
  const good = {
    url: "https://www.youtube.com/watch?v=VysCULEzWuA", platform: "youtube", external_id: "VysCULEzWuA",
    title: "t", channel_name: "c", source_role: "original", rights_basis: "official_embed", why: "w",
  };
  const file = (results) => ({ checked_at: "2026-12-01T00:00:00.000Z", results });
  equal(shapeErrors(file([{ meme_slug: "a", decision: "found", candidates: [good] }])), [], "a good file");
  equal(shapeErrors(file([{ meme_slug: "a", decision: "none", note: "유래 영상이 없는 낱말" }])), [], "none with a note");
  equal(shapeErrors(file([{ meme_slug: "a", decision: "none" }])).length, 1, "none without a note");
  equal(shapeErrors(file([{ meme_slug: "a", decision: "found", candidates: [{ ...good, external_id: "x" }] }])).length, 1, "id mismatch");
  equal(shapeErrors(file([{ meme_slug: "a", decision: "found", candidates: [{ ...good, rights_basis: "unknown" }] }])).length, 1, "rights basis");
  const batch = ingestBatch(
    file([{ meme_slug: "a", decision: "found", candidates: [good, { ...good, platform: "youtube_shorts" }] }, { meme_slug: "b", decision: "none", note: "n" }]),
    { memes: [{ slug: "a", title: "가" }, { slug: "b", title: "나" }] },
  );
  equal(batch.contents.map((row) => [row.url, row.platform, row.is_representative]), [
    ["https://www.youtube.com/watch?v=VysCULEzWuA", "YouTube", true],
    ["https://www.youtube.com/shorts/VysCULEzWuA", "YouTube Shorts", false],
  ], "batch contents");
  equal(batch.catalog.memes, [{ slug: "a", title: "가" }], "batch touches only found memes");
  let refused = false;
  try {
    ingestBatch(file([{ meme_slug: "z", decision: "found", candidates: [good] }]), { memes: [] });
  } catch {
    refused = true;
  }
  equal(refused, true, "a meme outside the input slice");
  console.log("self-test passed");
}

async function main() {
  const target = process.argv[2];
  if (target === "--self-test") return selfTest();
  if (!target) {
    console.error("usage: node scripts/check-preview-candidates.mjs <candidates.json> [--batch <input.json>] | --self-test");
    process.exit(2);
  }
  const file = JSON.parse(readFileSync(target, "utf8"));
  const errors = shapeErrors(file);
  if (errors.length > 0) {
    console.error(errors.join("\n"));
    process.exit(1);
  }
  let failed = 0;
  let found = 0;
  for (const result of file.results) {
    for (const candidate of result.candidates ?? []) {
      found += 1;
      const problems = await liveErrors(candidate);
      if (problems.length > 0) {
        failed += 1;
        console.error(`FAIL ${result.meme_slug} ${candidate.url}\n  - ${problems.join("\n  - ")}`);
      }
    }
  }
  const none = file.results.filter((result) => result.decision === "none").length;
  const summary = JSON.stringify({ memes: file.results.length, none, candidates: found, failed });
  const wantsBatch = process.argv[3] === "--batch";
  if (!wantsBatch) console.log(summary);
  else console.error(summary);
  if (failed > 0) process.exit(1);
  if (wantsBatch) {
    if (!process.argv[4]) {
      console.error("--batch needs the input slice file");
      process.exit(2);
    }
    console.log(JSON.stringify(ingestBatch(file, JSON.parse(readFileSync(process.argv[4], "utf8"))), null, 2));
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) await main();
