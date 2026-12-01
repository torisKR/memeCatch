#!/usr/bin/env python3
"""Flag publish candidates whose normalized title/alias equals or contains another meme's title (approved or also being published)."""
import re, sys
rows = [l.rstrip("\n").split("|") for l in open(sys.argv[1]) if l.strip()]
publish = set(sys.argv[2:])
norm = lambda s: re.sub(r"[\s\W_]+", "", (s or "").lower())
info = {r[0]: r for r in rows}
names = {r[0]: {n for n in [norm(r[2]), *[norm(a) for a in r[3].split(" / ")]] if len(n) >= 2} for r in rows}
for sid in sorted(publish):
    mine = names[sid]
    hits = []
    for other, theirs in names.items():
        if other == sid or not (info[other][1] in ("approved", "limited") or other in publish):
            continue
        if any(a == b or (len(a) >= 3 and len(b) >= 3 and (a in b or b in a)) for a in mine for b in theirs):
            hits.append(f"{other}:{info[other][2]}({info[other][1]})")
    if hits:
        print(sid, info[sid][2], "->", "; ".join(hits))
