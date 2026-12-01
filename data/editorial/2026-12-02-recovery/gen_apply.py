#!/usr/bin/env python3
"""Build guarded apply SQL for the 2026-12-02 recovery from checked agent outputs.

  python3 gen_apply.py videos  <candidates.json>...                 > videos.apply.sql
  python3 gen_apply.py backup  <edits.json>...                      > text.backup.sql
  python3 gen_apply.py text    <current.jsonl> <edits.json>...      > text.apply.sql
  python3 gen_apply.py publish <short_id>...                        > publish.apply.sql

videos: one official HD video per meme becomes the representative embed (old
representative flags are cleared and echoed for rollback) and is also listed as
the meme's original source. text: replaces explainer fields only when the row
still holds the text the agent read (md5 guard), adds new sources. publish:
(pending ->) fact_checking -> rights_checking -> approved, one step at a time.
Every script is one transaction, skips house_original, and aborts on any count
mismatch. Each prints a receipt CSV on stdout for rollback.
"""
import hashlib
import json
import sys

ROLE_CAPTION = {"original": "원본", "official_reupload": "공식 클립", "earliest_known": "최초 공개", "usage_example": "보도"}


def q(value):
    """Dollar-quoted SQL literal that can't be broken by the value."""
    text = "" if value is None else str(value)
    tag = "v"
    while f"${tag}$" in text:
        tag += "x"
    return f"${tag}${text}${tag}$"


def header(name):
    return f"\\set ON_ERROR_STOP on\n\\set QUIET on\nbegin;\nset local lock_timeout = '15s';\n-- {name}\n"


def videos(paths):
    rows = []
    for path in paths:
        data = json.load(open(path))
        for result in data["results"]:
            if result["decision"] != "found":
                continue
            c = result["candidates"][0]
            shorts = c["platform"] == "youtube_shorts"
            url = (f"https://www.youtube.com/shorts/{c['external_id']}" if shorts
                   else f"https://www.youtube.com/watch?v={c['external_id']}")
            rows.append((result["short_id"], c["external_id"], "YouTube Shorts" if shorts else "YouTube", url,
                         f"{c['channel_name'].strip()} · {ROLE_CAPTION[c['source_role']]}", c["title"], c["channel_name"].strip(),
                         c["source_role"]))
    ids = [r[0] for r in rows]
    if len(ids) != len(set(ids)):
        sys.exit("duplicate short_id across candidate files")
    values = ",\n".join("  (" + ", ".join(q(v) for v in r) + ")" for r in rows)
    print(header(f"recovery videos: {len(rows)} memes"))
    print(f"""create temp table rv_values (short_id text, content_id text, platform text, url text, caption text, title text, channel text, role text) on commit preserve rows;
insert into rv_values values
{values};
create temp table rv_expected on commit preserve rows as
  select m.id as meme_id, v.* from rv_values v join public.memes m on m.short_id = v.short_id
   where m.origin_kind is distinct from 'house_original'
     and not exists (select 1 from public.meme_contents c where c.meme_id = m.id and c.content_id = v.content_id);
create temp table rv_receipt (kind text, id uuid, short_id text) on commit preserve rows;
with old as (
  update public.meme_contents c set is_representative = false
    from rv_expected e where c.meme_id = e.meme_id and c.is_representative is true
  returning c.id, e.short_id)
insert into rv_receipt select 'unrep', id, short_id from old;
with ins as (
  insert into public.meme_contents (meme_id, type, platform, content_id, url, thumbnail_url, caption, is_representative, availability, moderation_status)
  select e.meme_id, 'embed', e.platform, e.content_id, e.url, 'https://i.ytimg.com/vi/' || e.content_id || '/hqdefault.jpg',
         e.caption, true, 'live', 'approved' from rv_expected e
  returning id, meme_id)
insert into rv_receipt select 'content', ins.id, e.short_id from ins join rv_expected e on e.meme_id = ins.meme_id;
with ins as (
  insert into public.meme_sources (meme_id, platform, source_url, title, creator_name, copyright_status, source_role, rights_basis)
  select e.meme_id, e.platform, e.url, e.title, e.channel, 'embeddable', case when e.role = 'usage_example' then 'usage_example' else 'original' end, 'official_embed'
    from rv_expected e
   where not exists (select 1 from public.meme_sources s where s.meme_id = e.meme_id and s.source_url = e.url)
  returning id, meme_id)
insert into rv_receipt select 'source', ins.id, e.short_id from ins join rv_expected e on e.meme_id = ins.meme_id;
do $post$ declare n int; expected int; begin
  select count(*) into expected from rv_expected;
  select count(*) into n from rv_receipt where kind = 'content';
  if n <> expected or n > {len(rows)} then raise exception 'recovery videos: inserted %, expected %', n, expected; end if;
  raise notice 'recovery videos: % of {len(rows)} inserted', n;
end $post$;
commit;
\\copy (select kind, id, short_id from rv_receipt order by short_id, kind) to stdout with (format csv, header)""")


