// L3 of the renewal (docs/adsense/renewal-2026-12/03-tasks.md): the home,
// the bottom tabs, the category menu and the edition homes, at the five
// widths of 04-qa-plan.
//
//   E2E_BASE_URL=http://127.0.0.1:<port> npx pnpm@10 test:e2e -- e2e/renewal-hubs.spec.ts
import { expect, test, type Page } from "@playwright/test";

const WIDTHS = [320, 375, 768, 1280, 1440] as const;
const EDITIONS = ["en", "ja", "zh", "zh-tw"] as const;
/// Below `md` the header links hide and the bottom tabs show.
const MD = 768;

async function expectNoHorizontalOverflow(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
}

for (const width of WIDTHS) {
  test.describe(`${width}px`, () => {
    test.use({ viewport: { width, height: width < MD ? 800 : 900 } });

    test("the home leads with its heading, search and this week's issue", async ({ page }) => {
      const response = await page.goto("/", { waitUntil: "domcontentloaded" });
      expect(response?.status()).toBe(200);
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      await expect(page.locator("#home-search")).toBeVisible();
      // The issue is drawn only when one of its memes is public here.
      const weekly = page.locator("#home-weekly");
      if ((await weekly.count()) > 0) await expect(weekly).toBeVisible();
      await expect(page.locator("#home-how")).toBeVisible();
      await expectNoHorizontalOverflow(page);
    });

    for (const path of ["/weekly", "/slang", "/collections", "/timeline"]) {
      test(`${path} fits the width`, async ({ page }) => {
        const response = await page.goto(path, { waitUntil: "domcontentloaded" });
        expect(response?.status()).toBe(200);
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await expectNoHorizontalOverflow(page);
      });
    }

    if (width < MD) {
      test("four bottom tabs of 44px or more, the current one by colour and bar", async ({ page }) => {
        await page.goto("/weekly", { waitUntil: "domcontentloaded" });
        const tabs = page.locator("[data-site-bottom-nav] a");
        await expect(tabs).toHaveCount(4);
        for (let index = 0; index < 4; index += 1) {
          const box = await tabs.nth(index).boundingBox();
          expect(box?.width ?? 0).toBeGreaterThanOrEqual(44);
          expect(box?.height ?? 0).toBeGreaterThanOrEqual(44);
        }
        const current = page.locator('[data-site-bottom-nav] a[aria-current="page"]');
        await expect(current).toHaveCount(1);
        await expect(current).toHaveAttribute("href", "/weekly");
        await expect(current.locator("[data-tab-bar]")).toBeVisible();
        const other = page.locator("[data-site-bottom-nav] a:not([aria-current])").first();
        const colour = (element: Element) => getComputedStyle(element).color;
        expect(await current.evaluate(colour)).not.toBe(await other.evaluate(colour));
      });
    } else {
      test("the category menu opens and closes from the keyboard", async ({ page }) => {
        await page.goto("/about", { waitUntil: "domcontentloaded" });
        const button = page.locator('[aria-controls="header-hubs-panel"]');
        await button.focus();
        await page.keyboard.press("Enter");
        await expect(button).toHaveAttribute("aria-expanded", "true");
        const panel = page.locator("#header-hubs-panel");
        await expect(panel).toBeVisible();
        // The four hubs and the timeline; "작품" joins them while a work hub
        // is public (pages/works.rs `Site::works_public`).
        const hubs = ["/slang", "/collections/challenge", "/collections/song", "/collections/image", "/timeline"];
        const hrefs = await panel.getByRole("link").evaluateAll((links) => links.map((link) => link.getAttribute("href")));
        expect([hubs, [...hubs, "/works"]]).toContainEqual(hrefs);
        await page.keyboard.press("Escape");
        await expect(panel).toHaveCount(0);
        await expect(button).toHaveAttribute("aria-expanded", "false");
        await expect(button).toBeFocused();
      });
    }

    test("an edition home's first card opens its page", async ({ page }) => {
      for (const code of EDITIONS) {
        const response = await page.goto(`/${code}`, { waitUntil: "domcontentloaded" });
        expect(response?.status()).toBe(200);
        await expectNoHorizontalOverflow(page);
        const card = page.locator(`main a[href^="/${code}/memes/"]`).first();
        if ((await card.count()) === 0) continue;
        const [document] = await Promise.all([
          page.waitForResponse((reply) => reply.request().isNavigationRequest()),
          card.click(),
        ]);
        expect(document.status()).toBe(200);
      }
    });
  });
}
