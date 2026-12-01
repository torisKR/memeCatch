import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { run } from "./indexnow-submit.mjs";

const site = "https://catchmeme.com";
const fixtureKey = "test-key-01";
const sitemap = `${site}/sitemap.xml`;
const endpoints = ["https://api.indexnow.org/indexnow", "https://searchadvisor.naver.com/indexnow"];

function mockFetch({ keyBody = fixtureKey, naverStatus = 202 } = {}) {
  return vi.fn(async (url, options) => {
    if (url === sitemap) return new Response(`<urlset><url><loc>${site}/new?a=1&amp;b=2</loc></url></urlset>`);
    if (url === `${site}/${fixtureKey}.txt`) return new Response(keyBody);
    if (options.method === "POST") return new Response(null, { status: url === endpoints[0] ? 200 : naverStatus });
    throw new Error("Unexpected fetch");
  });
}

describe("renewal IndexNow", () => {
  it("defaults to dry-run without checking a key or posting", async () => {
    const fetchImpl = mockFetch();
    const log = vi.fn();
    expect(await run([], { fetchImpl, log, configuredKey: "" })).toEqual([]);
    expect(fetchImpl.mock.calls.map(([url]) => url)).toEqual([sitemap]);
    expect(JSON.parse(log.mock.calls[0][0])).toMatchObject({ mode: "dry-run", accepted_urls: 1, batches_per_engine: 1 });
  });

  it("mixes removed URLs and sitemap entries, batches to both engines and logs only status metadata", async () => {
    const dir = await mkdtemp(join(tmpdir(), "indexnow-test-"));
    try {
      const list = join(dir, "retired.txt");
      const urls = Array.from({ length: 10_000 }, (_, index) => `${site}/retired/${index}`);
      await writeFile(list, [...urls, `${urls[0]}#tag`, "https://other.test/wrong", "# comment"].join("\n"));
      const fetchImpl = mockFetch({ naverStatus: 429 });
      const log = vi.fn();
      const results = await run(["--apply", "--urls", list, "--sitemap", sitemap], { fetchImpl, log, configuredKey: fixtureKey });
      expect(results.map(({ engine, status, urls, ok }) => [engine, status, urls, ok])).toEqual([
        ["indexnow", 200, 10_000, true], ["indexnow", 200, 1, true],
        ["naver", 429, 10_000, false], ["naver", 429, 1, false],
      ]);
      const posts = fetchImpl.mock.calls.filter(([, options]) => options.method === "POST");
      expect(posts.map(([url]) => url)).toEqual([endpoints[0], endpoints[0], endpoints[1], endpoints[1]]);
      expect(JSON.parse(posts[0][1].body)).toEqual({ host: "catchmeme.com", key: fixtureKey, keyLocation: `${site}/${fixtureKey}.txt`, urlList: urls });
      expect(JSON.parse(posts[1][1].body).urlList).toEqual([`${site}/new?a=1&b=2`]);
      expect(JSON.stringify(log.mock.calls)).not.toContain(fixtureKey);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });

  it("refuses invalid or unserved keys before posting", async () => {
    const fetchImpl = mockFetch({ keyBody: "different" });
    const log = vi.fn();
    await expect(run(["--apply"], { fetchImpl, log, configuredKey: "bad_1234" })).rejects.toThrow(/INDEXNOW_KEY/);
    await expect(run(["--apply"], { fetchImpl, log, configuredKey: fixtureKey })).rejects.toThrow(/key file/);
    expect(fetchImpl.mock.calls.some(([, options]) => options.method === "POST")).toBe(false);
  });
});
