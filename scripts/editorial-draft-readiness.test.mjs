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

test("internal whitespace variants of a declared evidence group do not add a second group", () => {
  const group = "Fixture studio interview";
  for (const variant of [
    "Fixture  studio interview",
    "Fixture\tstudio interview",
    "  FIXTURE\n\tSTUDIO INTERVIEW  ",
    "Ｆｉｘｔｕｒｅ\u3000\u3000studio interview",
    "Fixture\u00a0\u00a0studio interview",
    "Fixture\u0085studio interview",
  ]) {
    const result = report(draft({ sources: [source(group, "a"), source(variant, "b")] }));
    assert.deepEqual(result.drafts[0].evidence, { distinctPublicUrls: 2, declaredEvidenceGroups: 1 });
    assert.deepEqual(result.drafts[0].reasons, ["independent_evidence_missing"]);
    assert.equal(result.drafts[0].disposition, "editorial_hold");
  }
});

test("space, control and invisible-only evidence groups are missing, not independent sources", () => {
  for (const group of [
    "", "   ", "\u200b", "\u2060", "\ufeff", "\u200e", "\u0000", "\u001b",
    "\u00ad", "\u200b \u2060", "\u0085", "\u034f",
  ]) {
    const result = report(draft({ sources: [source("fixture-a", "a"), source(group, "b")] }));
    assert.deepEqual(result.drafts[0].evidence, { distinctPublicUrls: 2, declaredEvidenceGroups: 1 });
    assert.deepEqual(result.drafts[0].reasons, ["source_claim_or_group_missing", "independent_evidence_missing"]);
    assert.equal(result.drafts[0].disposition, "editorial_hold");
  }
});

