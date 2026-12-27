// Exercise the same transport as the scenarios, including browser-managed
// redirect hops. Both origins are throwaway loopback fixtures without SDKs.
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import test from "node:test";
import { chromium } from "@playwright/test";
import { guardLocalBrowser, launchOptions, localProxy } from "./local-proxy.mjs";

async function fixture(t, handle) {
  const server = createServer(handle);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => { server.closeAllConnections(); server.close(); });
  return "http://127.0.0.1:" + server.address().port;
}

test("native POST redirects preserve URL and cookies without opening another origin", async t => {
  const seen = [];
  const outside = await fixture(t, (_, res) => { seen.push("outside"); res.end(); });
  const baseURL = await fixture(t, (req, res) => {
    seen.push(req.method + " " + req.url);
    res.setHeader("Content-Type", "text/html; charset=utf-8");
    switch (req.url) {
      case "/":
        return res.end('<form method="post" action="/next"><button>submit</button></form>');
      case "/next":
        res.writeHead(303, { Location: "/finish", "Set-Cookie": "local=test; Path=/; HttpOnly" });
        return res.end();
      case "/finish":
        return res.end(req.headers.cookie === "local=test" ? "saved" : "no cookie");
      case "/bounce":
        res.writeHead(302, { Location: "/leave" });
        return res.end();
      case "/leave":
        res.writeHead(307, { Location: outside + "/never" });
        return res.end();
      case "/active":
        return res.end('<html data-ads="fixture">never render</html>');
      default:
        res.writeHead(404);
        return res.end("not found");
    }
  });
  await assert.rejects(localProxy("https://example.invalid"));
  const transport = await localProxy(baseURL);
  t.after(() => transport.close());
  const options = { baseURL, serviceWorkers: "block", proxy: transport.proxy };
  const browser = await chromium.launch(launchOptions);
  t.after(() => browser.close());
  const ctx = await browser.newContext(options);
  await assert.rejects(guardLocalBrowser(ctx, baseURL, { ...options, proxy: undefined }), /isolation/);
  await assert.rejects(guardLocalBrowser(ctx, baseURL, { ...options, serviceWorkers: "allow" }), /isolation/);
  await guardLocalBrowser(ctx, baseURL, options);
  const page = await ctx.newPage();
  page.setDefaultTimeout(5000);
  await page.goto("/");
  await page.getByRole("button").click();
  assert.equal(page.url(), baseURL + "/finish");
  assert.equal(await page.locator("body").innerText(), "saved");
  assert.deepEqual(seen.slice(0, 3), ["GET /", "POST /next", "GET /finish"]);
  assert.equal((await page.request.post("/missing", { data: { local: true } })).status(), 404);
  await assert.rejects(page.request.get(outside + "/never"));
  assert.equal((await page.goto("/missing")).status(), 404);
  assert.equal((await page.goto("/bounce")).status(), 403);
  await assert.rejects(page.goto(outside + "/never"));
  await page.close();
  const tab = await ctx.newPage();
  await tab.goto("/");
  const popup = tab.waitForEvent("popup");
  await tab.evaluate(url => {
    const frame = document.createElement("iframe");
    frame.src = url + "/frame";
    document.body.appendChild(frame);
    window.open(url + "/popup", "_blank");
  }, outside);
  const child = await popup;
  await child.waitForLoadState();
  await child.close();
  await tab.waitForLoadState();
  await assert.rejects(tab.goto("/pagead/never"));
  await tab.close();
  const guarded = await ctx.newPage();
  assert.equal((await guarded.goto("/active")).status(), 403);
  assert.doesNotMatch(await guarded.content(), /data-ads|never render/);
  assert.equal(seen.includes("outside"), false);
  assert.equal(seen.includes("GET /pagead/never"), false);
  assert.throws(() => transport.check(), /ad-enabled/);
});
