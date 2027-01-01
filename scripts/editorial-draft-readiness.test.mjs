import assert from "node:assert/strict";
import test from "node:test";
import { parseReportArgs, reportEditorialReadiness } from "./editorial-draft-readiness.mjs";

const en = { title: "Fictional term", summary: "A made-up phrase.", meaning: "Imaginary prose.", origin: "A fictional account.", context: "Fixture context.", caution: "Do not publish.", example: "A fictional example.", keywords: ["fictional phrase"] };
const ko = { title: "가상 표현", summary: "합성 설명", meaning: "가상 문장", origin: "가상 배경", context: "검사 상황", caution: "게시 금지", example: "가상 예문", keywords: ["가상 표현"] };

function source(group, suffix, overrides = {}) {
  return {
    evidenceGroup: group, url: `https://unit-${suffix}.example.edu/fictional`,
    claim: "Synthetic evidence description.",
    label: { en: "Invented source", ko: "가상 자료" }, ...overrides,
  };
}

function draft(overrides = {}) {
  return {
    draftId: "draft-fictional", catalogState: "historical_no_exact_match",
    lifecycleStatus: "archived", lifecycleEvidence: "Synthetic fixture only.",
    earliestOnlineUse: null, knownEvent: "Synthetic event only.",
    rightsBasis: "link_only", en: structuredClone(en), ko: structuredClone(ko),
    sources: [source("fixture-a", "a"), source("fixture-b", "b")], ...overrides,
  };
}

function batch(drafts, overrides = {}) {
  return {
    format: "memecatch-editorial-readiness.v1", importable: false, published: false,
    productionChecked: false, drafts, ...overrides,
  };
}
function report(...rows) { return reportEditorialReadiness(batch(rows)); }
function reasons(overrides) { return report(draft(overrides)).drafts[0].reasons; }

test("complete evidence shape is only awaiting human verification", () => {
  const result = report(draft());
  assert.deepEqual(result.counts, { total: 1, held: 0, awaitingHumanVerification: 1 });
  assert.equal(result.drafts[0].disposition, "needs_human_verification");
  assert.equal(result.humanReviewRequired, true);
  assert.equal(result.catalogVerificationRequired, true);
  for (const key of ["importable", "published", "productionChecked", "database_connected", "evidenceVerified", "historicalClaimsVerified"]) {
    assert.equal(result[key], false, key);
  }
});

test("missing lifecycle is held without guessing", () => {
  for (const lifecycleStatus of [null, undefined, "unknown", "pending"]) {
    assert.ok(reasons({ lifecycleStatus }).includes("lifecycle_evidence_missing"));
  }
  assert.ok(reasons({ lifecycleEvidence: "" }).includes("lifecycle_evidence_missing"));
});

test("historical rejection, possible duplicate, and unsearched history remain held", () => {
  assert.ok(reasons({ catalogState: "historical_exact_rejected" }).includes("prior_rejection_requires_explicit_resolution"));
  assert.ok(reasons({ catalogState: "historical_possible_duplicate" }).includes("possible_duplicate_requires_resolution"));
  assert.ok(reasons({ catalogState: "not_checked" }).includes("historical_catalog_check_missing"));
  assert.ok(reasons({ catalogState: "current_verified" }).includes("catalog_history_missing_or_invalid"));
});

test("no source count or host count alone proves declared independence", () => {
  assert.ok(reasons({ sources: [source("same", "a"), source(" SAmE ", "b")] }).includes("independent_evidence_missing"));
  assert.ok(reasons({ sources: [source("a", "a")] }).includes("independent_evidence_missing"));
  const duplicate = reasons({ sources: [source("a", "a"), source("b", "a", {
    url: "https://unit-a.example.edu/fictional?utm_source=fixture#anchor",
  })] });
  assert.ok(duplicate.includes("source_duplicate_url"));
  assert.ok(duplicate.includes("independent_evidence_missing"));
  assert.ok(reasons({ sources: [source("a", "a"), source("b", "b", { claim: "" })] }).includes("source_claim_or_group_missing"));
});