test("punctuation and source host do not imply shared or independent evidence identity", () => {
  for (const [groupA, groupB] of [
    ["Fixture private / interview", "Fixture private - interview"],
    ["Fixture-private-a", "Fixture_private_a"],
    ["△", "◇"],
  ]) {
    const result = report(draft({
      sources: [source(groupA, "a"), source(groupB, "a", { url: "https://unit-a.example.edu/other" })],
    }));
    assert.deepEqual(result.drafts[0].evidence, { distinctPublicUrls: 2, declaredEvidenceGroups: 2 });
    assert.deepEqual(result.drafts[0].reasons, []);
    assert.equal(result.drafts[0].disposition, "needs_human_verification");
    assert.equal(result.humanReviewRequired, true);
    for (const key of ["importable", "published", "productionChecked", "database_connected", "evidenceVerified", "historicalClaimsVerified"]) {
      assert.equal(result[key], false, key);
    }
    const serialized = JSON.stringify(result);
    for (const marker of [groupA, groupB, "draft-fictional", "unit-a.example.edu"]) {
      assert.equal(serialized.includes(marker), false);
    }
  }
  const repeat = report(draft({
    sources: [source("fixture-a", "a"), source("fixture-b", "a", { url: "https://unit-a.example.edu/fictional?utm_source=fixture#part" })],
  }));
  assert.deepEqual(repeat.drafts[0].evidence, { distinctPublicUrls: 1, declaredEvidenceGroups: 1 });
  assert.deepEqual(repeat.drafts[0].reasons, ["source_duplicate_url", "independent_evidence_missing"]);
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

test("normalized same-locale title collisions hold every matching draft, in either order", () => {
  const first = draft({ draftId: "draft-first" });
  const second = draft({
    draftId: "draft-second",
    en: { ...en, title: "ＦＩＣＴＩＯＮＡＬ · term" },
    ko: { ...ko, title: "가상·표현" },
  });
  const third = draft({
    draftId: "draft-third",
    en: { ...en, title: "fictional-term" },
    ko: { ...ko, title: "가상표현" },
  });
  for (const rows of [[first, second], [second, first], [first, second, third]]) {
    const result = report(...rows);
    assert.deepEqual(result.counts, { total: rows.length, held: rows.length, awaitingHumanVerification: 0 });
    for (const item of result.drafts) {
      assert.equal(item.disposition, "editorial_hold");
      assert.deepEqual(item.reasons, ["possible_batch_duplicate_en_title", "possible_batch_duplicate_ko_title"]);
    }
    for (const key of ["importable", "published", "productionChecked", "database_connected", "evidenceVerified", "historicalClaimsVerified"]) {
      assert.equal(result[key], false, key);
    }
  }
});

test("a title collision in either language is a possible duplicate, not proof of identity", () => {
  const first = draft({ draftId: "draft-first" });
  const distinct = draft({
    draftId: "draft-distinct", en: { ...en, title: "Unrelated expression" }, ko: { ...ko, title: "별개 표현" },
  });
  for (const locale of ["en", "ko"]) {
    const second = draft({
      draftId: "draft-second",
      en: { ...en, title: locale === "en" ? "fictional-term" : "Different expression" },
      ko: { ...ko, title: locale === "ko" ? "가상표현" : "다른 표현" },
    });
    for (const pair of [[first, second], [second, first]]) {
      const result = report(...pair, distinct);
      assert.deepEqual(result.counts, { total: 3, held: 2, awaitingHumanVerification: 1 });
      for (const item of result.drafts.slice(0, 2)) {
        assert.deepEqual(item.reasons, [`possible_batch_duplicate_${locale}_title`]);
      }
      assert.deepEqual(result.drafts[2].reasons, []);
    }
  }
});

test("distinct titles sharing keywords, summaries or sources are not title collisions", () => {
  const other = draft({
    draftId: "draft-other", en: { ...en, title: "Different expression" }, ko: { ...ko, title: "다른 표현" },
  });
  const result = report(draft(), other);
  assert.deepEqual(result.counts, { total: 2, held: 0, awaitingHumanVerification: 2 });
  assert.ok(result.drafts.every((item) => item.reasons.length === 0));
});

test("invalid, blank and non-key titles cannot create false title collisions", () => {
  const first = draft();
  const invalidCommon = [undefined, null, 42, {}, [], "", "   ", "—!?_"];
  for (const locale of ["en", "ko"]) {
    const badTitles = locale === "en"
      ? [...invalidCommon, "한글 title", "Fictional term" + " ".repeat(200)]
      : [...invalidCommon, "가상 expression", "가상 표현" + " ".repeat(200)];
    for (const title of badTitles) {
      const bad = draft({
        draftId: "draft-bad",
        en: { ...en, title: locale === "en" ? title : "Different expression" },
        ko: { ...ko, title: locale === "ko" ? title : "다른 표현" },
      });
      const result = report(first, bad);
      assert.equal(result.drafts[0].disposition, "needs_human_verification");
      assert.ok(result.drafts[1].reasons.includes(`${locale}_title_missing_or_mixed`));
      assert.ok(result.drafts.every((item) => !item.reasons.some((reason) => reason.startsWith("possible_batch_duplicate_"))));
    }
  }
  const nonKeys = report(
    draft({ draftId: "draft-punct", en: { ...en, title: "!!!" }, ko: { ...ko, title: "첫 표현" } }),
    draft({ draftId: "draft-symbols", en: { ...en, title: "—_💬" }, ko: { ...ko, title: "둘째 표현" } }),
  );
  assert.ok(nonKeys.drafts.every((item) => item.reasons.includes("en_title_missing_or_mixed")));
  assert.ok(nonKeys.drafts.every((item) => !item.reasons.some((reason) => reason.startsWith("possible_batch_duplicate_"))));
  const malformed = report(
    first,
    null,
    draft({ draftId: "draft-bad-shape", unexpected: true }),
    draft({ draftId: "draft-bad-copy", en: { ...en, unexpected: true }, ko: { ...ko, title: "다른 표현" } }),
  );
  assert.equal(malformed.drafts[0].disposition, "needs_human_verification");
  assert.ok(malformed.drafts.slice(1).every((item) => item.disposition === "editorial_hold"));
  assert.ok(malformed.drafts.every((item) => !item.reasons.some((reason) => reason.startsWith("possible_batch_duplicate_"))));
});

test("title collision warnings do not expose submitted titles or draft identifiers", () => {
  const first = draft({ draftId: "draft-private-one", en: { ...en, title: "PrivateFixtureMarker" } });
  const second = draft({
    draftId: "draft-private-two", en: { ...en, title: "Private Fixture Marker" }, ko: { ...ko, title: "다른 표현" },
  });
  const result = report(first, second);
  assert.ok(result.drafts.every((item) => item.reasons.includes("possible_batch_duplicate_en_title")));
  const serialized = JSON.stringify(result);
  for (const marker of ["PrivateFixtureMarker", "Private Fixture Marker", "draft-private-one", "draft-private-two"]) {
    assert.equal(serialized.includes(marker), false);
  }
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
