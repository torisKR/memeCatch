#!/usr/bin/env node
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  INDEXNOW_ENDPOINT,
  INDEXNOW_MAX_URLS,
  INDEXNOW_ORIGIN,
  indexNowKeyServed,
  indexNowPayloads,
  indexNowUrls,
  postIndexNowPayloads,
  requireIndexNowKey,
  sitemapLocs,
} from "../../lib/indexnow.ts";

const ENGINES = [
  ["indexnow", INDEXNOW_ENDPOINT],
  ["naver", "https://searchadvisor.naver.com/indexnow"],
];

function parseArgs(args) {
  const sources = [];
  let apply = false;
  for (let index = 0; index < args.length; index += 1) {
    switch (args[index]) {
      case "--apply": apply = true; break;
      case "--dry-run": apply = false; break;
      case "--urls":
      case "--sitemap": {
        const flag = args[index];
        const value = args[++index];
        if (!value || value.startsWith("--")) throw new Error(`${flag} needs a value`);
        sources.push({ flag, value });
        break;
      }
      default: throw new Error("Usage: indexnow-submit.mjs [--dry-run|--apply] [--urls FILE] [--sitemap HTTPS_URL]");
    }
  }
  if (!sources.length) sources.push({ flag: "--sitemap", value: `${INDEXNOW_ORIGIN}/sitemap.xml` });
  return { sources, apply };
}

async function loadUrls({ flag, value }, fetchImpl) {
  if (flag === "--urls") {
    try {
      return (await readFile(value, "utf8")).split(/\r?\n/).map((line) => line.trim())
        .filter((line) => line && !line.startsWith("#"));
    } catch {
      throw new Error("Could not read the URL list file");
    }
  }
  const url = URL.parse(value);
  if (!url || url.origin !== INDEXNOW_ORIGIN || url.username || url.password) {
    throw new Error("The sitemap URL must be on https://catchmeme.com");
  }
  const response = await fetchImpl(url.href, {
    headers: { accept: "application/xml" },
    redirect: "error",
    signal: AbortSignal.timeout(30_000),
  }).catch(() => null);
  if (!response) throw new Error("Could not fetch the sitemap");
  if (!response.ok) throw new Error(`Sitemap fetch failed: HTTP ${response.status}`);
  const xml = await response.text().catch(() => "");
  if (!/<urlset(?:\s|>)/.test(xml)) throw new Error("Expected an XML sitemap with a <urlset>");
  return sitemapLocs(xml);
}

export async function run(args, { fetchImpl = fetch, log = console.log, configuredKey = process.env.INDEXNOW_KEY } = {}) {
  const { sources, apply } = parseArgs(args);
  const inputs = (await Promise.all(sources.map((source) => loadUrls(source, fetchImpl)))).flat();
  const urls = indexNowUrls(inputs);
  const batchCount = Math.ceil(urls.length / INDEXNOW_MAX_URLS);
  log(JSON.stringify({
    mode: apply ? "apply" : "dry-run",
    input_urls: inputs.length,
    accepted_urls: urls.length,
    batches_per_engine: batchCount,
    engines: ENGINES.map(([name]) => name),
  }));
  if (!apply || !batchCount) return [];

  const key = requireIndexNowKey(configuredKey);
  if (!(await indexNowKeyServed(key, fetchImpl))) throw new Error("The configured IndexNow key file is not served yet");
  const payloads = indexNowPayloads(urls, key);
  const results = [];
  for (const [engine, endpoint] of ENGINES) {
    const batches = await postIndexNowPayloads(payloads, { fetchImpl, endpoint, timeoutMs: 30_000 });
    for (const [index, batch] of batches.entries()) {
      const result = { engine, batch: index + 1, ...batch };
      results.push(result);
      log(JSON.stringify(result));
    }
  }
  return results;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  try {
    const results = await run(process.argv.slice(2));
    if (results.some((batch) => !batch.ok)) process.exitCode = 1;
  } catch (error) {
    console.error(`indexnow-submit: ${error instanceof Error ? error.message : "failed"}`);
    process.exitCode = 1;
  }
}
