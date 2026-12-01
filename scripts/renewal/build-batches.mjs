import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const applyOrder = ["B5", "B3", "B4", "B1", "B2"];
// B1 1,800 (coordinator delegation 2026-12-01, 07-release-runbook.md §3): the
// QA snapshot's 1,648 memes without a video plus the 129 the video audit
// leaves without one after the 42 alternatives = 1,777. Without the
// alternatives it is 1,819, over the cap, so skipping that step fails closed.
const limits = { B1: 1800, B2: 2200, B3: 200, B4: 100, B5: 60 };
const header = `\\set ON_ERROR_STOP on
set local lock_timeout = '15s';
set local statement_timeout = '5min';
set local standard_conforming_strings = on;
set local timezone = 'UTC';
`;
const uuid = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;
const publicStatuses = new Set(["approved", "limited"]);
const notHouse = "m.origin_kind is distinct from 'house_original'";
const videoAuditPath = "data/editorial/2026-12-renewal/video-audit.json";
const videoIdSql = readFileSync(join(root, "server/src/pages/youtube_video_id.sql"), "utf8");

function video(excluded) {
  const ids = `array[${excluded.map(literal).join(",")}]::text[]`;
  return `select 1 from public.meme_contents c
        cross join lateral (${videoIdSql}) locator(id)
       where c.meme_id = m.id and c.moderation_status = 'approved'
         and c.availability in ('live','unchecked')
         and lower(c.platform) in ('youtube','youtube_shorts','youtube shorts')
         and c.type in ('video','embed')
         and locator.id is not null and locator.id <> all(${ids})`;
}

function excludedVideos(audit) {
  const key = /^youtube:[A-Za-z0-9_-]{11}$/;
  const object = (value) => value && typeof value === "object" && !Array.isArray(value);
  const text = (value) => typeof value === "string" && value.trim().length > 0;
  require(audit.version === 1 && (audit.checked_at === null || /^\d{4}-\d{2}-\d{2}$/.test(audit.checked_at)) &&
    object(audit.excluded) && object(audit.titles), "Invalid video audit file");
  require(Object.entries(audit.excluded).every(([name, reason]) => key.test(name) && text(reason)) &&
    Object.entries(audit.titles).every(([name, value]) => key.test(name) && text(value?.title) && text(value?.channel)),
  "Invalid video audit entry");
  return Object.keys(audit.excluded).map((key) => key.slice("youtube:".length)).sort();
}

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

function block(body, declarations = "n int;") {
  let tag = "$renewal$";
  for (let n = 1; body.includes(tag); n++) tag = `$renewal_${n}$`;
  return `do ${tag} declare ${declarations} begin
${body}
end ${tag};
`;
}

const receiptTable = "create temp table renewal_receipt (entry jsonb not null);\n";
const receiptCopy = "with (format csv, delimiter E'\\x01', quote E'\\x02')";
const applyHeader = header + receiptTable;
const applyFooter = `\\copy (select entry from renewal_receipt order by entry->'meme'->>'id') to stdout ${receiptCopy}\n`;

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
    if (winner) {
      require(winner.action === "keep", `Merge winner ${winnerId} is assigned to ${winner.action}`);
      require(winner.G && winner.V && winner.S, `Merge winner ${winnerId} fails the publication gate`);
    }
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

function applyStatus(batch, rows, excluded = []) {
  const condition = statusCondition(rows);
  const recheck = batch === "B1" ? `\n     and not exists (${video(excluded)})` : "";
  return applyHeader + block(`${totalSql(batch, condition, rows.length)}
  with changed as (
    update public.memes m set moderation_status = 'fact_checking'
     where ${condition}${recheck}
    returning to_jsonb(m) as meme,
      case when m.id = any(${ids(rows.filter((row) => row.status === "limited").map((row) => row.id))})
           then 'limited' else 'approved' end as status
  )
  insert into renewal_receipt select jsonb_build_object('meme', meme, 'status', status) from changed;
${affected(batch, "apply", rows.length, batch === "B1")}`) + applyFooter;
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
    returning s.id, to_jsonb(s) as snapshot
  )
  select coalesce(array_agg(id order by id), '{}'::uuid[]),
         coalesce(jsonb_agg(snapshot order by id), '[]'::jsonb)
    into actual, moved_sources from moved;
  if actual <> ${ids(moved)} then
    raise exception 'B5 source rows differ from backup for %', ${literal(row.short_id)};
  end if;
  update public.memes m set aliases = array_append(m.aliases, ${literal(loser.title)})
   where m.id = ${literal(winner.id)} and m.moderation_status = ${literal(row.winner.status)}
     and ${notHouse} and not coalesce(${literal(loser.title)} = any(m.aliases), false);
