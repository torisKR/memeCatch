"""Q2 QA crawler: fetch every sitemap URL (and extra seed paths), parse what the
04-qa-plan checks need, then GET every internal link found. No redirects are
followed automatically; 3xx targets are fetched once more and recorded.

usage: python3 -I crawl.py BASE SITEMAP_XML OUT_DIR [extra paths...]
"""
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import urljoin, urlsplit, unquote

from bs4 import BeautifulSoup

UA = ("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 "
      "(KHTML, like Gecko) Chrome/131.0 Safari/537.36")
NS = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
XNS = "{http://www.w3.org/1999/xhtml}"
WORKERS = 4


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "text/html,*/*"})
    start = time.perf_counter()
    try:
        resp = OPENER.open(req, timeout=60)
        status, headers = resp.status, resp.headers
        first = resp.read(1)
        ttfb = time.perf_counter() - start
        body = first + resp.read()
    except urllib.error.HTTPError as err:
        status, headers = err.code, err.headers
        ttfb = time.perf_counter() - start
        body = err.read()
    total = time.perf_counter() - start
    return {
        "url": url,
        "status": status,
        "location": headers.get("Location"),
        "content_type": headers.get("Content-Type"),
        "x_robots": headers.get("X-Robots-Tag"),
        "ttfb": round(ttfb, 4),
        "total": round(total, 4),
        "bytes": len(body),
    }, body


def sitemap_entries(path):
    root = ET.parse(path).getroot()
    out = []
    for node in root.iter(NS + "url"):
        loc = node.find(NS + "loc").text
        lastmod = node.find(NS + "lastmod")
        alts = {a.get("hreflang"): a.get("href") for a in node.iter(XNS + "link")}
        out.append({"loc": loc, "lastmod": lastmod.text if lastmod is not None else None, "alternates": alts})
    return out


def parse(base, url, html):
    soup = BeautifulSoup(html, "lxml")
    head = soup.head or soup
    robots = [m.get("content", "") for m in head.find_all("meta", attrs={"name": "robots"})]
    canon = head.find("link", rel="canonical")
    alts = {l.get("hreflang"): l.get("href") for l in head.find_all("link", rel="alternate") if l.get("hreflang")}
    og = head.find("meta", property="og:image")
    lds = []
    for sc in soup.find_all("script", type="application/ld+json"):
        try:
            lds.append(json.loads(sc.string or ""))
        except ValueError:
            lds.append({"_invalid": (sc.string or "")[:200]})
    main = soup.find("main")
    links = set()
    host = urlsplit(base).netloc
    for a in soup.find_all("a", href=True):
        href = a["href"].strip()
        if href.startswith(("mailto:", "tel:", "javascript:", "#")):
            continue
        absu = urljoin(url, href)
        parts = urlsplit(absu)
        if parts.netloc != host:
            continue
        links.add(parts.path + (("?" + parts.query) if parts.query else ""))
    main_links = set()
    if main:
        for a in main.find_all("a", href=True):
            parts = urlsplit(urljoin(url, a["href"].strip()))
            if parts.netloc == host:
                main_links.add(parts.path + (("?" + parts.query) if parts.query else ""))
    rec = {
        "lang": (soup.html or {}).get("lang") if soup.html else None,
        "title": soup.title.get_text(strip=True) if soup.title else None,
        "h1": [h.get_text(" ", strip=True) for h in soup.find_all("h1")],
        "headings": [int(h.name[1]) for h in soup.find_all(["h1", "h2", "h3", "h4", "h5", "h6"])],
        "robots": robots,
        "canonical": canon.get("href") if canon else None,
        "hreflang": alts,
        "og_image": og.get("content") if og else None,
        "jsonld": lds,
        "main_data_ads": main.get("data-ads") if main else None,
        "has_adsbygoogle_script": "adsbygoogle.js" in html,
        "ad_slots": [d.get("data-ad-placement") for d in soup.select("div.ad-slot")],
        "links": sorted(links),
        "main_links": sorted(main_links),
    }
    return rec


def cache_path(out, url):
    return os.path.join(out, "html", hashlib.sha1(url.encode()).hexdigest() + ".html")


def crawl_one(base, out, url):
    meta, body = fetch(url)
    html = body.decode("utf-8", "replace")
    if meta["status"] == 200 and (meta["content_type"] or "").startswith("text/html"):
        with open(cache_path(out, url), "w") as fh:
            fh.write(html)
        meta.update(parse(base, url, html))
    return meta


def main():
    base, sitemap, out, *extra = sys.argv[1:]
    os.makedirs(os.path.join(out, "html"), exist_ok=True)
    entries = sitemap_entries(sitemap)
    urls = [e["loc"] for e in entries] + [urljoin(base + "/", p.lstrip("/")) for p in extra]
    urls = list(dict.fromkeys(urls))
    with ThreadPoolExecutor(WORKERS) as pool:
        pages = list(pool.map(lambda u: crawl_one(base, out, u), urls))
    seen = {urlsplit(p["url"]).path + (("?" + urlsplit(p["url"]).query) if urlsplit(p["url"]).query else "") for p in pages}
    linked = sorted({l for p in pages for l in p.get("links", [])} - seen)
    with ThreadPoolExecutor(WORKERS) as pool:
        link_checks = list(pool.map(lambda path: fetch(base + path)[0], linked))
    # one more hop for redirects
    for rec in link_checks + pages:
        if rec["status"] in (301, 302, 303, 307, 308) and rec.get("location"):
            target = urljoin(rec["url"], rec["location"])
            rec["final"] = fetch(target)[0]
    json.dump({"base": base, "sitemap": entries, "pages": pages, "link_checks": link_checks},
              open(os.path.join(out, "crawl.json"), "w"), ensure_ascii=False)
    print("pages", len(pages), "links", len(link_checks))


if __name__ == "__main__":
    main()
