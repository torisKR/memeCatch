#!/usr/bin/env python3
"""Validate agent translations and print guarded upsert SQL.

  python3 gen_tr.py check  need.jsonl taken-slugs.txt out*.json
  python3 gen_tr.py sql    need.jsonl taken-slugs.txt out*.json > apply.sql

Writes status 'machine' (editor review queue), source_updated_at = the meme's
updated_at. Inserts missing rows; overwrites a row only while it is 'stale'.
Never touches 'machine' or 'reviewed' rows. One transaction, count-checked.
"""
import json, re, sys

SLUG = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
HANGUL = re.compile(r"[가-힣]")
u16 = lambda s: len((s or "").strip().encode("utf-16-le")) // 2

def load(argv):
    need = {}
    for line in open(argv[0]):
        r = json.loads(line)
        for loc in r["need"]:
            need[(r["short_id"], loc)] = r
    taken = {}
    for line in open(argv[1]):
        sid, loc, slug = line.rstrip("\n").split("|")
        taken[(loc, slug)] = sid
    rows = []
    for path in argv[2:]:
        rows += json.load(open(path))["translations"]
    return need, taken, rows

def problems(need, taken, rows):
    out, seen, slugs = [], set(), {}
    for t in rows:
        key = (t["short_id"], t["locale"])
        if key not in need: out.append(f"{key}: not needed"); continue
        if key in seen: out.append(f"{key}: repeated")
        seen.add(key)
        src = need[key]
        for f in ("title", "summary", "description", "origin"):
            if not (t.get(f) or "").strip(): out.append(f"{key}: empty {f}")
        existing = (src.get("existing_slugs") or {}).get(t["locale"])
        if existing and t["localized_slug"] != existing: out.append(f"{key}: slug must stay {existing}")
        if not existing and (not SLUG.match(t["localized_slug"]) or len(t["localized_slug"]) > 100): out.append(f"{key}: bad slug {t['localized_slug']}")
        owner = taken.get((t["locale"], t["localized_slug"]))
        if owner and owner != t["short_id"]: out.append(f"{key}: slug taken by {owner}")
        if (t["locale"], t["localized_slug"]) in slugs: out.append(f"{key}: slug repeated in batch")
        slugs[(t["locale"], t["localized_slug"])] = t["short_id"]
        ex = sum(u16(e.get("situation")) + u16(e.get("text")) for e in t.get("usage_examples") or [] if u16(e.get("situation")) and u16(e.get("text")))
        prose = u16(t["description"]) + u16(t["origin"]) + (u16(t.get("usage_note")) if u16(t.get("usage_note")) >= 40 else 0) \
              + (u16(t.get("caution")) if u16(t.get("caution")) >= 40 else 0) + ex
        if prose < 250: print(f"warn {key}: prose {prose} < 250 (stored, not indexable)", file=sys.stderr)
        body = t["description"] + t["origin"]
        if len(HANGUL.findall(body)) > 0.25 * len(body): out.append(f"{key}: mostly Hangul")
        if bool((src.get("usage_note") or "").strip()) != bool((t.get("usage_note") or "").strip()): out.append(f"{key}: usage_note presence differs")
        if bool((src.get("caution") or "").strip()) != bool((t.get("caution") or "").strip()): out.append(f"{key}: caution presence differs")
    for key in need:
        if key not in seen: out.append(f"{key}: missing")
    return out

def q(v):
    v = "" if v is None else str(v); tag = "t"
    while f"${tag}$" in v: tag += "x"
    return f"${tag}${v}${tag}$"

def sql(rows):
    vals = ",\n".join("  (" + ", ".join([q(t["short_id"]), q(t["locale"]), q(t["localized_slug"]), q(t["title"]), q(t["summary"]),
        q(t["description"]), q(t["origin"]), q(t.get("usage_note") or None) if (t.get("usage_note") or "").strip() else "null",
        q(t.get("caution")) if (t.get("caution") or "").strip() else "null",
        "array[" + ", ".join(q(a) for a in t.get("aliases") or []) + "]::text[]",
        q(json.dumps(t.get("usage_examples") or [], ensure_ascii=False)) + "::jsonb"]) + ")" for t in rows)
    n = len(rows)
    return f"""\\set ON_ERROR_STOP on
\\set QUIET on
begin;
set local lock_timeout = '15s';
create temp table tr_values (short_id text, locale text, localized_slug text, title text, summary text, description text, origin text,
  usage_note text, caution text, aliases text[], usage_examples jsonb) on commit preserve rows;
insert into tr_values values
{vals};
create temp table tr_receipt (meme_id uuid, short_id text, locale text, was text) on commit preserve rows;
insert into tr_receipt select m.id, v.short_id, v.locale, coalesce(t.status, 'none')
  from tr_values v join public.memes m on m.short_id = v.short_id
  left join public.meme_translations t on t.meme_id = m.id and t.locale = v.locale
 where t.status is null or t.status = 'stale';
insert into public.meme_translations (meme_id, locale, localized_slug, title, summary, description, origin, usage_note, caution, aliases,
  usage_examples, status, source_updated_at, provider, model, prompt_version, translated_at, reviewed_at, reviewed_by)
select m.id, v.locale, v.localized_slug, v.title, v.summary, v.description, v.origin, v.usage_note, v.caution, v.aliases, v.usage_examples,
       'machine', m.updated_at, 'claude', 'claude-opus-5-5', 1, now(), null, null
  from tr_values v join public.memes m on m.short_id = v.short_id
  join tr_receipt r on r.short_id = v.short_id and r.locale = v.locale
on conflict (meme_id, locale) do update set localized_slug = excluded.localized_slug, title = excluded.title, summary = excluded.summary,
  description = excluded.description, origin = excluded.origin, usage_note = excluded.usage_note, caution = excluded.caution,
  aliases = excluded.aliases, usage_examples = excluded.usage_examples, status = 'machine', source_updated_at = excluded.source_updated_at,
  provider = excluded.provider, model = excluded.model, prompt_version = excluded.prompt_version, translated_at = now(),
  reviewed_at = null, reviewed_by = null
 where public.meme_translations.status = 'stale';
do $post$ declare n int; begin
  select count(*) into n from public.meme_translations t join tr_receipt r on r.meme_id = t.meme_id and r.locale = t.locale where t.status = 'machine';
  if n <> (select count(*) from tr_receipt) or n <> {n} then raise exception 'translations: % machine of % receipt, expected {n}', n, (select count(*) from tr_receipt); end if;
  raise notice 'translations: % written', n;
end $post$;
commit;
\\copy (select short_id, locale, was from tr_receipt order by short_id, locale) to stdout with (format csv, header)"""

if __name__ == "__main__":
    mode, argv = sys.argv[1], sys.argv[2:]
    need, taken, rows = load(argv)
    errs = problems(need, taken, rows)
    if mode == "check":
        print("\n".join(errs) or "ok"); print(f"rows {len(rows)} need {len(need)}", file=sys.stderr); sys.exit(1 if errs else 0)
    if errs: sys.exit("refusing: " + "; ".join(errs[:5]))
    print(sql(rows))