test("locale missing or mixed is held; original aliases are not rendered", () => {
  assert.ok(reasons({ en: undefined }).includes("en_copy_shape_missing_or_invalid"));
  for (const sample of ["한글 title", "ᄒ title", "ㅎ title", "ﾾ title", "漢 title", "русский title", "العربية title"]) {
    assert.ok(reasons({ en: { ...en, title: sample } }).includes("en_title_missing_or_mixed"));
  }
  assert.ok(reasons({ ko: { ...ko, title: "가상 ＡＢＣ" } }).includes("ko_title_missing_or_mixed"));
  assert.deepEqual(reasons({ en: { ...en, title: "Café term" }, ko: { ...ko, title: "가상 ㅋㅋ" } }), []);
  assert.ok(reasons({ en: { ...en, keywords: [] } }).includes("en_keywords_missing_or_mixed"));
});

test("script-specific marks cannot bypass the locale gate", () => {
  for (const tone of ["\u302e", "\u302f"]) {
    for (const key of ["title", "summary", "meaning", "origin", "context", "caution", "example"]) {
      assert.ok(reasons({ en: { ...en, [key]: `English ${tone}` } }).includes(`en_${key}_missing_or_mixed`));
    }
    assert.ok(reasons({ en: { ...en, keywords: [`English ${tone}`] } }).includes("en_keywords_missing_or_mixed"));
    assert.ok(reasons({ sources: [source("a", "a"), source("b", "b", { label: { en: `English ${tone}`, ko: "한국어" } })] }).includes("source_label_missing_or_mixed"));
    assert.ok(reasons({ ko: { ...ko, title: tone } }).includes("ko_title_missing_or_mixed"));
  }
  assert.ok(reasons({ en: { ...en, title: "English \u3005" } }).includes("en_title_missing_or_mixed"));
  assert.deepEqual(reasons({ en: { ...en, title: "Café — a short reply!" }, ko: { ...ko, title: "가상 ㅋㅋ!" } }), []);
});

test("source labels, unsupported URLs and media rights are held", () => {
  assert.ok(reasons({ sources: [source("a", "a"), source("b", "b", { label: { en: "다른 언어", ko: "한국어" } })] }).includes("source_label_missing_or_mixed"));
  assert.ok(reasons({ sources: [source("a", "a", { url: "https://localhost/fixture" }), source("b", "b")] }).includes("source_not_public_https"));
  assert.ok(reasons({ rightsBasis: "official_embed" }).includes("link_only_rights_required"));
});

test("first online use stays unknown without editor verification", () => {
  assert.ok(reasons({ earliestOnlineUse: undefined }).includes("provenance_missing"));
  assert.ok(reasons({ earliestOnlineUse: "A supposed first online date" }).includes("earliest_use_requires_editor_verification"));
  assert.deepEqual(reasons({ earliestOnlineUse: null }), []);
});

test("unknown fields and conflicting draft IDs cannot become review candidates", () => {
  assert.ok(reasons({ media: "unexpected" }).includes("draft_shape_missing_or_invalid"));
  assert.ok(report(draft(), draft()).drafts.every((item) => item.reasons.includes("draft_identity_invalid_or_duplicate")));
  assert.ok(report(null).drafts[0].reasons.includes("draft_shape_missing_or_invalid"));
  assert.equal(reportEditorialReadiness(batch([], {})).validEnvelope, false);
  assert.equal(reportEditorialReadiness(batch([draft()], { importable: true })).validEnvelope, false);
  assert.equal(reportEditorialReadiness({ batch_id: "insert", memes: [] }).validEnvelope, false);
});

test("reports never echo input content, IDs, source URLs, or unknown field names", () => {
  const marker = "PRIVATE-FIXTURE-MARKER";
  const result = report(draft({ [marker]: marker, en: { ...en, title: marker } }));
  assert.equal(JSON.stringify(result).includes(marker), false);
  assert.equal(JSON.stringify(result).includes("draft-fictional"), false);
  assert.equal(JSON.stringify(result).includes("example.edu"), false);
});

test("CLI accepts exactly one file and no SQL or emit option", () => {
  assert.equal(parseReportArgs(["draft-review.json"]), "draft-review.json");
  for (const args of [[], ["--sql"], ["draft-review.json", "--emit-artifact"], ["--audit-sql"], ["one", "two"]]) {
    assert.throws(() => parseReportArgs(args));
  }
});
