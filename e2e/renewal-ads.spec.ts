import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const GUIDE = "/guides/checking-meme-sources";
const AD_HOST = "https://catchmeme.com";
const MOCK_PUBLISHER = "ca-pub-0000000000000000";
const LIVE_PUBLISHER = "ca-pub-3004906966180197";

async function openMockAdPage(page: Page, request: APIRequestContext, path: string) {
  await page.addInitScript(() => {
    const root = document.documentElement;
    let cls = 0;
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) {
        if ("hadRecentInput" in entry && entry.hadRecentInput === false
          && "value" in entry && typeof entry.value === "number") cls += entry.value;
      }
      document.documentElement.dataset.testCls = String(cls);
    }).observe({ type: "layout-shift", buffered: true });
    if (root) root.dataset.testCls = "0";
  });
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.hostname === "pagead2.googlesyndication.com"
      && url.pathname === "/pagead/js/adsbygoogle.js") {
      expect(url.searchParams.get("client")).toBe(MOCK_PUBLISHER);
      await route.fulfill({
        contentType: "application/javascript",
        body: "window.adsbygoogle = { push() { document.documentElement.dataset.testAdPushed = ''; } };",
      });
      return;
    }
    if (url.origin !== AD_HOST || route.request().method() !== "GET") {
      await route.abort();
      return;
    }
    const response = await request.get(url.pathname + url.search);
    if (route.request().resourceType() === "document") {
      // Keep the server's production publisher check and replace the client only in the browser fixture.
      const body = (await response.text()).replaceAll(LIVE_PUBLISHER, MOCK_PUBLISHER);
      await route.fulfill({ response, body });
    } else {
      await route.fulfill({ response });
    }
  });
  const response = await page.goto(AD_HOST + path);
  expect(response?.status()).toBe(200);
}

async function verifySlotLayout(page: Page, max: number, height: number) {
  const slots = page.locator("main .ad-slot");
  const count = await slots.count();
  expect(count).toBeGreaterThan(0);
  expect(count).toBeLessThanOrEqual(max);
  for (const slot of await slots.all()) {
    await expect(slot.locator(".ad-slot__label")).toHaveText("광고");
    await expect(slot.locator("ins")).toHaveAttribute("data-ad-client", MOCK_PUBLISHER);
    expect(await slot.evaluate((element) => parseFloat(getComputedStyle(element).minHeight))).toBe(height);
    const surrounding = await slot.evaluate((element) => [
      element.previousElementSibling?.textContent?.trim().slice(-200) ?? "",
      element.nextElementSibling?.textContent?.trim().slice(0, 200) ?? "",
    ].join(" "));
    expect(surrounding).not.toMatch(/클릭|후원|눌러/);
  }
  await expect(page.locator("header + .ad-slot, nav + .ad-slot, [aria-label='Breadcrumb'] + .ad-slot")).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
}

