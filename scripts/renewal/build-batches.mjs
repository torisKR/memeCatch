import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const applyOrder = ["B5", "B3", "B4", "B1", "B2"];
const limits = { B1: 1500, B2: 2200, B3: 200, B4: 100, B5: 60 };
const header = `\\set ON_ERROR_STOP on
set local lock_timeout = '15s';
set local statement_timeout = '5min';
set local standard_conforming_strings = on;
`;
const uuid = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;
const publicStatuses = new Set(["approved", "limited"]);
const notHouse = "m.origin_kind is distinct from 'house_original'";
const video = `select 1 from public.meme_contents c
       where c.meme_id = m.id and c.moderation_status = 'approved'
         and c.availability in ('live','unchecked')
         and lower(c.platform) in ('youtube','youtube_shorts','youtube shorts')
         and c.type in ('video','embed')`;

function require(condition, message) {
  if (!condition) throw new Error(message);
}

function literal(value) {
  if (value === null) return "null";
  require(typeof value === "string" && !value.includes("\0"), "Invalid SQL text value");
  return `'${value.replaceAll("'", "''")}'`;
}

function ids(values) {
  require(values.every((value) => uuid.test(value)), "Invalid UUID");
  return `${literal(`{${values.join(",")}}`)}::uuid[]`;
}

function aliases(values) {
  require(Array.isArray(values), "Expected aliases array");
  return `array[${values.map(literal).join(",")}]::text[]`;
}

function affected(batch, operation, expected, atMost = false) {
  return `  get diagnostics n = row_count;
  if n ${atMost ? ">" : "<>"} ${expected} then
    raise exception '${batch} ${operation} expected ${atMost ? "at most " : ""}% rows, got %', ${expected}, n;
  end if;`;
}

function totalSql(batch, condition, expected) {
  return `  perform m.id from public.memes m where ${condition} order by m.id for update;
${affected(batch, "preflight", expected)}`;
}

function targetsFrom(audit, decisions) {
  require(Array.isArray(audit.memes) && audit.public_total === audit.memes.length, "Incomplete audit rows");
  const targets = Object.fromEntries(applyOrder.map((batch) => [batch, []]));
  const byShortId = new Map();
  const byId = new Set();
  for (const meme of audit.memes) {
    require(uuid.test(meme.id) && typeof meme.short_id === "string" && !byId.has(meme.id)
      && !byShortId.has(meme.short_id), `Invalid or repeated audit row ${meme.short_id}`);
    require(publicStatuses.has(meme.status), `Non-public audit row ${meme.short_id}`);
    byShortId.set(meme.short_id, meme);
    byId.add(meme.id);
  }
  const merges = new Map(decisions.merges.map((merge) => [merge.loser, merge.winner]));
  require(merges.size === decisions.merges.length, "Repeated merge loser");
  for (const [loser, winner] of merges) {
    require(loser !== winner && !merges.has(winner), `Chained or self merge for ${loser}`);
    require(byShortId.get(loser)?.origin_kind !== "house_original"
      && byShortId.get(winner)?.origin_kind !== "house_original", `House original merge for ${loser}`);
  }
  for (const meme of audit.memes) {
    if (meme.origin_kind === "house_original") {
      require(meme.action === "H", `House original assigned to a batch: ${meme.short_id}`);
      continue;
    }
    if (meme.action === "keep") {
      require(!merges.has(meme.short_id), `Audit is older than merge decisions: ${meme.short_id}`);
      continue;
    }
    require(Object.hasOwn(targets, meme.action), `Unknown batch ${meme.action}`);
    const winnerId = merges.get(meme.short_id);
    require((meme.action === "B5") === Boolean(winnerId), `Audit disagrees with merge decisions: ${meme.short_id}`);
    const winner = winnerId ? byShortId.get(winnerId) : null;
    require(!winnerId || winner, `Missing public winner ${winnerId} for ${meme.short_id}`);
    targets[meme.action].push({ ...meme, winner });
  }
  for (const rows of Object.values(targets)) {
    rows.sort((a, b) => a.short_id.localeCompare(b.short_id, "en"));
  }
  return targets;
}

