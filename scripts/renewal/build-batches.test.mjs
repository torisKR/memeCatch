import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { applyOrder, buildBatches, sha256 } from "./build-batches.mjs";

const id = (n) => `a2040000-0000-4000-8000-${String(n).padStart(12, "0")}`;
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

  it("guards and counts updates without changing content rows or editorial fields", () => {
    const { files } = buildBatches(audit, decisions, backup);
    for (const batch of applyOrder) {
      for (const mode of ["apply", "rollback"]) {
        const sql = files[`${batch}.${mode}.sql`];
        expect(sql).toContain("set local lock_timeout = '15s'");
        expect(sql).toContain("get diagnostics n = row_count");
        expect(sql).not.toMatch(/(?:update|insert into|delete from|truncate)\s+public\.meme_contents/i);
        const updates = [...sql.matchAll(/\bupdate public\.(?:memes|meme_sources) [ms] set [\s\S]+?;/g)];
        expect(updates.length).toBeGreaterThan(0);
        for (const [update] of updates) {
          expect(update).toContain("m.origin_kind is distinct from 'house_original'");
          expect(update).toContain("m.moderation_status");
        }
      }
      const rollback = files[`${batch}.rollback.sql`];
      expect(rollback).not.toMatch(/set (?:content_reviewed_at|updated_at)/);
      expect(rollback.indexOf("set published_at")).toBeGreaterThan(rollback.indexOf("set moderation_status = (saved"));
    }
    expect(files["B1.apply.sql"]).toContain("and not exists (select 1 from public.meme_contents");
    expect(files["B1.apply.sql"]).toContain("'youtube shorts'");
    expect(files["B1.apply.sql"]).toContain("if n > 1");
    expect(files["B2.apply.sql"]).toContain("if n <> 1");
    expect(files["B5.apply.sql"]).toContain(`if actual <> '{${id(11)},${id(14)}}'::uuid[]`);
    expect(files["B5.apply.sql"]).toContain("'대사 ''인용''\\줄'");
  });

  it("rejects batch caps, changed status, house rows and unsafe decision chains", () => {
    const oversized = Array.from({ length: 1801 }, (_, n) => row(n, "B1"));
    expect(() => buildBatches({ memes: oversized, public_total: oversized.length }, { merges: [] }))
      .toThrow("B1 1801/1800");
    const atCap = Array.from({ length: 1800 }, (_, n) => row(n, "B1"));
    expect(buildBatches({ memes: atCap, public_total: atCap.length }, { merges: [] }).counts.B1).toBe(1800);
    expect(() => buildBatches(audit, decisions, backup.map((row) => ({
      ...row, meme: { ...row.meme, moderation_status: "limited" },
    })))).toThrow("Backup mismatch");
    expect(() => buildBatches(audit, { merges: [{ loser: "fixture5", winner: "fixture7" }] }))
      .toThrow("House original merge");
    expect(() => buildBatches(audit, { merges: [...decisions.merges, { loser: "fixture6", winner: "fixture5" }] }))
      .toThrow("Chained or self merge");
  });
});

