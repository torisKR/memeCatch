// Batch B2, the list and exploration pages: what their own controls and
// links do. The frame of each is checked in documents.spec.mjs.
import { readdirSync, readFileSync } from "node:fs";
import { desktopOnly, expect, open, test } from "../lib.mjs";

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
// The renewal made the category hubs (/collections/challenge, …) text lists
// of public memes (03-tasks L3); the cards live on the collections it kept,
// on explore and in search. 롤 채팅 밈 is an interior card of
// /collections/beginner, with the YouTube video seeds/renewal-gate.sql gives it.
const LIST = "/collections/beginner";
const YOUTUBE = "롤 채팅 밈";
const YOUTUBE_ID = "e089deac37d";
const NO_VIDEO = "그림 카드 밈";

test.describe("the meme card", () => {
  test("opens its meme with the list as context", async ({ page }) => {
    await stubOutside(page);
    await open(page, LIST);
    const link = card(page, YOUTUBE).locator("a[data-meme-card]");
    const href = new URL(await link.getAttribute("href"), page.url());
    const entries = (await page.locator("main li a[data-meme-card]").evaluateAll(
      (links) => links.map((link) => new URL(link.href).pathname),
    ));
    const position = entries.indexOf(href.pathname);
    expect(href.pathname).toBe("/memes/pgb2g15f-b2-pgb2g15f");
    expect(href.searchParams.get("ctx")).toBe("beginner");
    expect(position).toBeGreaterThan(0);
    expect(position).toBeLessThan(entries.length - 1);
    expect(href.searchParams.get("prev")).toBe(entries[position - 1]);
    expect(href.searchParams.get("next")).toBe(entries[position + 1]);
    expect(href.searchParams.get("i")).toBe(String(position + 1));
    await link.click();
    await expect(page).toHaveURL(/\/memes\/pgb2g15f-b2-pgb2g15f\?ctx=beginner&/);
    await expect(page.getByRole("heading", { level: 1 })).toContainText(YOUTUBE);
  });

  test("shows a video's still, and the poster when its own art does not load", async ({ page }) => {
    await stubOutside(page, { stills: true });
    await open(page, LIST);
    const still = card(page, YOUTUBE).locator("img");
    await expect(still).toHaveAttribute("src", `https://i.ytimg.com/vi/${YOUTUBE_ID}/hqdefault.jpg`);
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
    await open(page, LIST);
    const still = card(page, YOUTUBE);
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
    await open(page, LIST);
    const youtube = card(page, YOUTUBE);
    const link = youtube.locator("a[data-meme-card]");
    const player = youtube.locator("iframe");
    await expect(youtube.locator("[data-meme-card-play]")).toBeVisible();
    // The card that has no YouTube video has no play mark.
    await expect(card(page, NO_VIDEO).locator("[data-meme-card-play]")).toHaveCount(0);

    // A keyboard focus alone starts nothing, and nothing is asked of YouTube.
    await link.focus();
    await page.waitForTimeout(900);
    await expect(player).toHaveCount(0);
    expect(asked).toEqual([]);

    await link.hover();
    await expect(player).toHaveCount(1);
    await expect(player).toHaveAttribute("src", new RegExp(`^https://www\\.youtube-nocookie\\.com/embed/${YOUTUBE_ID}\\?autoplay=1&mute=1&playsinline=1&controls=0&`));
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
    const other = card(page, NO_VIDEO).locator("a[data-meme-card]");
    await other.hover();
    await expect(player).toHaveCount(0);
    await link.hover();
    await expect(player).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(player).toHaveCount(0);
    // Following the card still follows its link.
    await link.click();
    await expect(page).toHaveURL(/\/memes\/pgb2g15f-/);
  });

  test("plays a Short in a 720×1280 player", async ({ page, isMobile }) => {
    desktopOnly(isMobile);
    await stubOutside(page);
    await page.route("https://www.youtube-nocookie.com/**", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html><p>player</p>" }));
    await open(page, LIST);
    const youtube = card(page, YOUTUBE);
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
    await open(page, LIST);
    const youtube = card(page, YOUTUBE);
    await youtube.locator("a[data-meme-card]").dispatchEvent("pointerover", { pointerType: "mouse", bubbles: true });
    await page.waitForTimeout(900);
    await expect(youtube.locator("iframe")).toHaveCount(0);
    expect(asked).toEqual([]);
  });

  test("plays one TikTok post in a dialog, and closes it with Escape or its button", async ({ page }) => {
    await stubOutside(page);
    // These entries have a qualifying YouTube clip alongside their TikTok posts.
    await open(page, "/search?q=%ED%8B%B1%ED%86%A1");
    // Only the card that names exactly one post has a player: 틱톡 두 개 밈 has none.
    await expect(page.getByRole("button", { name: /영상 미리보기$/ })).toHaveCount(1);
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
    await open(page, "/search?q=%ED%8B%B1%ED%86%A1");
    await page.getByRole("button", { name: "틱톡 챌린지 밈 · TikTok 영상 미리보기" }).click();
    const dialog = page.getByRole("dialog", { name: "TikTok 공식 영상 미리보기" });
    await expect(dialog.getByRole("alert")).toHaveText("이 영상은 현재 재생할 수 없어요.");
    await expect(dialog.locator("iframe")).toHaveCount(0);
  });

  test("plays an Instagram reel, and a post only when it was verified as a video", async ({ page }) => {
    await stubOutside(page);
    await open(page, "/search?q=%EC%9D%B8%EC%8A%A4%ED%83%80");
    await page.getByRole("button", { name: "인스타 릴스 밈 · Instagram 영상 미리보기" }).click();
    const dialog = page.getByRole("dialog", { name: "Instagram 공식 영상 미리보기" });
    await expect(dialog.locator("iframe")).toHaveAttribute("src", "https://www.instagram.com/reel/B2reelCode1/embed/captioned/");
    await page.keyboard.press("Escape");

    await open(page, "/search?q=%EA%B2%8C%EC%8B%9C%EB%AC%BC");
    await expect(page.getByRole("button", { name: "인스타 게시물 밈 · Instagram 영상 미리보기" })).toHaveCount(0);
    await expect(page.getByRole("button", { name: /틱톡 두 개 밈/ })).toHaveCount(0);
    await page.getByRole("button", { name: "확인된 게시물 밈 · Instagram 영상 미리보기" }).click();
    await expect(page.getByRole("dialog").locator("iframe")).toHaveAttribute("src", "https://www.instagram.com/p/B2postCode6/embed/captioned/");
  });
});

// 「이번 주 밈」 (03-tasks L3): the series page leads to its latest issue, an
// edited page with its editor and dates. No ranking of "this week" any more.
test.describe("the weekly series", () => {
  test("the series page opens the latest issue, which says who wrote it and when", async ({ page }) => {
    // A scheduled issue becomes public at midnight in Seoul. Compute the
    // expected edition from the editorial files independently of the page.
    const directory = new URL("../../../data/editorial/weekly/", import.meta.url);
    const today = new Intl.DateTimeFormat("sv-SE", { timeZone: "Asia/Seoul" }).format(new Date());
    const [latest] = readdirSync(directory)
      .filter((file) => file.endsWith(".json"))
      .map((file) => JSON.parse(readFileSync(new URL(file, directory), "utf8")))
      .filter((issue) => issue.published <= today)
      .sort((a, b) => b.number - a.number);
    expect(latest).toBeDefined();
    await open(page, "/weekly");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("이번 주 밈");
    await expect(page.getByText("집계 중")).toHaveCount(0);
    await page.getByRole("main").getByRole("link", { name: "이번 호 전체 읽기" }).click();
    await expect(page).toHaveURL(`/weekly/${latest.slug}`);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(`${latest.title} (제${latest.number}호)`);
    await expect(page.getByRole("main").getByRole("link", { name: "토리스" })).toHaveAttribute("href", "/about#editor");
    await expect(page.getByRole("main").locator(`time[datetime="${latest.published}"]`).first()).toBeVisible();
    await page.getByRole("main").getByRole("link", { name: "이번 주 밈", exact: true }).click();
    await expect(page).toHaveURL(/\/weekly$/);
  });
});

// The timeline (pages/timeline.rs): every decade on one page, each with its
// introduction and sources, then its years and their memes as text.
test.describe("the timeline", () => {
  const decades = ["1990년대까지", "2000년대", "2010년대", "2020년대"];

  test("every decade is on the page, and a decade link jumps to it", async ({ page }) => {
    await open(page, "/timeline");
    await expect(page.getByRole("main").getByRole("heading", { level: 2 })).toHaveText(decades);
    await page.getByRole("navigation", { name: "연대 바로가기" }).getByRole("link", { name: "2010년대" }).click();
    await expect(page).toHaveURL(/\/timeline#y2010s$/);
    await expect(page.getByRole("heading", { name: "2010년대", level: 2 })).toBeInViewport();
  });

  test("opens on a decade from its address", async ({ page }) => {
    await page.goto("/timeline#y2020s", { waitUntil: "load" });
    await expect(page.getByRole("heading", { name: "2020년대", level: 2 })).toBeInViewport();
  });

  test("a year's meme opens its document", async ({ page }) => {
    await open(page, "/timeline");
    const first = page.locator('#y1990s a[href^="/memes/"]').first();
    const href = await first.getAttribute("href");
    await first.click();
    await expect(page).toHaveURL(new RegExp(`${href}$`));
  });
});

// 유행어·줄임말 (pages/hubs.rs): one page of the category's public memes by
// decade, after the hub's introduction and its sources.
test.describe("the slang hub", () => {
  test("every decade is on the page, and a decade link jumps to it", async ({ page }) => {
    await open(page, "/slang");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("유행어·줄임말");
    await expect(page.locator('main section[id^="y"] h2')).toHaveText([/^2020년대\d+개$/, /^2010년대\d+개$/, /^2000년대\d+개$/, /^1990년대까지\d+개$/, /^연도 미상\d+개$/]);
    await page.getByRole("navigation", { name: "연대 바로가기" }).getByRole("link", { name: /^2000년대/ }).click();
    await expect(page).toHaveURL(/\/slang#y2000s$/);
    await expect(page.locator("#y2000s h2")).toBeInViewport();
  });

  test("a term opens its meme", async ({ page }) => {
    await open(page, "/slang");
    const term = page.locator('main section[id^="y"] li').first().getByRole("link");
    const href = await term.getAttribute("href");
    await term.click();
    await expect(page).toHaveURL(new RegExp(`${href}$`));
  });
});
