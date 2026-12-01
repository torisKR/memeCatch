import { expect, test, type Locator, type Page } from "@playwright/test";

// A hover may lift a card and light its art, but it never changes a size: no
// card, frame or copy block grows or shrinks, and the page keeps its height
// (owner request 2026-12-01: phrase cards moved the layout on hover).
// On the behaviour seeds: /collections/beginner lists 그림 카드 밈 (a phrase card)
// and 롤 채팅 밈 (a YouTube card).
//   E2E_BASE_URL=http://127.0.0.1:<port> npx pnpm@10 exec playwright test e2e/card-hover-stability.spec.ts

const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==", "base64");
const GIF = Buffer.from("R0lGODlhAQABAIAAAP///wAAACH5BAEAAAAALAAAAAABAAEAAAICRAEAOw==", "base64");
const PHRASE = "그림 카드 밈";
const VIDEO = "롤 채팅 밈";

const card = (page: Page, title: string) =>
  page.locator("main li").filter({ has: page.locator(`[data-meme-card-title][title="${title}"]`) });

async function sizes(page: Page, item: Locator) {
  const heights = await item.evaluate((li) => {
    const height = (selector: string) => li.querySelector(selector)?.getBoundingClientRect().height ?? -1;
    return [li.getBoundingClientRect().height, height(".meme-card-frame"), height(".meme-card-copy")];
  });
  return [...heights, await page.evaluate(() => document.documentElement.scrollHeight)];
}

for (const width of [375, 768, 1280]) {
  test(`a card keeps its size when hovered at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.route(/\/api\/media\/meme-card-art\//, (route) => route.fulfill({ contentType: "image/png", body: PNG }));
    await page.route("https://i.ytimg.com/**", (route) => route.fulfill({ contentType: "image/gif", body: GIF }));
    await page.route("https://www.youtube-nocookie.com/**", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
    await page.goto("/collections/beginner", { waitUntil: "load" });

    const phrase = card(page, PHRASE);
    await expect(phrase.locator("[data-phrase-card]")).toHaveCount(1);
    for (const title of [PHRASE, VIDEO]) {
      const item = card(page, title);
      await item.scrollIntoViewIfNeeded();
      await page.mouse.move(0, 0);
      await page.waitForTimeout(300);
      const before = await sizes(page, item);
      await item.locator("a[data-meme-card]").hover();
      await page.waitForTimeout(300);
      const after = await sizes(page, item);
      before.forEach((value, index) => expect(Math.abs(after[index] - value), `${title} ${index}`).toBeLessThanOrEqual(1));
    }

    // The phrase card still swaps its question for the summary, in place.
    await phrase.locator("a[data-meme-card]").hover();
    const opacity = (selector: string) => phrase.locator(selector).evaluate((element) => getComputedStyle(element).opacity);
    await expect.poll(() => opacity(".meme-card-summary")).toBe("1");
    await page.mouse.move(0, 0);
    await expect.poll(() => opacity(".meme-card-summary")).toBe("0");
    expect(await opacity(".meme-card-tease")).toBe("1");
  });
}