function statusCondition(rows) {
  const approved = rows.filter((row) => row.status === "approved").map((row) => row.id);
  const limited = rows.filter((row) => row.status === "limited").map((row) => row.id);
  return `((m.id = any(${ids(approved)}) and m.moderation_status = 'approved')
        or (m.id = any(${ids(limited)}) and m.moderation_status = 'limited'))
     and ${notHouse}`;
}

function applyStatus(batch, rows) {
  const condition = statusCondition(rows);
  const recheck = batch === "B1" ? `\n     and not exists (${video})` : "";
  return `${header}do $batch$ declare n int; begin
${totalSql(batch, condition, rows.length)}
  update public.memes m set moderation_status = 'fact_checking'
   where ${condition}${recheck};
${affected(batch, "apply", rows.length, batch === "B1")}
end $batch$;
`;
}

const sources = (memeId) => `(select coalesce(jsonb_agg(jsonb_build_object(
    'id', s.id, 'url_key', lower(btrim(s.source_url)), 'hidden', coalesce(s.hidden_from_public,false))
    order by s.id), '[]'::jsonb) from public.meme_sources s where s.meme_id = ${memeId})`;

function backupSql(targets) {
  const values = applyOrder.flatMap((batch) => targets[batch].map((row) =>
    `(${literal(batch)}, ${literal(row.id)}::uuid, ${literal(row.winner?.id ?? null)}::uuid, ${literal(row.status)})`));
  const rows = values.length
    ? `(values ${values.join(",")})`
    : "(select null::text, null::uuid, null::uuid, null::text where false)";
  const select = `select jsonb_build_object('batch', v.batch, 'meme', to_jsonb(m),
      'winner', to_jsonb(w), 'loser_sources', case when w.id is not null then ${sources("m.id")} end,
      'winner_sources', case when w.id is not null then ${sources("w.id")} end)
    from ${rows} v(batch, id, winner_id, status)
    join public.memes m on m.id = v.id
    left join public.memes w on w.id = v.winner_id and w.origin_kind is distinct from 'house_original'
      and w.moderation_status in ('approved','limited')
    where ${notHouse} and m.moderation_status::text = v.status
      and (v.winner_id is null or w.id is not null)
    order by v.batch, m.short_id`;
  // COPY text escapes backslashes. CSV with two control characters outside
  // JSON lets jsonb emit one unmodified UTF-8 JSON value per output line.
  return `\\set ON_ERROR_STOP on
\\set QUIET on
begin read only;
\\copy (${select.replace(/\n\s*/g, " ")}) to stdout with (format csv, delimiter E'\\x01', quote E'\\x02')
commit;
`;
}

function verifyBackup(targets, backup) {
  const byId = new Map(backup.map((row) => [row.meme.id, row]));
  const expected = Object.values(targets).flat().length;
  require(backup.length === expected && byId.size === expected, `Expected ${expected} backup rows, got ${backup.length}`);
  for (const batch of applyOrder) {
    for (const row of targets[batch]) {
      const saved = byId.get(row.id);
      require(saved?.batch === batch && saved.meme.origin_kind !== "house_original"
        && saved.meme.moderation_status === row.status && saved.meme.short_id === row.short_id,
      `Backup mismatch for ${row.short_id}`);
      if (row.winner) {
        require(saved.winner?.id === row.winner.id && saved.winner.origin_kind !== "house_original"
          && saved.winner.moderation_status === row.winner.status
          && Array.isArray(saved.loser_sources) && Array.isArray(saved.winner_sources),
        `Backup winner or sources mismatch for ${row.short_id}`);
      }
    }
  }
  return byId;
}

