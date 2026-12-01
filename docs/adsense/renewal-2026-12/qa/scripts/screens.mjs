// Q2 QA screens: overflow, touch targets, icons, headings, visible empty/loading
// copy, axe, CLS/LCP, ad slot geometry, captures. Google ad/analytics hosts are
// aborted so no ad or analytics request leaves the machine.
//   node screens.mjs <mode: off|ads> <out dir> [capture dir]
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync, readFileSync } from "node:fs";

const require = createRequire("/Users/toris/orca/workspaces/memecatch/renewal-integration/package.json");
const { chromium } = require("@playwright/test");
const AXE = readFileSync(process.env.AXE_JS, "utf8");

const [mode, outDir, capDir] = process.argv.slice(2);
const BASE = "http://127.0.0.1:3091";
const PAGES = [
  ["home", "/"],
  ["detail-phrase", "/memes/79vksgy4-%EB%84%88-%ED%98%B9%EC%8B%9C-%EB%AD%90-%EB%8F%BC"],
  ["detail-challenge", "/memes/u8jjnzwd-%EC%B5%9C%EC%98%88%EB%82%98-%EC%BA%90%EC%B9%98%EC%BA%90%EC%B9%98-%EC%B1%8C%EB%A6%B0%EC%A7%80"],
  ["detail-drama", "/memes/h4w6zhbr-%EC%95%84%ED%94%84%EB%83%90-%EB%82%98%EB%8F%84-%EC%95%84%ED%94%84%EB%8B%A4"],
  ["weekly-issue", "/weekly/2026-w49"],
  ["work-hub", "/works/squid-game"],
  ["works", "/works"],
  ["slang", "/slang"],
  ["timeline", "/timeline"],
  ["guide", "/guides/checking-meme-sources"],
  ["about", "/about"],
  ["editorial", "/editorial"],
  ["privacy", "/privacy"],
  ["studio-classics", "/studio/classics"],
];
const VIEWPORTS = [[375, 812], [1280, 900]];
const BLOCK = /googlesyndication|doubleclick|googletagmanager|google-analytics|adservice\.google|pagead2/;
const EMPTY = ["불러오는 중", "로딩 중", "Loading", "가져오고 있어요", "아직 없어요", "곧 열려요", "집계 중", "준비 중"];

const OBSERVE = `
  window.__q2 = { cls: 0, lcp: 0, lcpEl: null };
  new PerformanceObserver((l) => { for (const e of l.getEntries()) if (!e.hadRecentInput) window.__q2.cls += e.value; })
    .observe({ type: "layout-shift", buffered: true });
  new PerformanceObserver((l) => { const e = l.getEntries().at(-1); window.__q2.lcp = e.startTime; window.__q2.lcpEl = e.element ? e.element.tagName + "." + (e.element.className || "").toString().slice(0, 40) : null; })
    .observe({ type: "largest-contentful-paint", buffered: true });
`;

function inspect(EMPTY) {
  const vw = innerWidth, vh = innerHeight;
  const visible = (el) => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none"; };
  const out = { overflow: document.documentElement.scrollWidth - vw };
  // touch targets: interactive controls that are not inline text links
  const small = [];
  for (const el of document.querySelectorAll("header a, header button, [data-site-bottom-nav] a, main a, main button, main summary, main [role=button], main input, footer a")) {
    if (!visible(el) || el.closest("[hidden],dialog:not([open])")) continue;
    const r = el.getBoundingClientRect();
    const s = getComputedStyle(el);
    const parentText = (el.parentElement?.innerText || "").trim().length;
    const inline = s.display === "inline" && parentText > (el.innerText || "").trim().length + 10;
    if (inline) continue;
    if (r.height < 44 || r.width < 44) small.push(`${el.tagName.toLowerCase()}:${(el.innerText || el.getAttribute("aria-label") || "").trim().slice(0, 24)}:${Math.round(r.width)}x${Math.round(r.height)}`);
  }
  out.smallTargets = small;
  // icons: svg must be aria-hidden and the control must carry a text label
  const badIcons = [];
  for (const svg of document.querySelectorAll("main svg, header svg, [data-site-bottom-nav] svg")) {
    const ctl = svg.closest("a,button,summary,[role=button]");
    const hidden = svg.getAttribute("aria-hidden") === "true";
    const label = ctl ? ((ctl.innerText || "").trim() || ctl.getAttribute("aria-label") || ctl.getAttribute("title") || "") : "x";
    if (!hidden || !label) badIcons.push(`${ctl ? ctl.tagName : "svg"}:${hidden ? "hidden" : "NOT-hidden"}:${label.slice(0, 20)}`);
  }
  out.badIcons = badIcons;
  const hs = [...document.querySelectorAll("h1,h2,h3,h4,h5,h6")].filter(visible).map((h) => +h.tagName[1]);
  out.h1 = hs.filter((h) => h === 1).length;
  out.headingSkips = hs.slice(1).filter((h, i) => h - hs[i] > 1).length;
  const text = document.body.innerText;
  out.emptyCopy = EMPTY.filter((w) => text.includes(w));
  const inputs = [...document.querySelectorAll("input[type=search], input[type=text], main input")].filter(visible).map((i) => parseFloat(getComputedStyle(i).fontSize));
  out.inputFontMin = inputs.length ? Math.min(...inputs) : null;
  // ad slots
  const main = document.querySelector("main");
  const mainArea = main ? main.getBoundingClientRect().height * main.getBoundingClientRect().width : 1;
  out.slots = [...document.querySelectorAll("main .ad-slot")].map((slot) => {
    const r = slot.getBoundingClientRect();
    const label = slot.querySelector(".ad-slot__label");
    let fixed = false;
    for (let el = slot; el; el = el.parentElement) { const p = getComputedStyle(el).position; if (p === "fixed" || p === "sticky") fixed = true; }
    const prev = slot.previousElementSibling?.getBoundingClientRect();
    const next = slot.nextElementSibling?.getBoundingClientRect();
    const s = getComputedStyle(slot);
    return {
      placement: slot.dataset.adPlacement,
      top: Math.round(r.top + scrollY), height: Math.round(r.height), width: Math.round(r.width),
      inFirstView: r.top < vh,
      labelPx: label ? parseFloat(getComputedStyle(label).fontSize) : null,
      bg: s.backgroundColor,
      gapAbove: prev ? Math.round(r.top - prev.bottom) : null,
      gapBelow: next ? Math.round(next.top - r.bottom) : null,
      fixed,
      area: r.width * r.height,
    };
  });
  out.adAreaRatio = out.slots.reduce((a, s) => a + s.area, 0) / mainArea;
  return out;
}

