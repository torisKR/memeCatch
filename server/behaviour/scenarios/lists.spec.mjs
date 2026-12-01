// Batch B2, the list and exploration pages: what their own controls and
// links do. The frame of each is checked in documents.spec.mjs.
import { desktopOnly, expect, open, recordGaEvents, test } from "../lib.mjs";

test.describe("the meme directory", () => {
  test("pages through the list in order and opens a meme", async ({ page }) => {
    await open(page, "/memes");
    // The numbered list (Next's main also holds the pagination list).
    await expect(page.locator("main ol").getByRole("listitem")).toHaveCount(100);
    await expect(page.getByRole("navigation", { name: "목록 페이지" }).locator('[aria-current="page"]')).toHaveText("1");
    await expect(page.getByRole("link", { name: "← 이전 쪽" })).toHaveCount(0);
    await expect(page.locator("main ol")).toHaveAttribute("start", "1");

    await page.getByRole("link", { name: "다음 쪽 →" }).click();
    await expect(page).toHaveURL(/\/memes\?page=2$/);
    await expect(page.getByRole("heading", { level: 1 })).toContainText("2쪽");
    await expect(page.locator("main ol")).toHaveAttribute("start", "101");
    await expect(page.getByRole("navigation", { name: "목록 페이지" }).locator('[aria-current="page"]')).toHaveText("2");

    // A page number goes straight to that page; the previous link back.
    await page.getByRole("navigation", { name: "목록 페이지" }).getByRole("link", { name: "5", exact: true }).click();
    await expect(page).toHaveURL(/\/memes\?page=5$/);
    await page.getByRole("link", { name: "← 이전 쪽" }).click();
    await expect(page).toHaveURL(/\/memes\?page=4$/);

    const entry = page.locator("main ol").getByRole("listitem").first().getByRole("link");
    const title = (await entry.textContent()).trim();
    await entry.click();
    await expect(page).toHaveURL(/\/memes\/[a-z0-9]{8}-/);
    await expect(page.getByRole("heading", { level: 1 })).toContainText(title);
  });
});

// The meme card (components/meme-card.tsx), on the lists of seeds/b2-seed.sql.
// Nothing leaves the machine: the players and the video stills are answered here.
const TIKTOK_ERROR_PLAYER = `<!doctype html><script>
  parent.postMessage({ "x-tiktok-player": true, type: "onPlayerError", value: { errorCode: 1001, errorType: "INVALID_VIDEO" } }, "*");
</script>`;
const PIXEL = Buffer.from("R0lGODlhAQABAIAAAP///wAAACH5BAEAAAAALAAAAAABAAEAAAICRAEAOw==", "base64");