def md5(text):
    return hashlib.md5((text or "").encode()).hexdigest()


def text(current_path, paths):
    current = {}
    for line in open(current_path):
        row = json.loads(line)
        current[row["short_id"]] = row
    edits = []
    for path in paths:
        edits += [e for e in json.load(open(path))["edits"] if e["decision"] == "edit"]
    print(header(f"recovery text: {len(edits)} memes"))
    print("create temp table rt_receipt (kind text, id uuid, short_id text) on commit preserve rows;")
    for e in edits:
        sid, f, cur = e["short_id"], e["fields"], current[e["short_id"]]
        merged = list(dict.fromkeys([*(cur["aliases"] or []), *(f.get("aliases") or [])]))
        alias_sql = "array[" + ", ".join(q(a) for a in merged) + "]::text[]" if merged else "'{}'::text[]"
        print(f"""do $t$ declare n int; begin
  update public.memes m set summary = {q(f['summary'])}, description = {q(f['description'])}, origin = {q(f['origin'])},
         usage_note = {q(f['usage_note'])}, caution = {q(f['caution'])},
         usage_examples = {q(json.dumps(f['usage_examples'], ensure_ascii=False))}::jsonb, aliases = {alias_sql}, content_reviewed_at = now()
   where m.short_id = {q(sid)} and m.origin_kind is distinct from 'house_original'
     and md5(coalesce(m.description, '')) = {q(md5(cur['description']))};
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'text {sid}: expected 1 row, got %', n; end if;
end $t$;
insert into rt_receipt select 'text', m.id, m.short_id from public.memes m where m.short_id = {q(sid)};""")
        for s in e.get("new_sources") or []:
            print(f"""with ins as (insert into public.meme_sources (meme_id, platform, source_url, title, creator_name, source_role, rights_basis)
  select m.id, 'Web', {q(s['url'])}, {q(s['title'])}, {q(s['publisher'])}, 'secondary_reference', 'link_only' from public.memes m
   where m.short_id = {q(sid)} and m.origin_kind is distinct from 'house_original'
     and not exists (select 1 from public.meme_sources x where x.meme_id = m.id and lower(btrim(x.source_url)) = lower({q(s['url'])}))
  returning id) insert into rt_receipt select 'source', id, {q(sid)} from ins;""")
    print("commit;\n\\copy (select kind, id, short_id from rt_receipt order by short_id, kind) to stdout with (format csv, header)")


def backup(paths):
    """Read-only: current text of every edited meme, as JSON lines, for rollback."""
    ids = []
    for path in paths:
        ids += [e["short_id"] for e in json.load(open(path))["edits"] if e["decision"] == "edit"]
    arr = "array[" + ", ".join(q(i) for i in ids) + "]"
    print(f"""\\copy (select json_build_object('short_id', short_id, 'summary', summary, 'description', description, 'origin', origin, 'usage_note', usage_note, 'caution', caution, 'usage_examples', usage_examples, 'aliases', aliases, 'content_reviewed_at', content_reviewed_at) from public.memes where short_id = any({arr}) order by short_id) to stdout""")


def publish(ids):
    arr = "array[" + ", ".join(q(i) for i in ids) + "]"
    print(header(f"recovery publish: {len(ids)} memes"))
    print(f"""create temp table rp_receipt (id uuid, short_id text, from_status text) on commit preserve rows;
insert into rp_receipt select id, short_id, moderation_status::text from public.memes
 where short_id = any({arr}) and moderation_status in ('pending', 'fact_checking') and origin_kind is distinct from 'house_original';
update public.memes m set moderation_status = 'fact_checking' from rp_receipt r where m.id = r.id and r.from_status = 'pending';
update public.memes m set moderation_status = 'rights_checking' from rp_receipt r where m.id = r.id;
update public.memes m set moderation_status = 'approved' from rp_receipt r where m.id = r.id;
do $post$ declare n int; begin
  select count(*) into n from public.memes m join rp_receipt r on r.id = m.id where m.moderation_status = 'approved';
  if n <> (select count(*) from rp_receipt) then raise exception 'publish: % approved of %', n, (select count(*) from rp_receipt); end if;
  raise notice 'publish: % of {len(ids)} approved', n;
end $post$;
commit;
\\copy (select id, short_id, from_status from rp_receipt order by short_id) to stdout with (format csv, header)""")


if __name__ == "__main__":
    mode, args = sys.argv[1], sys.argv[2:]
    if mode == "videos":
        videos(args)
    elif mode == "text":
        text(args[0], args[1:])
    elif mode == "backup":
        backup(args)
    elif mode == "publish":
        publish(args)
    else:
        sys.exit(__doc__)