${affected("B5", "append alias", Number(addsAlias))}
  with changed as (
    update public.memes m set moderation_status = 'fact_checking'
     where m.id = ${literal(loser.id)} and m.moderation_status = ${literal(row.status)} and ${notHouse}
    returning to_jsonb(m) as meme
  )
  insert into renewal_receipt
  select jsonb_build_object('meme', meme, 'status', ${literal(row.status)}, 'winner', ${literal(winner.id)},
    'winner_status', ${literal(row.winner.status)}, 'alias', ${literal(addsAlias ? loser.title : null)},
    'sources', moved_sources) from changed;
${affected("B5", "demote loser", 1)}`);
  return applyHeader + block(`${totalSql("B5", statusCondition(checked), checked.length)}
${statements.join("\n")}`, "n int; actual uuid[]; moved_sources jsonb;") + applyFooter;
}

function rollbackSql(batch, rows) {
  const mergeChecks = batch === "B5" ? `
    winner := (saved->>'winner')::uuid;
    added_alias := saved->>'alias';
    perform 1 from public.memes w
     where w.id = winner and w.origin_kind is distinct from 'house_original'
       and w.moderation_status::text = saved->>'winner_status'
       and (added_alias is null or cardinality(array_positions(w.aliases, added_alias)) = 1)
     for update;
    if not found then
      insert into renewal_conflicts values (saved->'meme'->>'short_id', 'winner changed');
      continue;
    end if;
    perform 1 from public.meme_sources s
     where exists (select 1 from jsonb_array_elements(saved->'sources') source
                    where s.id = (source->>'id')::uuid and to_jsonb(s) = source)
     order by s.id for update;
    get diagnostics n = row_count;
    if n <> jsonb_array_length(saved->'sources') then
      insert into renewal_conflicts values (saved->'meme'->>'short_id', 'moved source changed');
      continue;
    end if;` : "";
  const mergeWrites = batch === "B5" ? `
    update public.meme_sources s set meme_id = target
      from public.memes m
     where m.id = target and ${notHouse}
       and m.moderation_status::text = saved->>'status'
       and exists (select 1 from jsonb_array_elements(saved->'sources') source
                    where s.id = (source->>'id')::uuid and to_jsonb(s) = source);
${affected("B5", "rollback sources", "jsonb_array_length(saved->'sources')")}
    if added_alias is not null then
      update public.memes m set aliases = array_remove(m.aliases, added_alias)
       where m.id = winner and ${notHouse} and m.moderation_status::text = saved->>'winner_status';
${affected("B5", "rollback alias", 1)}
    end if;` : "";
  return header + receiptTable + `\\copy renewal_receipt from stdin ${receiptCopy}
create temp table renewal_conflicts (short_id text, reason text);
` + block(`
  for saved in select entry from renewal_receipt order by entry->'meme'->>'id' loop
    target := (saved->'meme'->>'id')::uuid;
    if not target = any(${ids(rows.map((row) => row.id))}) then
      raise exception '${batch} receipt mentions an unplanned target %', target;
    end if;
    perform 1 from public.memes m
     where m.id = target and ${notHouse} and m.moderation_status = 'fact_checking'
       and to_jsonb(m) = saved->'meme'
     for update;
    if not found then
      insert into renewal_conflicts values (saved->'meme'->>'short_id', 'demoted row changed');
      continue;
    end if;
${mergeChecks}
    update public.memes m set moderation_status = 'rights_checking'
     where m.id = target and ${notHouse} and m.moderation_status = 'fact_checking';
${affected(batch, "rollback rights checking", 1)}
    update public.memes m set moderation_status = (saved->>'status')::public.moderation_status
     where m.id = target and ${notHouse} and m.moderation_status = 'rights_checking';
${affected(batch, "rollback status", 1)}
    -- The publication transition fills a null date; restore it after that trigger.
    update public.memes m set published_at = (saved->'meme'->>'published_at')::timestamptz
     where m.id = target and ${notHouse} and m.moderation_status::text = saved->>'status'
       and m.published_at is distinct from (saved->'meme'->>'published_at')::timestamptz;
    perform 1 from public.memes m
     where m.id = target and m.published_at is not distinct from (saved->'meme'->>'published_at')::timestamptz;