function mergeChanges(rows, backup) {
  const winners = new Map();
  return rows.map((row) => {
    const saved = backup.get(row.id);
    const { meme: loser, winner } = saved;
    let current = winners.get(winner.id);
    if (!current) {
      current = { keys: new Set(saved.winner_sources.map((source) => source.url_key)), aliases: new Set(winner.aliases) };
      winners.set(winner.id, current);
    }
    const moved = saved.loser_sources.filter((source) => !source.hidden && (source.url_key === null || !current.keys.has(source.url_key)));
    for (const source of moved) current.keys.add(source.url_key);
    const addsAlias = !current.aliases.has(loser.title);
    current.aliases.add(loser.title);
    return { row, loser, winner, moved: moved.map((source) => source.id).sort(), addsAlias };
  });
}

function applyMerges(changes) {
  if (changes.length === 0) return applyStatus("B5", []);
  const checked = [...new Map(changes.flatMap(({ row }) => [[row.id, row], [row.winner.id, row.winner]])).values()];
  const statements = changes.map(({ row, loser, winner, moved, addsAlias }) => `
  with moved as (
    update public.meme_sources s set meme_id = ${literal(winner.id)}
      from public.memes m, public.memes w
     where s.meme_id = ${literal(loser.id)} and m.id = s.meme_id and w.id = ${literal(winner.id)}
       and ${notHouse} and w.origin_kind is distinct from 'house_original'
       and m.moderation_status = ${literal(row.status)}
       and w.moderation_status = ${literal(row.winner.status)}
       and coalesce(s.hidden_from_public, false) = false
       and not exists (select 1 from public.meme_sources ws where ws.meme_id = w.id
                        and lower(btrim(ws.source_url)) = lower(btrim(s.source_url)))
    returning s.id
  )
  select coalesce(array_agg(id order by id), '{}'::uuid[]) into actual from moved;
  if actual <> ${ids(moved)} then
    raise exception 'B5 source rows differ from backup for %', ${literal(row.short_id)};
  end if;
  update public.memes m set aliases = array_append(m.aliases, ${literal(loser.title)})
   where m.id = ${literal(winner.id)} and m.moderation_status = ${literal(row.winner.status)}
     and ${notHouse} and not coalesce(${literal(loser.title)} = any(m.aliases), false);
${affected("B5", "append alias", Number(addsAlias))}
  update public.memes m set moderation_status = 'fact_checking'
   where m.id = ${literal(loser.id)} and m.moderation_status = ${literal(row.status)} and ${notHouse};
${affected("B5", "demote loser", 1)}`);
  return `${header}do $batch$ declare n int; actual uuid[]; begin
${totalSql("B5", statusCondition(checked), checked.length)}
${statements.join("\n")}
end $batch$;
`;
}

function restoreStatuses(batch, targets, backup) {
  const first = `  update public.memes m set moderation_status = 'rights_checking'
   where m.id = any(${ids(targets.map((row) => row.id))})
     and m.moderation_status = 'fact_checking' and ${notHouse};`;
  const values = targets.map((target) => {
    const stored = backup.get(target.id).meme;
    return `(${literal(stored.id)}::uuid, ${literal(stored.moderation_status)}::public.moderation_status,
       ${literal(stored.published_at)}::timestamptz, ${literal(stored.content_reviewed_at)}::timestamptz,
       ${aliases(stored.aliases)})`;
  }).join(",\n    ");
  if (targets.length === 0) return "  null;";
  const condition = `m.id = any(${ids(targets.map((row) => row.id))})
     and m.moderation_status = 'fact_checking' and ${notHouse}`;
  const preflight = batch === "B1"
    ? `  perform m.id from public.memes m where (${condition}) or (${statusCondition(targets)})
   order by m.id for update;
${affected(batch, "rollback preflight", targets.length)}
  select count(*) into expected from public.memes m where ${condition};`
    : `${totalSql(batch, condition, targets.length)}
  expected := ${targets.length};`;
  return `${preflight}
${first}
${affected(batch, "rollback rights checking", "expected")}
  update public.memes m
     set moderation_status = v.status, published_at = v.published_at,
         content_reviewed_at = v.content_reviewed_at, aliases = v.aliases
    from (values ${values}) v(id, status, published_at, content_reviewed_at, aliases)
   where m.id = v.id and m.moderation_status = 'rights_checking' and ${notHouse};
${affected(batch, "rollback restore values", "expected")}`;
}