const browser = await chromium.launch();
mkdirSync(outDir, { recursive: true });
if (capDir) mkdirSync(capDir, { recursive: true });
const results = [];
for (const [w, h] of VIEWPORTS) {
  const context = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1, isMobile: w < 600, hasTouch: w < 600, locale: "ko-KR" });
  await context.route(BLOCK, (route) => route.abort());
  await context.addInitScript(OBSERVE);
  for (const [name, path] of PAGES) {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e).slice(0, 160)));
    page.on("console", (m) => { if (m.type() === "error" && !/ERR_FAILED|net::/.test(m.text())) errors.push(m.text().slice(0, 160)); });
    const t0 = Date.now();
    const resp = await page.goto(BASE + path, { waitUntil: "load" });
    await page.waitForTimeout(2500);
    const perf = await page.evaluate(() => ({ cls: window.__q2.cls, lcp: window.__q2.lcp, lcpEl: window.__q2.lcpEl }));
    if (capDir && mode === "off") await page.screenshot({ path: `${capDir}/${name}-${w}.jpg`, type: "jpeg", quality: 55 });
    if (capDir && mode === "ads" && (name.startsWith("detail") || name === "home" || name === "weekly-issue" || name === "guide" || name === "work-hub") && w === 375) {
      await page.screenshot({ path: `${capDir}/ads-${name}-${w}.jpg`, type: "jpeg", quality: 40, fullPage: true });
    }
    // gradual scroll for lazy content, then the DOM checks
    for (let y = 0; y < 30000; y += 600) {
      const done = await page.evaluate((y) => { scrollTo(0, y); return y > document.documentElement.scrollHeight; }, y);
      if (done) break;
      await page.waitForTimeout(60);
    }
    await page.evaluate(() => scrollTo(0, 0));
    const dom = await page.evaluate(inspect, EMPTY);
    await page.addScriptTag({ content: AXE });
    const axe = await page.evaluate(async () => {
      const r = await window.axe.run(document, { resultTypes: ["violations"] });
      return r.violations.map((v) => ({ id: v.id, impact: v.impact, n: v.nodes.length, sample: v.nodes[0]?.target?.join(" ") }));
    });
    let ga = null;
    if (name === "detail-drama" && mode === "off") {
      const facade = page.locator("[data-play-short-id]").first();
      if (await facade.count()) {
        await facade.scrollIntoViewIfNeeded();
        await facade.click();
        await page.waitForTimeout(800);
        ga = await page.evaluate(() => (window.dataLayer || []).map((a) => Array.from(a)).filter((a) => a[0] === "event"));
      }
    }
    results.push({ mode, name, path, w, status: resp.status(), ms: Date.now() - t0, ...perf, ...dom, axe, errors, ga });
    await page.close();
  }
  await context.close();
}
await browser.close();
writeFileSync(`${outDir}/screens-${mode}.json`, JSON.stringify(results, null, 1));
for (const r of results) {
  const serious = r.axe.filter((v) => v.impact === "serious" || v.impact === "critical");
  console.log(`${r.name.padEnd(17)} ${String(r.w).padEnd(4)} st=${r.status} ovf=${r.overflow} small=${r.smallTargets.length} icons=${r.badIcons.length} h1=${r.h1} skip=${r.headingSkips} empty=${r.emptyCopy.join("/") || 0} axeS=${serious.map((v) => v.id + "×" + v.n).join(",") || 0} cls=${r.cls.toFixed(3)} lcp=${Math.round(r.lcp)} slots=${r.slots.length} err=${r.errors.length}`);
}
