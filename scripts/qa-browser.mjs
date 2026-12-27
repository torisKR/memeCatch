// Browser networking stays offline. Only the test runner may fetch from the
// local fixture, one hop at a time. This covers newly opened tabs and frames.
export const offlineOptions = /** @type {const} */ ({ offline: true, serviceWorkers: "block" });

export function localOrigin(value) {
  const url = new URL(value);
  if (!["http:", "https:"].includes(url.protocol) ||
      !["127.0.0.1", "[::1]", "localhost"].includes(url.hostname) ||
      url.username || url.password || url.pathname !== "/" || url.search || url.hash) {
    throw new Error("Browser QA needs a loopback origin without credentials or a path.");
  }
  return url.origin;
}

export function localUrl(baseURL, path) {
  const origin = localOrigin(baseURL);
  const url = new URL(path, origin);
  if (!["http:", "https:"].includes(url.protocol) || url.origin !== origin || url.username || url.password) throw new Error("Non-local QA request blocked.");
  return url.href;
}

export function fixtureUrl(origin, url) {
  const target = new URL(localUrl(origin, url));
  if (/\/(?:pagead|adsbygoogle\.js|gampad)(?:\/|$)/i.test(target.pathname)) throw new Error("QA ad path blocked.");
  return target;
}

export function hasAdMarkup(html) {
  return /<(?:html|ins|script)\b[^>]*(?:\bdata-ads\b|\bdata-ad-client\b|adsbygoogle\.js)/i.test(html);
}

export async function guardBrowser(context, baseURL, options) {
  const origin = localOrigin(baseURL);
  if (options.offline !== true || options.serviceWorkers !== "block") {
    throw new Error("Browser QA isolation is missing. Stop before navigation.");
  }
  await context.routeWebSocket("**/*", socket => socket.close());
  await context.route("**/*", async route => {
    const url = route.request().url();
    try {
      fixtureUrl(origin, url);
    } catch {
      return route.abort("blockedbyclient");
    }
    const response = await route.fetch({ maxRedirects: 0 });
    try {
      const headers = response.headers();
      if (headers.location) {
        try {
          fixtureUrl(origin, new URL(headers.location, url));
        } catch {
          await route.abort("blockedbyclient");
          return;
        }
      }
      if (/^(?:text\/html|application\/xhtml\+xml)/i.test(headers["content-type"] ?? "")) {
        const html = await response.text();
        if (hasAdMarkup(html)) {
          await route.abort("blockedbyclient");
          throw new Error("Refusing an ad-enabled QA page. Disable ad loaders and use inert local fixtures.");
        }
      }
      await route.fulfill({ response });
    } finally {
      await response.dispose();
    }
  });
}
