import { describe, expect, it } from "vitest";
import { applyOrder, buildBatches } from "./build-batches.mjs";

const id = (n) => `a2000000-0000-4000-8000-${String(n).padStart(12, "0")}`;
const row = (n, action, overrides = {}) => ({
  id: id(n),
  short_id: `fixture${n}`,
  action,
  status: "approved",
  origin_kind: "catalog",
  G: true,
  V: true,
  S: true,
  ...overrides,
});

const memes = [
  row(1, "B1", { V: false }),
  row(2, "B2", { S: false }),
  row(3, "B3"),
  row(4, "B4", { status: "limited" }),
  row(5, "B5"),
  row(6, "keep"),
  row(7, "H", { origin_kind: "house_original" }),
];
const audit = { public_total: memes.length, memes };
const decisions = { merges: [{ loser: "fixture5", winner: "fixture6" }] };
const snapshot = (meme) => ({
  id: meme.id,
  short_id: meme.short_id,
  moderation_status: meme.status,
  origin_kind: meme.origin_kind,
  title: "대사 '인용'\\줄",
  aliases: ["원래 별칭", null],
  published_at: "2026-01-01 10:00:00.030001+00",
  content_reviewed_at: "2026-02-01 01:02:03.123456+00",
});
const source = (n, url_key, hidden = false) => ({ id: id(n), url_key, hidden });
const backup = memes.slice(0, 5).map((meme) => ({
  batch: meme.action,
  meme: snapshot(meme),
  ...(meme.action === "B5" && {
    winner: snapshot(memes[5]),
    loser_sources: [
      source(11, "https://example.org/keep"),
      source(12, "https://example.org/duplicate"),
      source(13, "https://example.org/hidden", true),
      source(14, null),
    ],
    winner_sources: [
      source(21, "https://example.org/duplicate"),
      source(22, null),
    ],
  }),
}));

describe("renewal SQL batches", () => {
  it("prepares one original value row per target and requires the backup for B5", () => {
    const { files, ...counts } = buildBatches(audit, decisions);
    expect(counts).toEqual({
      counts: { B5: 1, B3: 1, B4: 1, B1: 1, B2: 1 },
      projectedPublic: 2,
      projectedPublishable: 2,
    });
    expect(files["backup.sql"]).toContain("\\copy (select jsonb_build_object(");
    expect(files["backup.sql"]).toContain("begin read only;");
    expect(files["backup.sql"]).not.toContain(id(7));
    expect(files["B5.apply.sql"]).toBeUndefined();
    expect(Object.keys(files).some((name) => name.endsWith(".rollback.sql"))).toBe(false);
    expect(() => buildBatches(audit, decisions, backup.slice(1))).toThrow("Expected 5 backup rows");
  });

  it("guards every update and counts affected rows without writing contents", () => {
    const { files } = buildBatches(audit, decisions, backup);
    for (const batch of applyOrder) {
      for (const mode of ["apply", "rollback"]) {
        const sql = files[`${batch}.${mode}.sql`];
        expect(sql).toContain("set local lock_timeout = '15s'");
        expect(sql).toContain("get diagnostics n = row_count");
        expect(sql).not.toMatch(/(?:update|insert into|delete from|truncate)\s+public\.meme_contents/i);
        for (const update of sql.matchAll(/\bupdate public\.(?:memes|meme_sources) [ms] set [\s\S]+?;/g)) {
          expect(update[0]).toContain("m.origin_kind is distinct from 'house_original'");
          expect(update[0]).toContain("m.moderation_status");
        }
      }
    }
    expect(files["B1.apply.sql"]).toContain("and not exists (select 1 from public.meme_contents");
    expect(files["B1.apply.sql"]).toContain("'youtube shorts'");
    expect(files["B1.apply.sql"]).toContain("if n > 1");
    expect(files["B2.apply.sql"]).toContain("if n <> 1");
    expect(files["B5.apply.sql"]).toContain(`if actual <> '{${id(11)},${id(14)}}'::uuid[]`);
  });

  it("restores status by two transitions, editorial timestamps, aliases and exact sources", () => {
    const { files } = buildBatches(audit, decisions, backup);
    for (const batch of applyOrder) {
      const sql = files[`${batch}.rollback.sql`];
      const rights = sql.indexOf("set moderation_status = 'rights_checking'");
      expect(rights).toBeGreaterThanOrEqual(0);
      expect(sql.indexOf("set moderation_status = v.status")).toBeGreaterThan(rights);
      expect(sql).toContain("published_at = v.published_at");
      expect(sql).toContain("content_reviewed_at = v.content_reviewed_at");
      expect(sql).toContain("aliases = v.aliases");
      expect(sql).not.toContain("updated_at");
    }
    expect(files["B5.apply.sql"]).toContain("'대사 ''인용''\\줄'");
    expect(files["B5.rollback.sql"]).toContain(`s.id = any('{${id(11)},${id(14)}}'::uuid[])`);
    expect(files["B5.rollback.sql"]).not.toContain(id(12));
    expect(files["B5.rollback.sql"]).not.toContain(id(13));
  });

  it("rejects batch caps, changed status, house rows and unsafe decision chains", () => {
    const oversized = Array.from({ length: 1501 }, (_, n) => row(n, "B1"));
    expect(() => buildBatches({ memes: oversized, public_total: oversized.length }, { merges: [] }))
      .toThrow("B1 1501/1500");
    expect(() => buildBatches(audit, decisions, backup.map((row) => ({
      ...row, meme: { ...row.meme, moderation_status: "limited" },
    })))).toThrow("Backup mismatch");
    expect(() => buildBatches(audit, { merges: [{ loser: "fixture5", winner: "fixture7" }] }))
      .toThrow("House original merge");
    expect(() => buildBatches(audit, { merges: [...decisions.merges, { loser: "fixture6", winner: "fixture5" }] }))
      .toThrow("Chained or self merge");
  });
});
