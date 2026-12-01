"""Q2 QA: checks over crawl.json + cached HTML + content audit JSON.

usage: python3 -I analyze.py CRAWL_DIR AUDIT_JSON OUT_JSON
"""
import collections
import datetime as dt
import hashlib
import json
import os
import re
import statistics
import sys
import unicodedata
from urllib.parse import unquote, urlsplit

from bs4 import BeautifulSoup

BANNED = [
    # 03 L1 removed_template_phrases_are_absent
    "메신저 시뮬레이션", "모범 용례", "트렌드 수명 분석", "실전 사용 제안", "이 판정의 근거",
    "어디서 써도 될까요", "로그인하면 밈캐치를 200%", "서지 확인 중", "근거 출처 준비 중", "이어서 읽을 밈",
    # Q2 task extras + 04 C-1
    "곧 열려요", "확인 전", "표본 적음", "0일 연속", "집계 중", "자동으로 모았어요", "아직 없어요", "기록 없음",
    "가져오고 있어요", "○○", "haven't been confirmed", "確認前", "尚未", "Coming soon", "TODO", "lorem",
]
FIXED9 = ["히딩크", "대장금 홍시맛", "얼마면 돼", "홍시맛이 나서", "리중딱", "봉숭아학당 그까이꺼", "너 T야?", "갈갈이 삼형제", "박지성"]
LOCALES = ("en", "ja", "zh", "zh-tw")
SENT_MIN = 10
DATE_ONLY = re.compile(r"^(수집 )?\d{4}년 \d{1,2}월 \d{1,2}일$")
HANGUL_RUN = re.compile(r"[가-힣][가-힣\s·,.!?'\"()\-~…]{8,}[가-힣]")


def norm_path(url):
    p = urlsplit(url)
    path = unicodedata.normalize("NFC", unquote(p.path)) or "/"
    return path + (("?" + unquote(p.query)) if p.query else "")


def cache_path(crawl_dir, url):
    return os.path.join(crawl_dir, "html", hashlib.sha1(url.encode()).hexdigest() + ".html")


