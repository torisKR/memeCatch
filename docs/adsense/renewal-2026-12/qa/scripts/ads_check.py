"""Q2 QA A-AD checks on the ADS_LOADER=on ADS_SLOTS=on server.

usage: python3 -I ads_check.py BASE SITEMAP_XML OUT_JSON [extra paths...]
"""
import collections
import json
import re
import sys
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import unquote, urlsplit

from bs4 import BeautifulSoup

import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from crawl import sitemap_entries  # noqa: E402

CTA = ["클릭", "눌러", "후원", "도와", "→", "↓", "▼"]
LIMITS = {"detail": 2, "weekly_issue": 2, "guide": 3, "home": 1, "work": 1}


def kind(path):
    segs = [s for s in path.split("/") if s]
    if not segs:
        return "home"
    if segs[0] in ("en", "ja", "zh", "zh-tw"):
        return "foreign"
    if segs[0] == "memes" and len(segs) >= 2:
        return "detail"
    if segs[0] == "weekly" and len(segs) == 2:
        return "weekly_issue"
    if segs[0] == "guides" and len(segs) == 2:
        return "guide"
    if segs[0] == "works" and len(segs) == 2:
        return "work"
    return "/" + segs[0]


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 Chrome/131.0"})
    try:
        r = urllib.request.urlopen(req, timeout=60)
        return r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")


def check(url):
    status, html = get(url)
    soup = BeautifulSoup(html, "lxml")
    for t in soup(["script", "style", "template", "noscript"]):
        t.decompose()
    tag = soup.find("html")
    path = unquote(urlsplit(url).path) or "/"
    rec = {"url": url, "path": path, "kind": kind(path), "status": status,
           "loader": bool(tag and tag.get("data-ads")), "slots": []}
    main = soup.find("main")
    if not main:
        return rec
    text = main.get_text(" ")
    flat = re.sub(r"\s+", " ", text)
    for slot in main.select("div.ad-slot"):
        label = slot.select_one(".ad-slot__label")
        # neighbours in document order inside main
        before = re.sub(r"\s+", " ", " ".join(s for s in slot.find_all_previous(string=True) if main in s.parents))[-200:] if False else ""
        prev_txt, nxt_txt = [], []
        for s in slot.find_all_previous(string=True):
            if main not in s.parents:
                break
            prev_txt.append(s)
            if sum(len(x) for x in prev_txt) > 400:
                break
        for s in slot.find_all_next(string=True):
            if main not in s.parents:
                break
            if slot in s.parents:
                continue
            nxt_txt.append(s)
            if sum(len(x) for x in nxt_txt) > 400:
                break
        before = re.sub(r"\s+", " ", " ".join(reversed(prev_txt))).strip()[-200:]
        after = re.sub(r"\s+", " ", " ".join(nxt_txt)).strip()[:200]
        prev_el = slot.find_previous_sibling()
        next_el = slot.find_next_sibling()
        rec["slots"].append({
            "placement": slot.get("data-ad-placement"),
            "label": label.get_text(strip=True) if label else None,
            "style": slot.get("style"),
            "cta_near": [w for w in CTA if w in before or w in after],
            "before": before[-80:],
            "after": after[:80],
            "prev": (prev_el.name, prev_el.get("data-detail-order") or prev_el.get("aria-label") or prev_el.get("id")) if prev_el else None,
            "next": (next_el.name, next_el.get("data-detail-order") or next_el.get("aria-label") or next_el.get("id")) if next_el else None,
        })
    order = [s.get("data-detail-order") or ("AD:" + s.get("data-ad-placement")) for s in main.select('[data-detail-order], div.ad-slot')]
    rec["order"] = order
    if "scene" in order:
        first_ad = next((i for i, o in enumerate(order) if o.startswith("AD:")), None)
        rec["sections_between_scene_and_ad"] = None if first_ad is None else len([o for o in order[order.index("scene") + 1:first_ad] if not o.startswith("AD:")])
    return rec


def main():
    base, sitemap, out, *extra = sys.argv[1:]
    urls = [e["loc"] for e in sitemap_entries(sitemap)] + [base + p for p in extra]
    urls = list(dict.fromkeys(urls))
    with ThreadPoolExecutor(4) as pool:
        recs = list(pool.map(check, urls))
    json.dump(recs, open(out, "w"), ensure_ascii=False)
    by_kind = collections.defaultdict(lambda: {"pages": 0, "loader": 0, "with_slots": 0, "max_slots": 0})
    over, cta, nolabel, between = [], [], [], collections.Counter()
    for r in recs:
        k = by_kind[r["kind"]]
        k["pages"] += 1
        k["loader"] += r["loader"]
        n = len(r["slots"])
        k["with_slots"] += n > 0
        k["max_slots"] = max(k["max_slots"], n)
        if n > LIMITS.get(r["kind"], 0):
            over.append((r["path"], n))
        for s in r["slots"]:
            if s["cta_near"]:
                cta.append((r["path"], s["placement"], s["cta_near"], s["before"][-40:], s["after"][:40]))
            if s["label"] != "광고":
                nolabel.append((r["path"], s["placement"]))
        if "sections_between_scene_and_ad" in r:
            between[r["sections_between_scene_and_ad"]] += 1
    print(json.dumps({"by_kind": by_kind, "over_limit": over, "cta_near": cta[:20], "cta_count": len(cta),
                      "no_label": nolabel, "sections_between_scene_and_first_ad": between,
                      "placements": collections.Counter(s["placement"] for r in recs for s in r["slots"]),
                      "neighbours": collections.Counter((str(s["prev"]), s["placement"], str(s["next"])) for r in recs for s in r["slots"]).most_common(20)},
                     ensure_ascii=False, indent=1, default=str))


if __name__ == "__main__":
    main()