async function stubOutside(page, { tiktok = "<!doctype html><p>player</p>", stills = true } = {}) {
  await page.route("https://www.tiktok.com/**", (route) => route.fulfill({ contentType: "text/html", body: tiktok }));
  await page.route("https://www.instagram.com/**", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html><p>player</p>" }));
  // A still that fails, fails late: Next's card reacts to the image's error
  // only once it has hydrated (PLAN.md B2-9).
  await page.route("https://i.ytimg.com/**", async (route) => {
    if (stills) return route.fulfill({ contentType: "image/gif", body: PIXEL });
    await new Promise((resolve) => setTimeout(resolve, 2000));
    return route.abort();
  });
}

const card = (page, title) => page.locator("main li").filter({ has: page.locator(`[data-meme-card-title][title="${title}"]`) });

test.describe("the meme card", () => {
  test("opens its meme with the list as context", async ({ page }) => {
    await stubOutside(page);
    await open(page, "/collections/challenge");
    const link = card(page, "틱톡 챌린지 밈").getByRole("link");
    const href = new URL(await link.getAttribute("href"), page.url());
    expect(href.pathname).toBe("/memes/pgb2tik3-b2-pgb2tik3");
    expect(href.searchParams.get("ctx")).toBe("challenge");
    expect(href.searchParams.get("prev")).toBe("/memes/pgb2ytv2-b2-pgb2ytv2");
    expect(href.searchParams.get("next")).toBe("/memes/pgb2rel4-b2-pgb2rel4");
    expect(href.searchParams.get("i")).toBe("2");
    await link.click();
    await expect(page).toHaveURL(/\/memes\/pgb2tik3-b2-pgb2tik3\?ctx=challenge&/);
    await expect(page.getByRole("heading", { level: 1 })).toContainText("틱톡 챌린지 밈");
  });

  test("shows a video's still, and the poster when its own art does not load", async ({ page }) => {
    await stubOutside(page, { stills: true });
    await open(page, "/collections/challenge");
    const still = card(page, "유튜브 영상 밈").locator("img");
    await expect(still).toHaveAttribute("src", "https://i.ytimg.com/vi/b2Video0001/hqdefault.jpg");
    expect(await still.evaluate((image) => image.complete && image.naturalWidth > 0)).toBe(true);

    // The owned card art of pgb2art1 is a file neither server has.
    await open(page, "/collections/beginner");
    const art = card(page, "그림 카드 밈");
    await expect(art.getByRole("img", { name: "그림 카드 밈 상징 일러스트" })).toHaveCount(0);
    await expect(art.locator('[data-meme-card-art="fallback"]')).toHaveCount(1);
    await expect(art.locator("[data-meme-card-bubble]")).toHaveCount(1);
  });

  // A phrase card (DESIGN.md §21): the art is the phrase, so the card says it
  // is a phrase, asks what it means and offers the way in.
  test("a phrase card says what it is and leads to the meaning", async ({ page }) => {
    await stubOutside(page, { stills: true });
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==", "base64");
    await page.route(/\/api\/media\/meme-card-art\/pgb2art1\.webp/, (route) => route.fulfill({ status: 200, contentType: "image/png", body: png }));
    await open(page, "/collections/beginner");
    const art = card(page, "그림 카드 밈");
    await expect(art.getByRole("img", { name: "그림 카드 밈 뜻 — 유행어 카드" })).toHaveCount(1);
    await expect(art.getByText("유행어", { exact: true })).toBeVisible();
    await expect(art.getByText("무슨 뜻일까요?")).toBeVisible();
    await expect(art.getByText("뜻 보기")).toBeVisible();
  });

  // A test of its own: a still loaded once may come from the browser's cache.
  test("shows the poster when a video's still does not load", async ({ page }) => {
    await stubOutside(page, { stills: false });
    await open(page, "/collections/challenge");
    const still = card(page, "유튜브 영상 밈");
    await expect(still.locator('[data-meme-card-art="fallback"]')).toHaveCount(1, { timeout: 10_000 });
    await expect(still.locator("img")).toHaveCount(0);
  });

  // The hover player (DESIGN.md §20): YouTube answers a 1280×720 player with
  // 720p or better, so the page lays it out at that size and scales it down.
  test("plays a YouTube card's video, muted and large, once the mouse stays", async ({ page, isMobile }) => {
    desktopOnly(isMobile);
    await stubOutside(page);
    const asked = [];
    await page.route("https://www.youtube-nocookie.com/**", (route) => {
      asked.push(route.request().url());
      return route.fulfill({ contentType: "text/html", body: "<!doctype html><p>player</p>" });
    });
    await open(page, "/collections/challenge");
    const youtube = card(page, "유튜브 영상 밈");
    const link = youtube.locator("a[data-meme-card]");
    const player = youtube.locator("iframe");
    await expect(youtube.locator("[data-meme-card-play]")).toBeVisible();
    // The card that has no YouTube video has no play mark.
    await expect(card(page, "틱톡 챌린지 밈").locator("[data-meme-card-play]")).toHaveCount(0);

    // A keyboard focus alone starts nothing, and nothing is asked of YouTube.
    await link.focus();
    await page.waitForTimeout(900);
    await expect(player).toHaveCount(0);
    expect(asked).toEqual([]);

    await link.hover();
    await expect(player).toHaveCount(1);
    await expect(player).toHaveAttribute("src", /^https:\/\/www\.youtube-nocookie\.com\/embed\/b2Video0001\?autoplay=1&mute=1&playsinline=1&controls=0&/);
    // Laid out at 1280×720, shown at the size of the card.
    expect(await player.evaluate((frame) => [frame.offsetWidth, frame.offsetHeight])).toEqual([1280, 720]);
    const shown = await player.boundingBox();
    const art = await youtube.locator(".meme-card-art").evaluate((element) => [element.clientWidth, element.clientHeight]);
    // (The art leans 6% toward a mouse that is on the card.)
    expect(shown.width).toBeLessThanOrEqual(art[0] * 1.07);
    expect(shown.height).toBeLessThanOrEqual(art[1] * 1.07);
    expect(shown.width / shown.height).toBeCloseTo(16 / 9, 1);
    await expect(youtube.locator("[data-meme-card-play]")).toBeVisible();

    // Leaving the card takes the player away at once; one player at a time.
    const other = card(page, "틱톡 챌린지 밈").locator("a[data-meme-card]");
    await other.hover();
    await expect(player).toHaveCount(0);
    await link.hover();
    await expect(player).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(player).toHaveCount(0);
    // Following the card still follows its link.
    await link.click();
    await expect(page).toHaveURL(/\/memes\/pgb2ytv2-/);
  });

  test("plays a Short in a 720×1280 player", async ({ page, isMobile }) => {
    desktopOnly(isMobile);
    await stubOutside(page);
    await page.route("https://www.youtube-nocookie.com/**", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html><p>player</p>" }));
    await open(page, "/collections/challenge");
    const youtube = card(page, "유튜브 영상 밈");
    // The seed has no Short on a list: mark this card as the server marks one.
    await youtube.locator("img[data-youtube-id]").evaluate((image) => image.setAttribute("data-youtube-short", ""));
    await youtube.locator("a[data-meme-card]").hover();
    const player = youtube.locator("iframe");
    await expect(player).toHaveCount(1);
    expect(await player.evaluate((frame) => [frame.offsetWidth, frame.offsetHeight])).toEqual([720, 1280]);
    const shown = await player.boundingBox();
    expect(shown.width / shown.height).toBeCloseTo(9 / 16, 1);
  });

  test("never starts a hover player on a touch screen", async ({ page, isMobile }) => {
    test.skip(!isMobile, "a phone-width behaviour");
    await stubOutside(page);
    const asked = [];
    await page.route("https://www.youtube-nocookie.com/**", (route) => {
      asked.push(route.request().url());
      return route.abort();
    });
    await open(page, "/collections/challenge");
    const youtube = card(page, "유튜브 영상 밈");
    await youtube.locator("a[data-meme-card]").dispatchEvent("pointerover", { pointerType: "mouse", bubbles: true });
    await page.waitForTimeout(900);
    await expect(youtube.locator("iframe")).toHaveCount(0);
    expect(asked).toEqual([]);
  });

  test("plays one TikTok post in a dialog, and closes it with Escape or its button", async ({ page }) => {
    await stubOutside(page);
    await open(page, "/collections/challenge");
    // Only the card that names exactly one post has a player.
    await expect(page.getByRole("button", { name: /영상 미리보기$/ })).toHaveCount(2);
    const button = page.getByRole("button", { name: "틱톡 챌린지 밈 · TikTok 영상 미리보기" });
    await expect(button).toHaveAttribute("aria-haspopup", "dialog");
    await button.click();
    const dialog = page.getByRole("dialog", { name: "TikTok 공식 영상 미리보기" });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByText("선택한 공식 플레이어에서 재생할 수 있어요.")).toBeVisible();
    const player = dialog.locator("iframe");
    await expect(player).toHaveAttribute("title", "틱톡 챌린지 밈 — TikTok 공식 영상 미리보기");
    await expect(player).toHaveAttribute("src", "https://www.tiktok.com/player/v1/7300000000000000001?description=1&music_info=1");
    const source = dialog.getByRole("link", { name: /TikTok에서 원본 열기/ });
    await expect(source).toHaveAttribute("href", "https://www.tiktok.com/@memecatch/video/7300000000000000001");
    await expect(source).toHaveAttribute("target", "_blank");
    await expect(source).toHaveAttribute("rel", "noopener noreferrer");

    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(button).toBeFocused();

    await button.click();
    await page.getByRole("button", { name: "미리보기 닫기" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(button).toBeFocused();
  });

  test("says when the TikTok player cannot play the post", async ({ page }) => {
    await stubOutside(page, { tiktok: TIKTOK_ERROR_PLAYER });
    await open(page, "/collections/challenge");
    await page.getByRole("button", { name: "틱톡 챌린지 밈 · TikTok 영상 미리보기" }).click();
    const dialog = page.getByRole("dialog", { name: "TikTok 공식 영상 미리보기" });
    await expect(dialog.getByRole("alert")).toHaveText("이 영상은 현재 재생할 수 없어요.");
    await expect(dialog.locator("iframe")).toHaveCount(0);
  });

  test("plays an Instagram reel, and a post only when it was verified as a video", async ({ page }) => {
    await stubOutside(page);
    await open(page, "/collections/challenge");
    await page.getByRole("button", { name: "인스타 릴스 밈 · Instagram 영상 미리보기" }).click();
    const dialog = page.getByRole("dialog", { name: "Instagram 공식 영상 미리보기" });
    await expect(dialog.locator("iframe")).toHaveAttribute("src", "https://www.instagram.com/reel/B2reelCode1/embed/captioned/");
    await page.keyboard.press("Escape");

    await open(page, "/collections/image");
    await expect(page.getByRole("button", { name: "인스타 게시물 밈 · Instagram 영상 미리보기" })).toHaveCount(0);
    await expect(page.getByRole("button", { name: /틱톡 두 개 밈/ })).toHaveCount(0);
    await page.getByRole("button", { name: "확인된 게시물 밈 · Instagram 영상 미리보기" }).click();
    await expect(page.getByRole("dialog").locator("iframe")).toHaveAttribute("src", "https://www.instagram.com/p/B2postCode6/embed/captioned/");
  });
});

test.describe("the weekly digest", () => {
  test("shows this week's rails and reports the card followed", async ({ page }) => {
    await stubOutside(page);
    await recordGaEvents(page);
    await open(page, "/weekly");
    await expect(page.getByText("집계 중")).toHaveCount(0);
    const trending = page.locator("section").filter({ has: page.getByRole("heading", { name: "지금 가장 뜨거운 밈" }) });
    await expect(trending.getByRole("link")).toHaveCount(10);
    await expect(page.getByRole("heading", { name: "새로 등록된 밈" })).toBeVisible();
    // The category split is one bar per category with its share.
    await expect(page.getByRole("img", { name: /^phrase 비중 \d+%$/ })).toHaveCount(1);

    const first = trending.getByRole("link").first();
    const href = await first.getAttribute("href");
    await first.click();
    await expect(page).toHaveURL(new RegExp(`${href.replace(/[?]/g, "\\?")}$`));
    const events = await page.evaluate(() => JSON.parse(sessionStorage.getItem("ga-events") || "[]"));
    expect(events.filter(([name]) => name === "weekly_click")).toEqual([["weekly_click", { to: href }]]);
  });
});

// The timeline (components/timeline-view.tsx), on b2-seed.sql: 37 year rows
// from 1990 to 2025, four in the document.
// The year labels shown, in order (a card's own year badge is inside its link).
const yearsShown = (page) => page.locator("main").getByText(/^(19|20)\d\d$/)
  .evaluateAll((nodes) => nodes.filter((node) => !node.closest("a")).map((node) => Number(node.textContent)));

test.describe("the timeline", () => {
  test("mounts four more years each time the end of the list comes near", async ({ page }) => {
    await stubOutside(page);
    await open(page, "/timeline");
    expect(await yearsShown(page)).toEqual([1990, 1991, 1992, 1993]);
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(["1990년대"]);
    // Each batch adds up to four years, never removes one.
    let seen = 4;
    for (let round = 0; round < 30 && seen < 37; round += 1) {
      await page.mouse.wheel(0, 3000);
      await page.waitForTimeout(250);
      const now = (await yearsShown(page)).length;
      expect(now).toBeGreaterThanOrEqual(seen);
      expect(now - seen).toBeLessThanOrEqual(8);
      seen = now;
    }
    expect(seen).toBe(37);
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(["1990년대", "2000년대", "2010년대", "2020년대"]);
    const years = await yearsShown(page);
    expect(years).toEqual([...years].sort((a, b) => a - b));
    expect(new Set(years).size).toBe(37);
    expect(await page.locator("main [data-meme-card]").count()).toBeLessThanOrEqual(37 * 8);
  });

  test("opens on a decade from its address", async ({ page }) => {
    await stubOutside(page);
    await page.goto("/timeline#decade-2010s", { waitUntil: "load" });
    const heading = page.getByRole("heading", { name: "2010년대", level: 2 });
    await expect(heading).toBeInViewport();
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(["1990년대", "2000년대", "2010년대"]);
  });

  test("a decade tab mounts that decade and scrolls to it", async ({ page, isMobile }) => {
    test.skip(!isMobile, "the decade tabs exist at phone width only");
    await stubOutside(page);
    await open(page, "/timeline");
    await page.getByRole("navigation", { name: "연대 바로가기" }).getByRole("link", { name: "2020년대" }).click();
    await expect(page).toHaveURL(/\/timeline#decade-2020s$/);
    await expect(page.getByRole("heading", { name: "2020년대", level: 2 })).toBeInViewport();
  });

  test("reports the card followed with its year and decade", async ({ page }) => {
    await stubOutside(page);
    await recordGaEvents(page);
    await open(page, "/timeline");
    const first = page.locator("main [data-meme-card]").first();
    const href = await first.getAttribute("href");
    await first.click();
    await expect(page).toHaveURL(new RegExp(`${href}$`));
    const events = (await page.evaluate(() => JSON.parse(sessionStorage.getItem("ga-events") || "[]")))
      .filter(([name]) => name === "timeline_click");
    expect(events).toHaveLength(1);
    expect(events[0][1]).toMatchObject({ year: 1990, decade: "1990s" });
    expect(events[0][1].meme_id).toMatch(/^[0-9a-f-]{36}$/);
  });
});

// The slang dictionary (components/slang-dictionary.tsx): five panels, one shown.
test.describe("the slang dictionary", () => {
  const shownPanel = (page) => page.locator("main section:not([hidden]) h2");

  test("switches panels in place, keeping the scroll, and back again", async ({ page }) => {
    await open(page, "/slang");
    const tabs = page.getByRole("navigation", { name: "연대 선택" }).getByRole("link");
    await expect(tabs).toHaveText(["요즘2020~", "2010년대2010~19", "2000년대2000~09", "1990년대1990~99", "주의·위험"]);
    await expect(shownPanel(page)).toHaveText(["요즘 유행어"]);
    await expect(tabs.first()).toHaveAttribute("aria-current", "page");

    await page.evaluate(() => window.scrollTo(0, 200));
    const before = await page.evaluate(() => window.scrollY);
    // A navigation would reset this marker; switching in place keeps it.
    await page.evaluate(() => { window.__samePage = true; });
    await tabs.filter({ hasText: "2000년대" }).click();
    await expect(page).toHaveURL(/\/slang\?era=2000s$/);
    await expect(shownPanel(page)).toHaveText(["2000년대 유행어"]);
    await expect(tabs.filter({ hasText: "2000년대" })).toHaveAttribute("aria-current", "page");
    await expect(tabs.first()).not.toHaveAttribute("aria-current", "page");
    expect(await page.evaluate(() => window.__samePage)).toBe(true);
    expect(await page.evaluate(() => window.scrollY)).toBe(before);

    await tabs.filter({ hasText: "주의·위험" }).click();
    await expect(shownPanel(page)).toHaveText(["주의·위험 유행어"]);
    await page.goBack();
    await expect(page).toHaveURL(/\/slang\?era=2000s$/);
    await expect(shownPanel(page)).toHaveText(["2000년대 유행어"]);
  });

  test("opens on the panel its address names, and on the first for an unknown one", async ({ page }) => {
    await open(page, "/slang?era=1990s");
    await expect(shownPanel(page)).toHaveText(["1990년대 유행어"]);
    await open(page, "/slang?era=nope");
    await expect(shownPanel(page)).toHaveText(["요즘 유행어"]);
  });

  test("a term opens its meme", async ({ page }) => {
    await open(page, "/slang");
    const term = page.locator("main section:not([hidden]) li").first().getByRole("link");
    const href = await term.getAttribute("href");
    await term.click();
    await expect(page).toHaveURL(new RegExp(`${href}$`));
  });
});
