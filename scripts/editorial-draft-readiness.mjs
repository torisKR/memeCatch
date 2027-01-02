#!/usr/bin/env node
/**
 * Report-only editorial readiness checks. This format is deliberately NOT an
 * ingest batch or translation artifact. It cannot publish, emit SQL, invent
 * review identities, connect to a database, or declare content importable.
 * Catalog history and evidence groups are caller declarations, not verified
 * source independence, title/alias deduplication or production checks.
 */
import { readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { canonicalSourceUrl } from "./reviewed-meme-batch.mjs";
import { memeTitleKey } from "./meme-title-key.mjs";

const FORMAT = "memecatch-editorial-readiness.v1";
const MAX_BYTES = 1024 * 1024;
const MAX_DRAFTS = 100;
const ROOT_KEYS = ["format", "importable", "published", "productionChecked", "drafts"];
const DRAFT_KEYS = ["draftId", "catalogState", "lifecycleStatus", "lifecycleEvidence", "earliestOnlineUse", "knownEvent", "rightsBasis", "en", "ko", "sources"];
const COPY_KEYS = ["title", "summary", "meaning", "origin", "context", "caution", "example", "keywords"];
const SOURCE_KEYS = ["url", "evidenceGroup", "claim", "label"];
const CATALOG = new Set(["not_checked", "historical_no_exact_match", "historical_possible_duplicate", "historical_exact_rejected"]);
const LIFECYCLE = new Set(["rising", "active", "cooling", "archived"]);
const LETTER = /\p{L}/u;
const LATIN = /\p{Script=Latin}/u;
const HANGUL = /\p{Script=Hangul}/u;
const OTHER_CJK = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;

function object(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function keysAllowed(value, allowed) {
  return object(value) && Object.keys(value).every((key) => allowed.includes(key));
}

function text(value, max = 6000) {
  return typeof value === "string" && value.length <= max && value.trim().length > 0;
}

function copyText(value, locale, max) {
  if (!text(value, max)) return false;
  const normalized = value.normalize("NFKC");
  const expected = locale === "en" ? LATIN : HANGUL;
  const forbidden = locale === "en" ? HANGUL : LATIN;
  // Letters and script-specific nonletters are distinct. In particular,
  // Hangul tone marks must not slip through an English display check.
  // This is a script gate, not proof of natural-language fluency.
  const chars = [...normalized];
  return !forbidden.test(normalized) && !OTHER_CJK.test(normalized) &&
    chars.some((char) => LETTER.test(char) && expected.test(char)) &&
    chars.every((char) => !LETTER.test(char) || expected.test(char));
}

function checkCopy(value, locale, reasons) {
  if (!keysAllowed(value, COPY_KEYS)) {
    reasons.add(`${locale}_copy_shape_missing_or_invalid`);
    return;
  }
  for (const key of COPY_KEYS.filter((key) => key !== "keywords")) {
    const limit = key === "title" ? 200 : key === "summary" ? 500 : key === "origin" ? 2000 : 6000;
    if (!copyText(value[key], locale, limit)) reasons.add(`${locale}_${key}_missing_or_mixed`);
  }
  if (!Array.isArray(value.keywords) || value.keywords.length < 1 || value.keywords.length > 8 ||
      !value.keywords.every((entry) => copyText(entry, locale, 200))) {
    reasons.add(`${locale}_keywords_missing_or_mixed`);
  }
}

// An exact normalized title in the same locale is only a possible collision,
// not a semantic duplicate or proof of catalog membership. Invalid titles
// cannot create a collision with an otherwise valid draft.
function draftTitleKey(row, locale) {
  if (!keysAllowed(row, DRAFT_KEYS) || !keysAllowed(row[locale], COPY_KEYS)) return null;
  const title = row[locale].title;
  return copyText(title, locale, 200) ? memeTitleKey(title) || null : null;
}

// Normalize the editor's declared label, not the publisher's identity.
// Whitespace variants are not separate groups, and a label made entirely of
// space, format, control or default-ignorable code points is not meaningful.
function evidenceGroupKey(value) {
  if (!text(value, 120)) return null;
  const key = value.normalize("NFKC").replace(/[\s\p{White_Space}]+/gu, " ").trim().toLowerCase();
  return /[^\s\p{White_Space}\p{Cc}\p{Cf}\p{Default_Ignorable_Code_Point}]/u.test(key) ? key : null;
}

function checkSources(value, reasons) {
  const urls = new Set();
  const groups = new Set();
  if (!Array.isArray(value) || value.length > 8) {
    reasons.add("source_shape_missing_or_invalid");
    reasons.add("independent_evidence_missing");
    return { distinctPublicUrls: 0, declaredEvidenceGroups: 0 };
  }
  for (const source of value) {
    if (!keysAllowed(source, SOURCE_KEYS)) {
      reasons.add("source_shape_missing_or_invalid");
      continue;
    }
    const canonical = canonicalSourceUrl(source.url);
    if (!canonical) reasons.add("source_not_public_https");
    const group = evidenceGroupKey(source.evidenceGroup);
    const claimPresent = text(source.claim, 1000);
    if (!group || !claimPresent) {
      reasons.add("source_claim_or_group_missing");
    }
    if (!keysAllowed(source.label, ["en", "ko"]) || !copyText(source.label.en, "en", 300) ||
        !copyText(source.label.ko, "ko", 300)) {
      reasons.add("source_label_missing_or_mixed");
    }
    // Groups are an editor's asserted evidence identity, not automatically
    // proven by different hostnames. A repeated URL cannot add a group.
    if (!canonical) continue;
    if (urls.has(canonical)) reasons.add("source_duplicate_url");
    else {
      urls.add(canonical);
      if (group && claimPresent) groups.add(group);
    }
  }
  if (urls.size < 2 || groups.size < 2) reasons.add("independent_evidence_missing");
  return { distinctPublicUrls: urls.size, declaredEvidenceGroups: groups.size };
}

export function reportEditorialReadiness(input) {
  const result = {
    format: FORMAT, mode: "report-only", importable: false, published: false,
    productionChecked: false, database_connected: false,
    humanReviewRequired: true, catalogVerificationRequired: true,
    evidenceVerified: false, historicalClaimsVerified: false,
    validEnvelope: false, issues: [], drafts: [],
  };
  if (!keysAllowed(input, ROOT_KEYS) || input.format !== FORMAT || input.importable !== false ||
      input.published !== false || input.productionChecked !== false ||
      !Array.isArray(input.drafts) || input.drafts.length < 1 || input.drafts.length > MAX_DRAFTS) {
    result.issues.push("invalid_report_only_envelope");
    return result;
  }
  result.validEnvelope = true;
  const ids = new Map();
  const titles = { en: new Map(), ko: new Map() };
  for (const draft of input.drafts) {
    const id = draft?.draftId;
    if (typeof id === "string" && /^draft-[a-z0-9-]{1,100}$/u.test(id)) {
      ids.set(id, (ids.get(id) ?? 0) + 1);
    }
    for (const locale of ["en", "ko"]) {
      const key = draftTitleKey(draft, locale);
      if (key) titles[locale].set(key, (titles[locale].get(key) ?? 0) + 1);
    }
  }
  for (const [index, draft] of input.drafts.entries()) {
    const reasons = new Set();
    if (!keysAllowed(draft, DRAFT_KEYS)) reasons.add("draft_shape_missing_or_invalid");
    const row = object(draft) ? draft : {};
    if ((ids.get(row.draftId) ?? 0) !== 1) reasons.add("draft_identity_invalid_or_duplicate");
    for (const locale of ["en", "ko"]) {
      const key = draftTitleKey(row, locale);
      if (key && titles[locale].get(key) > 1) reasons.add(`possible_batch_duplicate_${locale}_title`);
    }
    if (!CATALOG.has(row.catalogState)) reasons.add("catalog_history_missing_or_invalid");
    if (row.catalogState === "historical_exact_rejected") reasons.add("prior_rejection_requires_explicit_resolution");
    if (row.catalogState === "historical_possible_duplicate") reasons.add("possible_duplicate_requires_resolution");
    if (row.catalogState === "not_checked") reasons.add("historical_catalog_check_missing");
    if (!LIFECYCLE.has(row.lifecycleStatus) || !text(row.lifecycleEvidence, 1000)) {
      reasons.add("lifecycle_evidence_missing");
    }
    if (!Object.hasOwn(row, "earliestOnlineUse") ||
        (row.earliestOnlineUse !== null && !text(row.earliestOnlineUse, 300)) ||
        !text(row.knownEvent, 1000)) {
      reasons.add("provenance_missing");
    } else if (row.earliestOnlineUse !== null) {
      reasons.add("earliest_use_requires_editor_verification");
    }
    if (row.rightsBasis !== "link_only") reasons.add("link_only_rights_required");
    checkCopy(row.en, "en", reasons);
    checkCopy(row.ko, "ko", reasons);
    const evidence = checkSources(row.sources, reasons);
    result.drafts.push({
      index: index + 1,
      disposition: reasons.size ? "editorial_hold" : "needs_human_verification",
      reasons: [...reasons],
      evidence,
    });
  }
  result.counts = {
    total: result.drafts.length,
    held: result.drafts.filter((row) => row.disposition === "editorial_hold").length,
    awaitingHumanVerification: result.drafts.filter((row) => row.disposition === "needs_human_verification").length,
  };
  return result;
}

export function parseReportArgs(args) {
  if (args.length !== 1 || typeof args[0] !== "string" || !args[0].trim() || args[0].startsWith("-")) {
    throw new Error("usage: node scripts/editorial-draft-readiness.mjs <draft-review.json>");
  }
  return args[0];
}

function run() {
  try {
    const path = parseReportArgs(process.argv.slice(2));
    const info = statSync(path);
    if (!info.isFile() || info.size > MAX_BYTES) throw new Error("expected a draft file of at most 1 MiB");
    const raw = readFileSync(path, "utf8");
    if (Buffer.byteLength(raw, "utf8") > MAX_BYTES) throw new Error("draft exceeds 1 MiB");
    const report = reportEditorialReadiness(JSON.parse(raw));
    console.log(JSON.stringify(report, null, 2));
    if (!report.validEnvelope) process.exitCode = 2;
  } catch {
    // The filename and JSON parse errors may include supplied sensitive text.
    console.error("Usage: node scripts/editorial-draft-readiness.mjs <draft-review.json> (one local JSON file, at most 1 MiB).");
    process.exitCode = 2;
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) run();