describe("review regressions", () => {
  it("rejects a winner selected for every subsequent demotion", () => {
    for (const action of ["B1", "B2", "B3", "B4"]) {
      const changed = { ...audit, memes: memes.map((m) => m.short_id === "fixture6" ? { ...m, action } : m) };
      expect(() => buildBatches(changed, decisions)).toThrow(new RegExp(`fixture6.*${action}`));
    }
  });

  it("refuses to reuse a run directory and rejects changed SQL before starting psql", () => {
    const dir = mkdtempSync(join(tmpdir(), "renewal-batch-test-"));
    try {
      const auditPath = join(dir, "audit.json");
      const output = join(dir, "run");
      // The audit the deployed app answers carries the hash of the video audit
      // it embeds; the repository file now excludes videos, so it must match.
      const videoAudit = readFileSync("data/editorial/2026-12-renewal/video-audit.json");
      writeFileSync(auditPath, JSON.stringify({ public_total: 1, memes: [memes[0]], video_audit_sha256: sha256(videoAudit) }));
      const build = () => spawnSync(process.execPath, ["scripts/renewal/build-batches.mjs", auditPath, "--out", output]);
      expect(build().status).toBe(0);
      expect(JSON.parse(readFileSync(join(output, "manifest.json"))).files["video-audit.json"]).toMatch(/^[a-f0-9]{64}$/);
      expect(build().status).toBe(1);
      writeFileSync(join(dir, "backup.jsonl"), JSON.stringify(backup[0]));
      expect(spawnSync(process.execPath, ["scripts/renewal/build-batches.mjs", "--prepare", output,
        "--backup", join(dir, "backup.jsonl")]).status).toBe(0);
      writeFileSync(join(output, "prepared", "B5.apply.sql"), "select 1;");
      const run = spawnSync(process.execPath, ["scripts/renewal/run-batch.mjs", output, "B5", "apply", "--", "psql"]);
      expect(run.status).toBe(1);
      expect(run.stderr.toString()).toContain("Checksum mismatch: prepared/B5.apply.sql");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it("refuses to plan from an audit made with a different video audit file", () => {
    const dir = mkdtempSync(join(tmpdir(), "renewal-video-audit-test-"));
    try {
      const auditPath = join(dir, "audit.json");
      writeFileSync(auditPath, JSON.stringify({ public_total: 1, memes: [memes[0]], video_audit_sha256: "0".repeat(64) }));
      const run = spawnSync(process.execPath, ["scripts/renewal/build-batches.mjs", auditPath, "--out", join(dir, "run")]);
      expect(run.status).toBe(1);
      expect(run.stderr.toString()).toContain("different video-audit.json");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});

const container = process.env.RENEWAL_TEST_DB_CONTAINER;
function psql(sql) {
  expect(container).toMatch(/^memecatch-.*-pg$/);
  const result = spawnSync("docker", ["exec", "-i", container, "psql", "-U", "postgres",
    "-d", "memecatch", "-X", "-qAt", "-1", "-v", "ON_ERROR_STOP=1", "-f", "-"],
  { input: sql, encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  return result.stdout.trim();
}

function makeBatch(targets, mergeDecisions = { merges: [] }, videoAudit) {
  const batchAudit = { memes: targets, public_total: targets.length };
  const plan = buildBatches(batchAudit, mergeDecisions);
  const rows = psql(plan.files["backup.sql"].replace(/^begin read only;\n|^commit;\n/gm, ""))
    .split("\n").filter(Boolean).map(JSON.parse);
  return buildBatches(batchAudit, mergeDecisions, rows, videoAudit).files;
}

function rollback(files, batch, receipt) {
  return psql(files[`${batch}.rollback.sql`].replace(
    /^(\\copy renewal_receipt from stdin.*)$/m, `$1\n${receipt ? receipt + "\n" : ""}\\.\n`));
}

function withRows(values, run) {
  const filter = "short_id in ('fixture1','fixture2','fixture5','fixture6')";
  psql(`delete from public.memes where ${filter};`);
  try {
    psql(`insert into public.memes(id, short_id, title, slug, moderation_status, aliases, published_at)
          values ${values};`);
    run();
  } finally {
    psql(`delete from public.memes where ${filter};`);
  }
}

describe.skipIf(!container)("renewal SQL against migrations", () => {
  it("demotes when only audited-out video is present and preserves an eligible alternate", () => {
    withRows(`('${id(1)}','fixture1','excluded only','q2-excluded','approved',array[]::text[],now()),
              ('${id(2)}','fixture2','eligible alternate','q2-alternate','approved',array[]::text[],now())`, () => {
      const files = makeBatch([memes[0], row(2, "B1")], undefined, {
        version: 1, checked_at: null, excluded: {"youtube:abcdefghijk": "no_hd"}, titles: {},
      });
      psql(`insert into public.meme_contents(meme_id,platform,type,url,content_id,moderation_status,availability)
        values ('${id(1)}','YouTube Shorts','embed','https://www.youtube.com/shorts/abcdefghijk',null,'approved','live'),
               ('${id(2)}','YouTube','embed','https://youtu.be/abcdefghijk?t=2',null,'approved','live'),
               ('${id(2)}','YouTube','embed',null,'q2valid0001','approved','live');`);
      psql(files["B1.apply.sql"]);
      expect(psql(`select short_id,moderation_status from public.memes where id in ('${id(1)}','${id(2)}') order by short_id;`))
        .toBe("fixture1|fact_checking\nfixture2|approved");
    });
  });
  it("never restores B1 rows skipped after a late video and edited later", () => {
    withRows(`('${id(1)}','fixture1','latevid','q1-latevid','approved',array['saved'],now())`, () => {
      const files = makeBatch([memes[0]]);
      psql(`insert into public.meme_contents(meme_id,platform,type,url,moderation_status,availability)
        values ('${id(1)}','YouTube','embed','https://www.youtube.com/watch?v=abcdefghijk','approved','live');`);
      const receipt = psql(files["B1.apply.sql"]);
      psql(`update public.memes set moderation_status='fact_checking',aliases=array['later edit'] where id='${id(1)}';`);
      rollback(files, "B1", receipt);
      expect(psql(`select moderation_status, aliases from public.memes where id='${id(1)}';`))
        .toBe('fact_checking|{"later edit"}');
    });
  });

  it("restores null published_at and skips a demotion edited after apply", () => {
    withRows(`('${id(1)}','fixture1','no date','q1-null-date','approved',array['saved'],null),
              ('${id(2)}','fixture2','edited','q1-edited','approved',array['saved'],now())`, () => {
      const files = makeBatch([memes[0], { ...memes[1], action: "B1" }]);
      const receipt = psql(files["B1.apply.sql"]);
      psql(`update public.memes set content_reviewed_at='2026-02-03', aliases=array['later edit'] where id='${id(2)}';`);
      rollback(files, "B1", receipt);
      expect(psql(`select moderation_status, published_at is null, aliases from public.memes where id='${id(1)}';`))
        .toBe("approved|t|{saved}");
      expect(psql(`select moderation_status, content_reviewed_at::date, aliases from public.memes where id='${id(2)}';`))
        .toBe('fact_checking|2026-02-03|{"later edit"}');
    });
  });

  it("preserves an alias added after a merge containing a literal SQL delimiter", () => {
    withRows(`('${id(5)}','fixture5','Printed $batch$ label','q1-loser','approved',array['saved $batch$ alias'],now()),
              ('${id(6)}','fixture6','winner','q1-winner','approved',array['original'],now())`, () => {
      const files = makeBatch(memes.slice(4, 6), decisions);
      const receipt = psql(files["B5.apply.sql"]);
      psql(`update public.memes set aliases=array_append(aliases,'edited after merge') where id='${id(6)}';`);
      rollback(files, "B5", receipt);
      expect(psql(`select aliases from public.memes where id='${id(6)}';`))
        .toBe('{original,"edited after merge"}');
      expect(psql(`select moderation_status,aliases from public.memes where id='${id(5)}';`))
        .toBe('approved|{"saved $batch$ alias"}');
    });
  });

  it("reports a moved source hidden after the merge and leaves its group intact", () => {
    withRows(`('${id(5)}','fixture5','loser','q1-loser','approved',array['saved'],now()),
              ('${id(6)}','fixture6','winner','q1-winner','approved',array['original'],now())`, () => {
      psql(`insert into public.meme_sources(id,meme_id,platform,source_url,source_role)
        values ('${id(11)}','${id(5)}','web','https://example.org/original','original');`);
      const files = makeBatch(memes.slice(4, 6), decisions);
      const receipt = psql(files["B5.apply.sql"]);
      psql(`update public.meme_sources set hidden_from_public=true where id='${id(11)}';`);
      expect(rollback(files, "B5", receipt)).toContain("fixture5");
      expect(psql(`select meme_id, hidden_from_public from public.meme_sources where id='${id(11)}';`))
        .toBe(`${id(6)}|t`);
      expect(psql(`select moderation_status from public.memes where id='${id(5)}';`)).toBe("fact_checking");
    });
  });

  it("does not count a purported late video with no playable locator", () => {
    withRows(`('${id(1)}','fixture1','missing locator','q1-no-locator','approved',array['saved'],now())`, () => {
      const files = makeBatch([memes[0]]);
      psql(`insert into public.meme_contents(meme_id,platform,type,moderation_status,availability)
        values ('${id(1)}','YouTube','embed','approved','live');`);
      psql(files["B1.apply.sql"]);
      expect(psql(`select moderation_status from public.memes where id='${id(1)}';`)).toBe("fact_checking");
    });
  });
});

it("instructs operators to restart the app cache after apply and rollback", () => {
  const sequence = readFileSync("docs/adsense/renewal-2026-12/l2-operation-sequence.md", "utf8");
  expect(sequence).toMatch(/apply[\s\S]+rollback[\s\S]+docker compose restart app[\s\S]+sitemap\.xml[\s\S]+\/memes/);
});

it.skipIf(!container)("demotes and restores a limited B4 row through legal transitions", () => {
  withRows(`('${id(1)}','fixture1','limited','q1-limited','limited',array['saved'],null)`, () => {
    const files = makeBatch([row(1, "B4", { status: "limited" })]);
    const receipt = psql(files["B4.apply.sql"]);
    expect(psql(`select moderation_status from public.memes where id='${id(1)}';`)).toBe("fact_checking");
    rollback(files, "B4", receipt);
    expect(psql(`select moderation_status, published_at is null from public.memes where id='${id(1)}';`))
      .toBe("limited|t");
  });
});
