/**
 * IndexNow protocol helpers shared by the sitemap and renewal submitters.
 *
 * Keep this file free of `@/` imports and runtime-only TypeScript syntax: the
 * script imports it directly through Node's type stripping.
 *
 * Engines fetch https://catchmeme.com/{key}.txt and compare it with the
 * submitted key. Both the server and scripts read the configured key.
 */
export const INDEXNOW_HOST = "catchmeme.com";
export const INDEXNOW_ORIGIN = `https://${INDEXNOW_HOST}`;
/** Shared endpoint: one submission reaches Bing, Yandex, Naver, Seznam and the others. */
export const INDEXNOW_ENDPOINT = "https://api.indexnow.org/indexnow";
/** Protocol limit per POST. */
export const INDEXNOW_MAX_URLS = 10_000;

export type IndexNowPayload = {
  host: string;
  key: string;
  keyLocation: string;
  urlList: string[];
};

/**
 * Keep only absolute https URLs on the apex host. www, other hosts, preview
 * origins and malformed strings are dropped; duplicates collapse.
 */
export function indexNowUrls(urls: Iterable<string | null | undefined>): string[] {
  const kept = new Set<string>();
  for (const raw of urls) {
    if (typeof raw !== "string" || !raw.trim()) continue;
    let url: URL;
    try {
      url = new URL(raw.trim());
    } catch {
      continue;
    }
    if (url.protocol !== "https:" || url.hostname !== INDEXNOW_HOST) continue;
    if (url.port || url.username || url.password) continue;
    url.hash = "";
    kept.add(url.toString());
  }
  return [...kept];
}

/** Split filtered URLs into protocol-sized payloads. */
export function indexNowPayloads(
  urls: Iterable<string | null | undefined>,
  key: string,
  maxUrls: number = INDEXNOW_MAX_URLS,
): IndexNowPayload[] {
  const size = Math.max(1, Math.min(INDEXNOW_MAX_URLS, Math.floor(maxUrls)));
  const list = indexNowUrls(urls);
  const payloads: IndexNowPayload[] = [];
  for (let i = 0; i < list.length; i += size) {
    payloads.push({
      host: INDEXNOW_HOST,
      key,
      keyLocation: indexNowKeyLocation(key),
      urlList: list.slice(i, i + size),
    });
  }
  return payloads;
}

export function indexNowKeyLocation(key: string): string {
  return `${INDEXNOW_ORIGIN}/${key}.txt`;
}

export function requireIndexNowKey(value: string | undefined): string {
  const key = value?.trim() ?? "";
  if (!/^[A-Za-z0-9-]{8,128}$/.test(key)) {
    throw new Error("INDEXNOW_KEY must be 8–128 ASCII letters, digits or dashes");
  }
  return key;
}

export async function indexNowKeyServed(key: string, fetchImpl: typeof fetch): Promise<boolean> {
  try {
    const response = await fetchImpl(indexNowKeyLocation(key), {
      redirect: "error",
      signal: AbortSignal.timeout(10_000),
    });
    return response.status === 200 && (await response.text()).trim() === key;
  } catch {
    return false;
  }
}

/** `<loc>` values of a sitemap (urlset). XML entities in URLs are decoded. */
export function sitemapLocs(xml: string): string[] {
  const locs: string[] = [];
  for (const match of xml.matchAll(/<loc>\s*([^<]+?)\s*<\/loc>/g)) {
    locs.push(
      match[1]
        .replace(/&lt;/g, "<")
        .replace(/&gt;/g, ">")
        .replace(/&quot;/g, '"')
        .replace(/&apos;/g, "'")
        .replace(/&amp;/g, "&"),
    );
  }
  return locs;
}

export type IndexNowBatchResult = { urls: number; status: number | null; ok: boolean };

/**
 * POST each payload. 200 and 202 are success (202: key validation pending).
 * Never throws: a network error becomes `status: null`.
 */
export async function postIndexNowPayloads(
  payloads: readonly IndexNowPayload[],
  options: { fetchImpl?: typeof fetch; timeoutMs?: number; endpoint?: string } = {},
): Promise<IndexNowBatchResult[]> {
  const fetchImpl = options.fetchImpl ?? fetch;
  const results: IndexNowBatchResult[] = [];
  for (const payload of payloads) {
    try {
      const response = await fetchImpl(options.endpoint ?? INDEXNOW_ENDPOINT, {
        method: "POST",
        redirect: "error",
        headers: { "Content-Type": "application/json; charset=utf-8" },
        body: JSON.stringify(payload),
        signal: AbortSignal.timeout(options.timeoutMs ?? 10_000),
      });
      results.push({
        urls: payload.urlList.length,
        status: response.status,
        ok: response.status === 200 || response.status === 202,
      });
    } catch {
      results.push({ urls: payload.urlList.length, status: null, ok: false });
    }
  }
  return results;
}
