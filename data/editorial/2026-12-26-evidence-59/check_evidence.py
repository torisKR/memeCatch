#!/usr/bin/env python3
"""Check that every quote and date in an evidence document is on the page it cites.

usage: check_evidence.py <doc.json> [...]   exit 1 when anything fails
"""
import hashlib, html, json, os, re, subprocess, sys, unicodedata
from datetime import datetime, timedelta, timezone

CACHE = os.environ.get("EVIDENCE_CACHE", os.path.join(os.path.dirname(os.path.abspath(__file__)), "cache"))
UA = "Mozilla/5.0 (compatible; citation-check/1.0)"
KST = timezone(timedelta(hours=9))
LIMITS = {"summary": (15, 90), "description": (120, 520), "origin": (200, 1100), "usage_note": (50, 320), "caution": (30, 260)}
CONTEXTS = {"sns", "work", "friends", "family"}
BANNED = ("namu.wiki", "namu.moe", "wikipedia.org", "tistory.com", "catchmeme.com")


def fetch(url):
    path = os.path.join(CACHE, hashlib.sha1(url.encode()).hexdigest())
    if not os.path.exists(path):
        run = subprocess.run(["curl", "-sL", "--compressed", "-A", UA, "-m", "25", "-w", "\n%{http_code}", "--", url], capture_output=True)
        body, _, code = run.stdout.rpartition(b"\n")
        if code != b"200":
            return None, code.decode() or "no answer"
        with open(path, "wb") as f:
            f.write(body)
    raw = open(path, "rb").read()
    m = re.search(rb'charset=["\']?([\w-]+)', raw[:4000])
    enc = (m.group(1).decode().lower() if m else "utf-8")
    enc = {"euc-kr": "cp949", "ks_c_5601-1987": "cp949"}.get(enc, enc)
    try:
        return raw.decode(enc, "replace"), "200"
    except LookupError:
        return raw.decode("utf-8", "replace"), "200"


def squash(text):
    text = unicodedata.normalize("NFKC", text)
    return re.sub(r"[\W_]", "", text).lower()


def page_text(raw):
    plain = html.unescape(re.sub(r"<[^>]+>", "", raw))
    unesc = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m.group(1), 16)), raw)
    return squash(plain) + "|" + squash(html.unescape(re.sub(r"<[^>]+>", "", unesc)))


def dates(raw):
    found = set()
    # Daum café mobile prints the post date as yy.mm.dd
    for y, mo, d in re.findall(r'class="num_subject">(\d\d)\.(\d\d)\.(\d\d)<', raw):
        found.add(f"20{y}-{mo}-{d}")
    for m in re.finditer(r'"(?:publishDate|uploadDate|datePublished|dateCreated)"\s*:\s*"([^"]+)"', raw):
        try:
            d = datetime.fromisoformat(m.group(1).replace("Z", "+00:00"))
            found.add((d.astimezone(KST) if d.tzinfo else d).strftime("%Y-%m-%d"))
        except ValueError:
            pass
    for y, mo, d in re.findall(r"((?:19|20)\d\d)\s*[-./년]\s*(\d{1,2})\s*[-./월]\s*(\d{1,2})", raw):
        found.add(f"{y}-{int(mo):02d}-{int(d):02d}")
    for y, mo, d in re.findall(r"\b((?:19|20)\d\d)([01]\d)([0-3]\d)", raw):
        found.add(f"{y}-{mo}-{d}")
    return found


def check(path):
    doc = json.load(open(path))
    bad = []
    for field, (low, high) in LIMITS.items():
        size = len(doc.get(field) or "")
        if not low <= size <= high:
            bad.append(f"{field}: {size} chars, want {low}-{high}")
    if set(doc.get("usage_context") or {}) - CONTEXTS:
        bad.append("usage_context: unknown key")
    rows = [("fact", f.get("claim", ""), f.get("url"), f.get("quote"), None) for f in doc.get("facts", [])]
    rows += [("usage", u.get("situation", ""), u.get("source_url"), u.get("text"), u.get("observed_on")) for u in doc.get("usage_examples", [])]
    for kind, label, url, quote, day in rows:
        name = f"{kind} [{label[:40]}] {url}"
        if not url or not quote:
            bad.append(f"{name}: url or quote missing"); continue
        if any(b in url for b in BANNED):
            bad.append(f"{name}: this site may not be cited"); continue
        raw, code = fetch(url)
        if raw is None:
            bad.append(f"{name}: page answered {code}"); continue
        if not squash(quote) or squash(quote) not in page_text(raw):
            bad.append(f"{name}: quote not on page: {quote[:60]}")
        if day and day not in dates(raw):
            bad.append(f"{name}: date {day} not on page (has {sorted(dates(raw))[-4:]})")
    return bad, len(rows)


if __name__ == "__main__":
    failed = False
    for path in sys.argv[1:]:
        bad, count = check(path)
        failed |= bool(bad)
        print(f"{'FAIL' if bad else 'ok  '} {os.path.basename(path)} {count} citations")
        for line in bad:
            print("   -", line)
    sys.exit(failed)