${affected(batch, "rollback publication date", 1)}
${mergeWrites}
  end loop;`, "n int; saved jsonb; target uuid; winner uuid; added_alias text;") +
    `\\copy (select row_to_json(renewal_conflicts) from renewal_conflicts order by short_id) to stdout ${receiptCopy}\n`;
}

export function buildBatches(audit, decisions, backupRows, videoAudit = JSON.parse(readFileSync(join(root, videoAuditPath)))) {
  const targets = targetsFrom(audit, decisions);
  const excluded = excludedVideos(videoAudit);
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
      files[`${batch}.apply.sql`] = applyStatus(batch, targets[batch], excluded);
    }
    if (backup) files[`${batch}.rollback.sql`] = rollbackSql(batch, targets[batch]);
  }
  const retained = audit.memes.filter((row) => row.action === "keep" || row.action === "H");
  return {
    counts,
    projectedPublic: retained.length,
    projectedPublishable: retained.filter((row) => row.G && row.V && row.S).length,
    files,
  };
}

export function sha256(data) {
  return createHash("sha256").update(data).digest("hex");
}

export function checkedFile(dir, name, checksum) {
  const data = readFileSync(join(dir, name));
  require(sha256(data) === checksum, `Checksum mismatch: ${name}`);
  return data;
}

function main() {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { out: { type: "string" }, prepare: { type: "string" }, backup: { type: "string" } },
  });
  const prepare = Boolean(values.prepare);
  require(prepare
    ? positionals.length === 0 && values.backup && !values.out
    : positionals.length === 1 && values.out && !values.backup,
  "Usage: build-batches.mjs audit.json --out <new directory> | --prepare <run directory> --backup targets.jsonl");

  const dir = values.prepare ?? values.out;
  const manifest = prepare ? JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8")) : null;
  if (prepare) {
    require(manifest.phase === "planned", "Run is already prepared");
    for (const [name, checksum] of Object.entries(manifest.files)) checkedFile(dir, name, checksum);
  }
  const audit = prepare ? checkedFile(dir, "audit.json", manifest.files["audit.json"]) : readFileSync(positionals[0]);
  const decisions = prepare ? checkedFile(dir, "merge.json", manifest.files["merge.json"])
    : readFileSync(join(root, "data/editorial/2026-12-renewal/merge.json"));
  const videoAudit = prepare ? checkedFile(dir, "video-audit.json", manifest.files["video-audit.json"])
    : readFileSync(join(root, videoAuditPath));
  const backup = prepare ? readFileSync(values.backup) : null;
  const rows = backup?.toString("utf8").split("\n").filter((line) => line.trim()).map((line) => JSON.parse(line));
  const auditData = JSON.parse(audit);
  const videoAuditData = JSON.parse(videoAudit);
  if (auditData.video_audit_sha256 !== undefined || excludedVideos(videoAuditData).length > 0) {
    require(auditData.video_audit_sha256 === sha256(videoAudit), "Audit was taken with a different video-audit.json");
  }
  const { files, ...summary } = buildBatches(auditData, JSON.parse(decisions), rows, videoAuditData);
  if (prepare) {
    // Exclusive phase directory makes interrupted or concurrent preparation fail closed.
    mkdirSync(join(dir, "prepared"), { mode: 0o700 });
    files["targets.jsonl"] = backup;
  } else {
    mkdirSync(dir, { mode: 0o700 });
    files["audit.json"] = audit;
    files["merge.json"] = decisions;
    files["video-audit.json"] = videoAudit;
  }
  const prefix = prepare ? "prepared/" : "";
  const checksums = { ...manifest?.files };
  for (const [name, data] of Object.entries(files)) {
    writeFileSync(join(dir, prefix + name), data, { mode: 0o600, flag: "wx" });
    checksums[prefix + name] = sha256(data);
  }
  writeFileSync(join(dir, prefix + "manifest.json"), JSON.stringify({
    phase: prepare ? "prepared" : "planned",
    applyOrder,
    rollbackOrder: [...applyOrder].reverse(),
    files: checksums,
  }, null, 2) + "\n", { mode: 0o600, flag: "wx" });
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
