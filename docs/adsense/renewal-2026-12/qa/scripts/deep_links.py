"""Second level: parse every 200 HTML page reached by an internal link (not in the sitemap) and record its links."""
import json, sys, urllib.request
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, sys.argv[2])
import crawl
d = sys.argv[1]
C = json.load(open(f"{d}/crawl.json"))
targets = [c["url"] for c in C["link_checks"] if c["status"] == 200 and (c.get("content_type") or "").startswith("text/html") and "/auth/" not in c["url"]]
def one(u):
    meta, body = crawl.fetch(u)
    return {"url": u, "links": crawl.parse(C["base"], u, body.decode("utf-8", "replace"))["links"]} if meta["status"] == 200 else {"url": u, "links": []}
with ThreadPoolExecutor(4) as pool:
    out = list(pool.map(one, targets))
json.dump(out, open(f"{d}/deep_links.json", "w"), ensure_ascii=False)
print(len(out))
