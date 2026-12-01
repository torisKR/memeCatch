#!/usr/bin/env python3
"""Approximate the server's is_publishable (content_depth.rs) for hidden memes.
stdin: JSON lines from the depth export query; argv[1]: video-audit.json. Prints short_id, G, V, S, prose, score."""
import json, sys
from urllib.parse import urlsplit

audit = json.load(open(sys.argv[1]))["excluded"]
L = lambda s: len((s or "").strip().encode("utf-16-le")) // 2

def examples(v):
    n = c = 0
    for it in (v or []):
        if isinstance(it, dict) and L(it.get("situation")) and L(it.get("text")):
            n += 1; c += L(it["situation"]) + L(it["text"])
    return n, c

def yt_id(url, cid):
    import re
    for p in (r"youtu\.be/([A-Za-z0-9_-]{11})", r"youtube\.com/(?:shorts|embed)/([A-Za-z0-9_-]{11})", r"[?&]v=([A-Za-z0-9_-]{11})"):
        m = re.search(p, url or "")
        if m: return m.group(1)
    return cid if cid and re.fullmatch(r"[A-Za-z0-9_-]{11}", cid) else None

for line in sys.stdin:
    r = json.loads(line)
    renderable = [c for c in r["contents"] or [] if c["availability"] not in ("dead", "region_blocked") and c["moderation_status"] == "approved"]
    V = any((c["platform"] or "").lower() in ("youtube", "youtube shorts", "youtube_shorts") and c["type"] in ("video", "embed")
            and (i := yt_id(c["url"], c["content_id"])) and f"youtube:{i}" not in audit for c in renderable)
    srcs = [s["source_url"].strip() for s in r["sources"] or [] if s["source_url"] and s.get("hidden_from_public") is not True]
    docs = set(); non_wiki = False
    for u in srcs:
        host = (urlsplit(u).hostname or "").lower()
        non_wiki |= not (host == "namu.wiki" or host.endswith(".wikipedia.org"))
        i = yt_id(u, None) if "youtu" in host else None
        docs.add(f"youtube:{i}" if i else u.split("#")[0].lower())
    S = non_wiki and len(docs) >= 2
    d, o, un, ca = L(r["description"]), L(r["origin"]), L(r["usage_note"]), L(r["caution"])
    en, ec = examples(r["usage_examples"])
    distinct = len({u.lower() for u in srcs})
    score = (3 if d >= 400 else 2 if d >= 250 else 1 if d >= 150 else 0) + (2 if o >= 60 else 1 if o >= 30 else 0) \
        + min(en, 2) + min(distinct, 2) + (1 if renderable else 0) + (un >= 40) + (ca >= 40) + (r["tag_count"] >= 3)
    prose = d + o + (un if un >= 40 else 0) + (ca if ca >= 40 else 0) + ec
    G = prose >= 250 and score >= 5
    print(json.dumps({"short_id": r["short_id"], "title": r["title"], "status": r["status"], "G": G, "V": V, "S": S, "prose": prose, "score": score}, ensure_ascii=False))