def ts(value):
    if not value:
        return None
    t = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    return t.replace(microsecond=t.microsecond // 1000 * 1000)


def visible_soup(html):
    soup = BeautifulSoup(html, "lxml")
    for t in soup(["script", "style", "template", "noscript"]):
        t.decompose()
    return soup


def sentences(node):
    text = node.get_text("\n", strip=True)
    out = []
    for line in text.split("\n"):
        for s in re.split(r"(?<=[.!?。])\s+", line):
            s = re.sub(r"\s+", " ", s).strip()
            if len(s) >= SENT_MIN and not DATE_ONLY.match(s) and " " in s and (s[-1] in ".!?。다요" or len(s) >= 25):
                out.append(s)
    return out


def detail_metrics(html):
    soup = visible_soup(html)
    body_text = re.sub(r"\s+", "", soup.body.get_text(" ") if soup.body else "")
    main = soup.find("main")
    if main is None:
        return None
    main_len = len(re.sub(r"\s+", "", main.get_text(" ")))
    related = main.select_one('[data-detail-order="related"]')
    related_titles = []
    if related:
        related_titles = [a.get_text(" ", strip=True) for a in related.find_all("a")]
    rep_img = [i.get("src") for i in main.find_all("img") if "/api/media/meme-card-art/" in (i.get("src") or "")]
    for t in main.find_all(["nav", "aside", "form"]):
        t.decompose()
    for t in main.select('[data-detail-order="related"]'):
        t.decompose()
    content_len = len(re.sub(r"\s+", "", main.get_text(" ")))
    sents = sentences(main)
    counts = collections.Counter(sents)
    order = [s.get("data-detail-order") for s in soup.select("main [data-detail-order]")]
    return {
        "ratio_main": content_len / main_len if main_len else 0,
        "ratio_body": content_len / len(body_text) if body_text else 0,
        "max_repeat": max(counts.values()) if counts else 0,
        "repeats3": [s for s, n in counts.items() if n >= 3],
        "sentences": sorted(set(sents)),
        "related_titles": related_titles,
        "card_art": rep_img,
        "order": order,
    }


def ld_of(rec, kind):
    for item in rec.get("jsonld", []):
        items = item.get("@graph", [item]) if isinstance(item, dict) else []
        for it in items:
            if isinstance(it, dict) and it.get("@type") == kind:
                return it
    return None


def main():
    crawl_dir, audit_path, out_path = sys.argv[1:]
    crawl = json.load(open(os.path.join(crawl_dir, "crawl.json")))
    audit = json.load(open(audit_path))
    base = crawl["base"]
    memes = {m["short_id"]: m for m in audit["memes"]}
    keep = {k for k, m in memes.items() if m["action"] == "keep"}
    localized_ok = {(l["locale"], l["short_id"]) for l in audit["localized"] if l["passes"]}
    pages = crawl["pages"]
    by_url = {p["url"]: p for p in pages}
    sitemap = crawl["sitemap"]
    sm_locs = [e["loc"] for e in sitemap]
    sm_set = set(sm_locs)
    R = {}

    # E-1 / E-3 / E-11
    sm_pages = [by_url[u] for u in sm_locs]
    R["sitemap_urls"] = len(sm_locs)
    R["sitemap_status"] = collections.Counter(p["status"] for p in sm_pages)
    R["sitemap_noindex"] = [p["url"] for p in sm_pages if any("noindex" in r for r in p.get("robots", [])) or "noindex" in (p.get("x_robots") or "")]
    R["canonical_mismatch"] = [(p["url"], p.get("canonical")) for p in sm_pages if norm_path(p.get("canonical") or "") != norm_path(p["url"])]
    titles = collections.Counter(p.get("title") for p in sm_pages)
    R["title_dupes"] = {t: n for t, n in titles.items() if n > 1}
    R["h1_not_one"] = [(p["url"], len(p.get("h1", []))) for p in sm_pages if len(p.get("h1", [])) != 1]
    R["heading_skips"] = [p["url"] for p in sm_pages if any(b - a > 1 for a, b in zip(p.get("headings", []), p.get("headings", [])[1:]))]

    # groups
    def kind(url):
        segs = [unquote(s) for s in urlsplit(url).path.split("/") if s]
        loc = segs[0] if segs and segs[0] in LOCALES else "ko"
        rest = segs[1:] if loc != "ko" else segs
        return loc, rest

    ko_details, foreign_details = [], []
    for u in sm_locs:
        loc, rest = kind(u)
        if len(rest) == 2 and rest[0] == "memes":
            sid = rest[1].split("-")[0]
            (ko_details if loc == "ko" else foreign_details).append((u, loc, sid))
    R["ko_detail_count"] = len(ko_details)
    R["foreign_detail_count"] = collections.Counter(l for _, l, _ in foreign_details)
    ko_ids = [s for _, _, s in ko_details]
    R["ko_detail_not_keep"] = sorted(set(ko_ids) - keep)
    R["keep_not_in_sitemap"] = sorted(keep - set(ko_ids))
    R["ko_detail_dupe_ids"] = [s for s, n in collections.Counter(ko_ids).items() if n > 1]
    R["foreign_not_passing"] = [(u, l, s) for u, l, s in foreign_details if (l, s) not in localized_ok]
    R["foreign_parent_not_keep"] = [(u, s) for u, _, s in foreign_details if s not in keep]
    excluded = ("/news", "/community", "/rankings", "/quiz", "/studio", "/meme-cards", "/global", "/search")
    R["sitemap_excluded_present"] = [u for u in sm_locs if any(norm_path(u).startswith(x) for x in excluded) or "page=" in u]
    R["sitemap_has_weekly_issue"] = [u for u in sm_locs if re.search(r"/weekly/\d{4}-w\d{2}$", u)]
    R["sitemap_works"] = [u for u in sm_locs if "/works/" in u]

    # E-4 hreflang (sitemap both ways + html equals sitemap)
    alt_of = {e["loc"]: e["alternates"] for e in sitemap}
    hreflang_issues = []
    for e in sitemap:
        loc, alts = e["loc"], e["alternates"]
        mine = [k for k, v in alts.items() if v == loc and k != "x-default"]
        for lang, href in alts.items():
            if href == loc or lang == "x-default":
                continue
            if href not in sm_set:
                hreflang_issues.append((loc, lang, href, "target not in sitemap"))
                continue
            back = alt_of.get(href, {})
            if not any(back.get(m) == loc for m in mine):
                hreflang_issues.append((loc, lang, href, "no return link"))
        page = by_url[loc]
        if alts and {k: norm_path(v) for k, v in page.get("hreflang", {}).items()} != {k: norm_path(v) for k, v in alts.items()}:
            hreflang_issues.append((loc, "html", None, "html hreflang differs from sitemap"))
    R["hreflang_issues"] = hreflang_issues
    R["detail_xdefault_not_ko"] = [u for u, _, _ in ko_details if norm_path(alt_of[u].get("x-default", u)) != norm_path(u)]

    # E-5 dates for Korean details + sitemap lastmod
    date_issues, modified_present, lastmod_issues = [], 0, []
    for u, _, sid in ko_details:
        m = memes.get(sid)
        page = by_url[u]
        wp = ld_of(page, "WebPage") or {}
        pub, rev = ts(m["published_at"]), ts(m["content_reviewed_at"])
        expect_mod = rev if rev and pub and rev >= pub else None
        got_mod, got_pub = ts(wp.get("dateModified")), ts(wp.get("datePublished"))
        if got_mod:
            modified_present += 1
        if got_pub != pub:
            date_issues.append((sid, "datePublished", str(got_pub), str(pub)))
        if got_mod != expect_mod:
            date_issues.append((sid, "dateModified", str(got_mod), str(expect_mod)))
        if got_mod and got_pub and got_mod < got_pub:
            date_issues.append((sid, "modified<published", str(got_mod), str(got_pub)))
        lm = ts(next(e["lastmod"] for e in sitemap if e["loc"] == u))
        expect_lm = expect_mod or pub
        if lm != expect_lm:
            lastmod_issues.append((sid, str(lm), str(expect_lm)))
    R["date_issues"] = date_issues
    R["date_modified_present"] = modified_present
    R["lastmod_issues"] = lastmod_issues

    # S-3 / S-4 detail metrics
    metrics, cross = {}, collections.Counter()
    for u, _, sid in ko_details:
        dm = detail_metrics(open(cache_path(crawl_dir, u)).read())
        metrics[sid] = dm
        cross.update(dm["sentences"])
    ratios = [m["ratio_main"] for m in metrics.values()]
    ratios_body = [m["ratio_body"] for m in metrics.values()]
    R["ratio_main_median"] = statistics.median(ratios)
    R["ratio_main_p10"] = sorted(ratios)[len(ratios) // 10]
    R["ratio_body_median"] = statistics.median(ratios_body)
    R["docs_with_repeat3"] = {s: m["repeats3"] for s, m in metrics.items() if m["repeats3"]}
    shared3 = {s for s, n in cross.items() if n >= 3}
    total_sent = sum(len(m["sentences"]) for m in metrics.values())
    shared_sent = sum(1 for m in metrics.values() for s in m["sentences"] if s in shared3)
    R["cross_doc_shared3_ratio"] = shared_sent / total_sent if total_sent else 0
    R["cross_doc_top"] = [(s, n) for s, n in cross.most_common(25) if n >= 3]
    R["card_art_docs"] = {s: m["card_art"] for s, m in metrics.items() if m["card_art"]}
    rel_cards = [(s, t) for s, m in metrics.items() for t in m["related_titles"]]
    R["related_cards_total"] = len(rel_cards)
    R["related_docs"] = sum(1 for m in metrics.values() if m["related_titles"])
    R["related_fixed9"] = [(s, t) for s, t in rel_cards if any(f in t for f in FIXED9)]
    R["related_pairs"] = rel_cards
    R["block_orders"] = collections.Counter(tuple(m["order"]) for m in metrics.values()).most_common(12)
    R["og_card_art"] = [u for u, _, _ in ko_details if "meme-card-art" in (by_url[u].get("og_image") or "")]
    R["og_samples"] = [by_url[u].get("og_image") for u, _, _ in ko_details[:5]]

    # C-1 banned phrases across every crawled HTML page (visible text and raw)
    banned_vis, banned_raw = collections.defaultdict(list), collections.defaultdict(list)
    for p in pages:
        if p["status"] != 200 or "title" not in p:
            continue
        html = open(cache_path(crawl_dir, p["url"])).read()
        text = visible_soup(html).get_text(" ")
        for b in BANNED:
            if b in text:
                i = text.index(b)
                banned_vis[b].append((norm_path(p["url"]), re.sub(r"\s+", " ", text[max(0, i - 60): i + 60])))
            elif b in html:
                banned_raw[b].append(norm_path(p["url"]))
    R["banned_visible"] = {k: (len(v), v[:6]) for k, v in banned_vis.items()}
    R["banned_raw_only"] = {k: (len(v), v[:6]) for k, v in banned_raw.items()}

    # E-10 internal links + orphans
    status_of = {norm_path(p["url"]): p for p in pages}
    for c in crawl["link_checks"]:
        status_of.setdefault(norm_path(c["url"]), c)
    link_status = collections.Counter(c["status"] for c in crawl["link_checks"])
    R["link_status"] = link_status
    R["link_404"] = [norm_path(c["url"]) for c in crawl["link_checks"] if c["status"] == 404]
    R["link_5xx"] = [norm_path(c["url"]) for c in crawl["link_checks"] if c["status"] >= 500]
    R["link_redirect_bad_final"] = [(norm_path(c["url"]), c["status"], c.get("final", {}).get("status")) for c in crawl["link_checks"]
                                    if c["status"] in (301, 302, 307, 308) and c.get("final", {}).get("status") != 200]
    inbound = collections.Counter()
    for p in pages:
        for l in set(p.get("links", [])):
            if norm_path(base + l) != norm_path(p["url"]):
                inbound[norm_path(base + l)] += 1
    R["orphans"] = [norm_path(u) for u in sm_locs if inbound[norm_path(u)] == 0]

    # E-8 foreign homes
    fh = {}
    for loc in LOCALES:
        p = by_url.get(f"{base}/{loc}")
        if not p:
            continue
        html = open(cache_path(crawl_dir, p["url"])).read()
        soup = visible_soup(html)
        main = soup.find("main")
        runs = HANGUL_RUN.findall(main.get_text(" ")) if main else []
        statuses = collections.Counter(status_of.get(norm_path(base + l), {}).get("status") for l in p.get("main_links", []))
        bad = [l for l in p.get("main_links", []) if status_of.get(norm_path(base + l), {}).get("status") != 200]
        fh[loc] = {"main_links": len(p.get("main_links", [])), "statuses": statuses, "non200": bad, "hangul_runs": runs[:20]}
    R["foreign_homes"] = fh

    # P-3 / P-2
    size = {norm_path(p["url"]): p["bytes"] for p in pages}
    R["html_bytes"] = {k: size.get(k) for k in ["/", "/timeline", "/slang", "/weekly", "/works", "/memes", "/explore"]}
    det_sizes = [by_url[u]["bytes"] for u, _, _ in ko_details]
    R["detail_bytes_median"] = statistics.median(det_sizes)
    R["detail_bytes_max"] = max(det_sizes)
    ttfb = sorted(p["ttfb"] for p in sm_pages)
    R["ttfb_p50"] = ttfb[len(ttfb) // 2]
    R["ttfb_p95"] = ttfb[int(len(ttfb) * 0.95)]
    R["ttfb_max"] = ttfb[-1]

    # ads markers (loader/slots) per page kind
    R["ads_pages"] = sorted((norm_path(p["url"]), p.get("main_data_ads"), p.get("has_adsbygoogle_script"), len(p.get("ad_slots", [])))
                            for p in pages if p.get("main_data_ads") or p.get("has_adsbygoogle_script") or p.get("ad_slots"))

    json.dump(R, open(out_path, "w"), ensure_ascii=False, indent=1, default=lambda o: dict(o) if isinstance(o, collections.Counter) else str(o))
    print(json.dumps({k: (v if not isinstance(v, (list, dict)) or len(v) < 8 else f"<{len(v)} items>") for k, v in R.items()}, ensure_ascii=False, indent=1, default=str))


if __name__ == "__main__":
    main()
