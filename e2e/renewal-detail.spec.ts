import { expect, test, type Page } from "@playwright/test";

// Lane L1 (03-tasks.md "L1 — 밈 상세", 02 §6.2) at 390 and 1280px.
//
// The defaults are the rows of server/tests/fixtures/renewal_l1_seed.sql: a
// phrase, a challenge and a drama line. Point E2E_BASE_URL at a server on a
// database that holds them, or set E2E_DETAIL_PATHS (comma-separated, the
// phrase first) and E2E_HOVER_PATH to walk other documents.
const DETAILS = (
  process.env.E2E_DETAIL_PATHS ??
  "/memes/rl1main1-renewal-l1-main,/memes/rl1rel01-renewal-l1-rel-one,/memes/rl1rel02-renewal-l1-rel-two"
).split(",");
// A document whose related memes include one with a YouTube video.
const HOVER_PATH = process.env.E2E_HOVER_PATH ?? "/memes/rl1rel01-renewal-l1-rel-one";

// 02 §6.2: the blocks a document may have, in page order.
const ORDER = [
  "scene",
  "other-scenes",
  "work",
  "meaning",
  "origin",
  "usage",
  "caution",
  "contexts",
  "sources",
  "editorial",
  "related",
];
const HD = ["hd720", "hd1080", "hd1440", "hd2160", "highres"];

const shortIdOf = (path: string) => decodeURIComponent(path.split("/").pop() ?? "").split("-")[0];

async function horizontalOverflow(page: Page) {
  return page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
}

// The default seed includes synthetic video IDs. Exercise the embedded player's
// real message handling without contacting YouTube for those IDs.
test.beforeEach(async ({ page }) => {
  await page.route("https://www.youtube-nocookie.com/embed/**", (route) => route.fulfill({
    contentType: "text/html",
    body: `<!doctype html><script>
      addEventListener("message", (event) => {
        event.source.postMessage(JSON.stringify({
          event: "infoDelivery", info: { playbackQuality: "hd1080" },
        }), event.origin);
      });
    </script>`,
  }));
});

