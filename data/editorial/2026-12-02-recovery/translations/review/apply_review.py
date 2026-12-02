#!/usr/bin/env python3
"""Turn second-pass reviews into guarded SQL: apply 'fixed' fields, then mark pass+fixed rows reviewed.

  python3 apply_review.py check  review.jsonl review*.json
  python3 apply_review.py sql    review.jsonl review*.json > review.apply.sql

Guards: only rows still 'machine' whose description md5 equals what the reviewer saw; slugs never change;
reviewed_by = the operator profile every earlier reviewed translation uses; source_updated_at = the meme's
updated_at. 'reject' rows stay 'machine'. One transaction, count-checked.
"""
import hashlib, json, sys

OPERATOR = "c7295ec1-1ca9-414d-a7e1-8f19005a90d0"
ALLOWED = {"title", "summary", "description", "origin", "usage_note", "caution", "aliases", "usage_examples"}
LIMIT = {"en": 120, "ja": 60, "zh": 60, "zh-tw": 60}
u16 = lambda s: len((s or "").strip().encode("utf-16-le")) // 2

def load(argv):
    seen = {}
    for line in open(argv[0]):
        r = json.loads(line)
        for t in r["translations"] or []:
            seen[(r["short_id"], t["locale"])] = t
    reviews = []
    for p in argv[1:]:
        reviews += json.load(open(p))["reviews"]
    return seen, reviews

def merged(t, rv):
    return {**t, **(rv.get("fields") or {})}

def problems(seen, reviews):
    out, keys = [], set()
    for rv in reviews:
        k = (rv["short_id"], rv["locale"])
        if k not in seen: out.append(f"{k}: unknown"); continue
        if k in keys: out.append(f"{k}: repeated")
        keys.add(k)
        if rv["verdict"] not in ("pass", "fixed", "reject"): out.append(f"{k}: verdict {rv['verdict']}")
        if rv["verdict"] == "fixed":
            f = rv.get("fields") or {}
            if not f or set(f) - ALLOWED: out.append(f"{k}: bad fields {sorted(f)}")
        if rv["verdict"] != "reject":
            m = merged(seen[k], rv)
            if u16(m["summary"]) > LIMIT[k[1]] + 10: out.append(f"{k}: summary {u16(m['summary'])}")
            for fld in ("title", "summary", "description", "origin"):
                if not (m.get(fld) or "").strip(): out.append(f"{k}: empty {fld}")
    for k in seen:
        if k not in keys: out.append(f"{k}: not reviewed")
    return out

def q(v):
    v = "" if v is None else str(v); tag = "r"
    while f"${tag}$" in v: tag += "x"
    return f"${tag}${v}${tag}$"

def lit(field, value):
    if field == "aliases": return "array[" + ", ".join(q(a) for a in value or []) + "]::text[]"
    if field == "usage_examples": return q(json.dumps(value or [], ensure_ascii=False)) + "::jsonb"
    if field in ("usage_note", "caution") and not (value or "").strip(): return "null"
    return q(value)

def sql(seen, reviews):
    lines = ["\\set ON_ERROR_STOP on", "\\set QUIET on", "begin;", "set local lock_timeout = '15s';",
             "create temp table rv_receipt (short_id text, locale text, verdict text) on commit preserve rows;"]
    ok = [rv for rv in reviews if rv["verdict"] != "reject"]
    for rv in ok:
        sid, loc = rv["short_id"], rv["locale"]
        md5 = hashlib.md5((seen[(sid, loc)]["description"] or "").encode()).hexdigest()
        sets = [f"{f} = {lit(f, v)}" for f, v in (rv.get("fields") or {}).items()]
        sets += ["status = 'reviewed'", "reviewed_at = now()", f"reviewed_by = '{OPERATOR}'::uuid", "source_updated_at = m.updated_at"]
        lines.append(f"""do $u$ declare n int; begin
  update public.meme_translations t set {', '.join(sets)} from public.memes m
   where m.id = t.meme_id and m.short_id = {q(sid)} and t.locale = {q(loc)} and t.status = 'machine' and md5(coalesce(t.description, '')) = '{md5}';
  get diagnostics n = row_count; if n <> 1 then raise exception 'review {sid} {loc}: %', n; end if;
end $u$;
insert into rv_receipt values ({q(sid)}, {q(loc)}, {q(rv['verdict'])});""")
    lines += [f"do $p$ begin if (select count(*) from rv_receipt) <> {len(ok)} then raise exception 'receipt %', (select count(*) from rv_receipt); end if; end $p$;",
              "commit;", "\\copy (select * from rv_receipt order by short_id, locale) to stdout with (format csv, header)"]
    return "\n".join(lines)

if __name__ == "__main__":
    mode, argv = sys.argv[1], sys.argv[2:]
    seen, reviews = load(argv)
    errs = problems(seen, reviews)
    if mode == "check":
        from collections import Counter
        print(Counter(rv["verdict"] for rv in reviews)); print("\n".join(errs) or "ok"); sys.exit(1 if errs else 0)
    if errs: sys.exit("refusing: " + "; ".join(errs[:5]))
    print(sql(seen, reviews))