function restoreMerges(changes) {
  const statements = changes.map(({ loser, winner, moved }) => `
  update public.meme_sources s set meme_id = ${literal(loser.id)}
    from public.memes m, public.memes w
   where s.id = any(${ids(moved)}) and s.meme_id = w.id
     and m.id = ${literal(loser.id)} and w.id = ${literal(winner.id)}
     and ${notHouse} and w.origin_kind is distinct from 'house_original'
     and m.moderation_status = ${literal(loser.moderation_status)}
     and w.moderation_status = ${literal(winner.moderation_status)};
${affected("B5", "rollback moved sources", moved.length)}`);
  const winners = new Map(changes.map(({ winner }) => [winner.id, winner]));
  for (const winner of winners.values()) {
    statements.push(`
  update public.memes m set aliases = ${aliases(winner.aliases)}
   where m.id = ${literal(winner.id)} and m.moderation_status = ${literal(winner.moderation_status)}
     and ${notHouse};
${affected("B5", "rollback winner aliases", 1)}`);
  }
  return statements.join("\n");
}

export function buildBatches(audit, decisions, backupRows) {
  const targets = targetsFrom(audit, decisions);
  const counts = Object.fromEntries(Object.entries(targets).map(([batch, rows]) => [batch, rows.length]));
  const exceeded = applyOrder.filter((batch) => counts[batch] > limits[batch]);
  require(exceeded.length === 0, `Batch caps exceeded: ${exceeded.map((batch) =>
    `${batch} ${counts[batch]}/${limits[batch]}`).join(", ")}. Counts: ${JSON.stringify(counts)}`);
  const backup = backupRows && verifyBackup(targets, backupRows);
  const changes = backup && mergeChanges(targets.B5, backup);
  const files = { "backup.sql": backupSql(targets) };
  for (const batch of applyOrder) {
    if (batch === "B5" && changes) files["B5.apply.sql"] = applyMerges(changes);
    if (batch !== "B5" || targets.B5.length === 0) {
      files[`${batch}.apply.sql`] = applyStatus(batch, targets[batch]);
    }
    if (backup) {
      const states = restoreStatuses(batch, targets[batch], backup);
      const merges = batch === "B5" ? restoreMerges(changes) : "";
      files[`${batch}.rollback.sql`] = `${header}do $batch$ declare n int; expected int; begin
${states}${merges}
end $batch$;
`;
    }
  }
  const retained = audit.memes.filter((row) => row.action === "keep" || row.action === "H");
  return {
    counts,
    projectedPublic: retained.length,
    projectedPublishable: retained.filter((row) => row.G && row.V && row.S).length,
    files,
  };
}

function main() {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { out: { type: "string" }, backup: { type: "string" } },
  });
  require(positionals.length === 1 && values.out,
    "Usage: node scripts/renewal/build-batches.mjs audit.json --out <directory> [--backup targets.jsonl]");
  const audit = JSON.parse(readFileSync(positionals[0], "utf8"));
  const decisions = JSON.parse(readFileSync(join(root, "data/editorial/2026-12-renewal/merge.json"), "utf8"));
  const backup = values.backup && readFileSync(values.backup, "utf8").split("\n")
    .filter((line) => line.trim()).map((line) => JSON.parse(line));
  const { files, ...summary } = buildBatches(audit, decisions, backup);
  mkdirSync(values.out, { recursive: true, mode: 0o700 });
  for (const [name, sql] of Object.entries(files)) {
    writeFileSync(join(values.out, name), sql, { mode: 0o600 });
  }
  console.log(JSON.stringify({ ...summary, generated: Object.keys(files) }, null, 2));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main();
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