for (const width of [390, 1280]) {
  test.describe(`${width}px`, () => {
    test.use({ viewport: { width, height: width === 390 ? 844 : 900 }, serviceWorkers: "block" });

    test("blocks follow 02 §6.2 and nothing overflows", async ({ page }) => {
      for (const path of DETAILS) {
        await page.goto(path, { waitUntil: "domcontentloaded" });
        const order = await page
          .locator("main [data-detail-order]")
          .evaluateAll((blocks) => blocks.map((block) => block.getAttribute("data-detail-order") ?? ""));
        expect(order[0], path).toBe("scene");
        const known = order.filter((name) => ORDER.includes(name));
        expect(known, path).toEqual([...known].sort((a, b) => ORDER.indexOf(a) - ORDER.indexOf(b)));
        expect(await horizontalOverflow(page), path).toBeLessThanOrEqual(0);
      }
    });

    test("the text column is 768px at most and the related row is wider", async ({ page }) => {
      await page.goto(DETAILS[0], { waitUntil: "domcontentloaded" });
      const article = await page.locator("main article").boundingBox();
      expect(article!.width).toBeLessThanOrEqual(768);
      if (width === 1280) {
        const rail = page.locator('section[aria-labelledby="related-memes"]');
        await expect(rail).toBeVisible();
        const related = await rail.boundingBox();
        expect(related!.width).toBeGreaterThan(768);
      }
    });

    test("the original scene is a still until it is played", async ({ page }) => {
      await page.route("https://i.ytimg.com/vi/**", (route) => route.fulfill({
        contentType: "image/svg+xml",
        body: '<svg xmlns="http://www.w3.org/2000/svg" width="480" height="360"><rect width="480" height="360" fill="black"/></svg>',
      }));
      await page.goto(DETAILS[0], { waitUntil: "domcontentloaded" });
      const scene = page.locator('section[aria-labelledby="meme-scene"]');
      await expect(scene.locator("iframe")).toHaveCount(0);
      await expect(page.locator("main iframe")).toHaveCount(0);
      const play = scene.locator("button[data-youtube]");
      await expect(play).toHaveAccessibleName(/장면 재생/);
      const still = play.locator("img");
      await expect(still).toHaveAttribute("srcset", /hqdefault\.jpg 480w, .*maxresdefault\.jpg 1280w/);
      if (width === 390) {
        await expect.poll(() => still.evaluate((image) => (image as HTMLImageElement).currentSrc))
          .toMatch(/\/hqdefault\.jpg$/);
      }
      await expect(page.locator("[data-chat-launcher] img")).toHaveAttribute("src", /mascot-idle\.png$/);
      // The box keeps the video's shape before anything loads.
      const box = await scene.locator("[data-youtube-box]").boundingBox();
      expect(Math.abs(box!.width / box!.height - 16 / 9)).toBeLessThan(0.02);

      await page.evaluate(() => {
        const sent: unknown[][] = [];
        (window as unknown as { __sent: unknown[][] }).__sent = sent;
        const original = (window as unknown as { gtag?: (...args: unknown[]) => void }).gtag;
        (window as unknown as { gtag: (...args: unknown[]) => void }).gtag = (...args: unknown[]) => {
          sent.push(args);
          original?.(...args);
        };
      });
      // The keyboard plays it too.
      await play.focus();
      await page.keyboard.press("Enter");
      const frame = scene.locator("iframe");
      await expect(frame).toHaveCount(1);
      // Laid out at 1280×720 and scaled to the column: YouTube plays it in HD.
      await expect(frame).toHaveAttribute("width", "1280");
      await expect(frame).toHaveAttribute("height", "720");
      const fitted = await frame.boundingBox();
      expect(fitted!.width).toBeLessThanOrEqual(box!.width + 1);
      const plays = await page.evaluate(() =>
        (window as unknown as { __sent: unknown[][] }).__sent.filter(
          (call) => call[0] === "event" && call[1] === "meme_video_play",
        ),
      );
      expect(plays).toEqual([["event", "meme_video_play", { short_id: shortIdOf(DETAILS[0]) }]]);
      // The player says which quality it chose: HD, as on the cards (DESIGN.md §20).
      await expect
        .poll(async () => scene.locator("[data-youtube-box]").getAttribute("data-quality"), { timeout: 30_000 })
        .toMatch(new RegExp(`^(${HD.join("|")})$`));
    });

    test("icons are hidden and every control has a text name", async ({ page }) => {
      await page.goto(DETAILS[0], { waitUntil: "domcontentloaded" });
      const unhidden = await page
        .locator("main svg")
        .evaluateAll((icons) =>
          icons.filter((icon) => !icon.closest('[aria-hidden="true"], [role="img"]')).length,
        );
      expect(unhidden).toBe(0);
      const unnamed = await page
        .locator("main a, main button, main summary, main h2")
        .evaluateAll((controls) =>
          controls
            .filter((control) => (control.textContent ?? "").trim() === "" && !control.getAttribute("aria-label"))
            .map((control) => control.outerHTML.slice(0, 120)),
        );
      expect(unnamed).toEqual([]);
    });

    test("touch targets are 44px high", async ({ page }) => {
      await page.goto(DETAILS[0], { waitUntil: "domcontentloaded" });
      // A link inside a sentence is exempt (WCAG 2.5.8 "inline").
      const small = await page
        .locator("main article a:visible, main article button:visible, main article summary:visible")
        .evaluateAll((targets) =>
          targets
            .filter((target) => getComputedStyle(target).display !== "inline")
            .map((target) => ({ height: target.getBoundingClientRect().height, html: target.outerHTML.slice(0, 100) }))
            .filter((target) => target.height > 0 && target.height < 43.5),
        );
      expect(small).toEqual([]);
    });
  });
}

test("a related card still plays in HD on hover (DESIGN.md §20)", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(HOVER_PATH, { waitUntil: "domcontentloaded" });
  const card = page
    .locator('section[aria-labelledby="related-memes"] [data-meme-card]')
    .filter({ has: page.locator("img[data-youtube-id]") })
    .first();
  await card.scrollIntoViewIfNeeded();
  await card.hover();
  const player = card.locator(".meme-card-player");
  await expect(player).toHaveCount(1, { timeout: 5_000 });
  await expect
    .poll(async () => player.getAttribute("data-quality"), { timeout: 30_000 })
    .toMatch(new RegExp(`^(${HD.join("|")})$`));
});
