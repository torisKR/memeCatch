import { setTimeout as delay } from "node:timers/promises";
import { expect, test } from "@playwright/test";

const locales = ["en", "ja", "zh", "zh-tw"];
const sampleSize = 300;
const concurrency = 4;
const requestPauseMs = 150;

function unescapeHtml(value: string) {
  return value.replace(/&(?:amp|quot|#39|lt|gt);/g, (entity) => {
    switch (entity) {
      case "&amp;": return "&";
      case "&quot;": return '"';
      case "&#39;": return "'";
      case "&lt;": return "<";
      case "&gt;": return ">";
      default: return entity;
    }
  });
}

function attribute(tag: string, name: string) {
  const value = tag.match(new RegExp(`\\b${name}=(?:"([^"]*)"|'([^']*)')`));
  return unescapeHtml(value?.[1] ?? value?.[2] ?? "");
}

function canonicalHref(html: string) {
  const links = html.match(/<link\b[^>]*>/gi) ?? [];
  return attribute(links.find((tag) => attribute(tag, "rel") === "canonical") ?? "", "href");
}

test("sitemap links return their own indexable 200", async ({ request, baseURL }) => {
  expect(baseURL).toBeDefined();
  const sitemap = await request.get("/sitemap.xml");
  expect(sitemap.status()).toBe(200);
  const urls = Array.from((await sitemap.text()).matchAll(/<loc>([^<]+)<\/loc>/g), (match) =>
    new URL(unescapeHtml(match[1]), baseURL));
  expect(urls.length).toBeGreaterThan(0);
  const details = urls.filter((url) => url.pathname.startsWith("/memes/"));
  const count = Math.min(details.length, sampleSize);
  const sampled = Array.from({ length: count }, (_, i) => details[Math.floor(i * details.length / count)]);
  const selected = [...urls.filter((url) => !url.pathname.startsWith("/memes/")), ...sampled];
  const errors: string[] = [];

  for (let start = 0; start < selected.length; start += concurrency) {
    await Promise.all(selected.slice(start, start + concurrency).map(async (url) => {
      const route = url.pathname + url.search;
      const response = await request.get(route, { maxRedirects: 0 });
      if (response.status() !== 200) {
        errors.push(`${route} HTTP ${response.status()}`);
        await response.dispose();
        return;
      }
      const html = await response.text();
      const robotsHeader = response.headers()["x-robots-tag"] ?? "";
      await response.dispose();
      const robots = (html.match(/<meta\b[^>]*>/gi) ?? [])
        .filter((tag) => ["robots", "googlebot"].includes(attribute(tag, "name").toLowerCase()))
        .map((tag) => attribute(tag, "content")).join(" ");
      if (/\bnoindex\b/i.test(robots + " " + robotsHeader)) {
        errors.push(`${route} noindex`);
      }
      const canonical = canonicalHref(html);
      if (!canonical || new URL(canonical, baseURL).href !== url.href) {
        errors.push(`${route} canonical ${canonical || "(missing)"}`);
      }
    }));
    if (start + concurrency < selected.length) await delay(requestPauseMs);
  }
  expect(errors, `${selected.length} sitemap URLs checked`).toEqual([]);
});

for (const locale of locales) {
  test(`/${locale} main links return 200`, async ({ request, baseURL }) => {
    const home = await request.get(`/${locale}`);
    expect(home.status()).toBe(200);
    const main = (await home.text()).match(/<main\b[^>]*>([\s\S]*?)<\/main>/i)?.[1];
    expect(main).toBeDefined();
    const links = new Set((main?.match(/<a\b[^>]*>/gi) ?? [])
      .map((tag) => attribute(tag, "href")).filter((href) => href && !href.startsWith("#")));
    expect(links.size).toBeGreaterThan(0);
    const denied: string[] = [];

    for (const href of links) {
      const url = new URL(href, baseURL);
      if (!["http:", "https:"].includes(url.protocol) || url.origin !== new URL(home.url()).origin) {
        continue;
      }
      const linked = await request.get(url.pathname + url.search, { maxRedirects: 0 });
      if (linked.status() !== 200) denied.push(`${href} HTTP ${linked.status()}`);
      await linked.dispose();
      await delay(requestPauseMs);
    }
    expect(denied).toEqual([]);
  });
}