for (const width of [375, 1280]) {
  const minHeight = width === 375 ? 280 : 250;
  test.describe(`manual ad placements at ${width}px`, () => {
    test.use({ viewport: { width, height: 800 }, serviceWorkers: "block" });

    test("guide reserves height and requests slots on approach without visible unfilled shifts", async ({ page, request }) => {
      await openMockAdPage(page, request, GUIDE);
      await expect(page.locator("html[data-ads]")).toHaveCount(1);
      await expect(page.locator("head #adsense")).toHaveCount(1);
      await verifySlotLayout(page, 3, minHeight);

      const guideSlots = page.locator("article .ad-slot");
      const beforeHeading = await page.locator("article .ad-slot + section > h2").count();
      expect(beforeHeading).toBe(await guideSlots.count());
      expect(await guideSlots.first().getAttribute("data-ad-placement")).toBe("guide-section-1");
      const first = guideSlots.first();
      const ins = first.locator("ins");
      await expect(ins).not.toHaveAttribute("data-ad-requested", "");
      await first.scrollIntoViewIfNeeded();
      await expect(ins).toHaveAttribute("data-ad-requested", "");
      await expect(page.locator("html")).toHaveAttribute("data-test-ad-pushed", "");
      await ins.evaluate((element) => element.setAttribute("data-ad-status", "unfilled"));
      await expect(first).toBeVisible();
      expect(await page.evaluate(() => Number(document.documentElement.dataset.testCls ?? 0))).toBeLessThan(0.1);
    });

    test("unfilled slot below the viewport collapses", async ({ page, request }) => {
      await openMockAdPage(page, request, GUIDE);
      const slot = page.locator("article .ad-slot").first();
      const ins = slot.locator("ins");
      await slot.evaluate((element) => {
        const top = scrollY + element.getBoundingClientRect().top;
        scrollTo({ top: top - innerHeight - 100, behavior: "instant" });
      });
      await expect(ins).toHaveAttribute("data-ad-requested", "");
      await ins.evaluate((element) => element.setAttribute("data-ad-status", "unfilled"));
      await expect(slot).toBeHidden();
      expect(await page.evaluate(() => Number(document.documentElement.dataset.testCls ?? 0))).toBeLessThan(0.1);
    });

    test("search never loads ads", async ({ page, request }) => {
      await openMockAdPage(page, request, "/search?q=renewal-fixture");
      await expect(page.locator("[data-ads], #adsense, ins.adsbygoogle")).toHaveCount(0);
    });

    const integratedPaths = [
      { name: "home", path: process.env.E2E_RENEWAL_AD_HOME, max: 1, kind: "", placements: ["home-after-recent"] },
      { name: "detail", path: process.env.E2E_RENEWAL_AD_DETAIL, max: 2, kind: "WebPage", placements: ["detail-after-meaning", "detail-before-related"] },
      { name: "weekly", path: process.env.E2E_RENEWAL_AD_WEEKLY, max: 2, kind: "Article", placements: ["weekly-after-item-2", "weekly-after-item-4"] },
      { name: "work", path: process.env.E2E_RENEWAL_AD_WORK, max: 1, kind: "Article", placements: ["work-after-list"] },
    ];

    for (const { name, path, max, kind, placements } of integratedPaths) {
      test(`integrated ${name} fixture has the permitted placements`, async ({ page, request }) => {
        test.skip(!path, "Set the integrated route path after the renewal lanes are merged.");
        if (!path) return;
        await openMockAdPage(page, request, path);
        await expect(page.locator("html[data-ads]")).toHaveCount(1);
        await verifySlotLayout(page, max, minHeight);

        const actual = await page.locator("main .ad-slot").evaluateAll((slots) =>
          slots.map((slot) => slot.getAttribute("data-ad-placement")));
        expect(actual).toEqual(placements.slice(0, actual.length));
        if (kind) {
          await expect(page.locator("main a[href='/about#editor']").first()).toHaveText("토리스");
          const json = await page.locator("script[type='application/ld+json']").allTextContents();
          expect(json.map((item) => JSON.parse(item)).find((item) => item["@type"] === kind)?.author.name).toBe("토리스");
        }
        if (name === "detail") {
          const video = page.getByRole("region", { name: "원본 장면", exact: true });
          const meaning = page.locator("section:has(#meme-meaning)");
          const slot = page.locator("[data-ad-placement='detail-after-meaning']");
          await expect(page.locator("section:has(#meme-meaning) + .ad-slot")).toHaveAttribute("data-ad-placement", "detail-after-meaning");
          const videoBox = await video.boundingBox();
          const meaningBox = await meaning.boundingBox();
          const slotBox = await slot.boundingBox();
          if (!videoBox || !meaningBox || !slotBox) throw new Error("Original scene, meaning and slot must have layout boxes");
          expect(slotBox.y - (videoBox.y + videoBox.height)).toBeGreaterThanOrEqual(meaningBox.height);
        }
      });
    }
  });
}
