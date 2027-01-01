// The home page after the renewal (03-tasks L3, 02-plan §5): the search,
// 「이번 주 밈」 when the latest issue has public items, the memes explained
// most recently, the ways in by category and how the site is made. The TV
// uses the same links and the optional viewer uses the current list.
// On the standard seeds (renewal-gate.sql makes the catalog public).
import { expect, focused, open, test } from "../lib.mjs";

const main = (page) => page.getByRole("main");
const recent = (page) => page.getByRole("region", { name: "최근 정리한 밈" });
const HUBS = [
  ["유행어·줄임말", "/slang"],
  ["챌린지", "/collections/challenge"],
  ["밈송", "/collections/song"],
  ["짤·장면", "/collections/image"],
  ["연도별", "/timeline"],
];
const CLOSED = ["/community", "/rankings", "/news", "/quiz", "/studio", "/meme-cards", "/global"];

test.use({ serviceWorkers: "block" });

test.describe("the home frame", () => {
  test("the tablet chat button leaves the menu and the reading area clear", async ({ page }) => {
    await page.setViewportSize({ width: 768, height: 1024 });
    await open(page, "/ko");
    const menu = page.getByRole("button", { name: "메뉴", exact: true });
    const chat = page.getByRole("button", { name: "밈캐치 챗봇 열기" });
    await expect(chat).toBeInViewport();
    const menuBox = await menu.boundingBox();
    const button = await chat.boundingBox();
    const banner = await page.getByRole("banner").boundingBox();
    expect(button.x).toBeGreaterThanOrEqual(menuBox.x + menuBox.width);
    expect(button.y + button.height).toBeLessThanOrEqual(banner.y + banner.height);
    await chat.click();
    await expect(page.getByRole("dialog", { name: "밈캐치에게 물어봐" })).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("Escape");
    await expect(chat).toBeFocused();
  });

  test("heading, menu, chat and the language switch to an edition", async ({ page }) => {
    await open(page, "/ko");
    // The marked word turns through the parts of a meme document (ui/motion.js).
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(/^그 밈, (왜 웃길까|무슨 뜻일까|언제 쓸까|왜 유행할까)\?$/);
    const menu = page.getByRole("button", { name: "메뉴", exact: true });
    await menu.click();
    await expect(page.getByRole("navigation", { name: "메뉴", exact: true })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("navigation", { name: "메뉴", exact: true })).toHaveCount(0);
    expect(await focused(page)).toBe("button: 메뉴");
    await page.getByRole("button", { name: "밈캐치 챗봇 열기" }).click();
    await expect(page.getByRole("dialog", { name: "밈캐치에게 물어봐" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    // The home offers only the languages that have a home of their own.
    const languages = page.getByRole("combobox", { name: "언어 선택" });
    await expect(languages.locator("option")).toHaveCount(5);
    await languages.selectOption("ja");
    await expect(page).toHaveURL(/\/ja$/);
  });
});

test.describe("the home search", () => {
  test("searches what is typed", async ({ page }) => {
    await open(page, "/ko");
    const box = main(page).getByRole("searchbox", { name: "밈 찾기" });
    await expect(box).toHaveAttribute("placeholder", "밈 이름이나 대사로 찾기");
    await box.fill("패리티");
    await main(page).getByRole("button", { name: "찾기", exact: true }).click();
    await expect(page).toHaveURL(/\/search\?q=%ED%8C%A8%EB%A6%AC%ED%8B%B0$/);
  });
});

test.describe("the TV and card viewer", () => {
  test("the dial follows the category links even with motion reduced", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await open(page, "/ko");
    const dial = main(page).locator("[data-tv]");
    const link = dial.getByRole("link");
    await expect(dial.locator("canvas")).toHaveCount(0);
    await expect(dial.locator("[data-tv-still]")).toBeVisible();
    await dial.getByRole("button", { name: "다음 채널" }).click();
    await expect(link).toHaveText(/유행어·줄임말/);
    expect(new URL(await link.getAttribute("href"), page.url()).pathname).toBe("/slang");
    await link.press("Home");
    await expect(link).toHaveText(/밈 전체 보기/);
    await link.press("ArrowLeft");
    const last = main(page).locator('[aria-labelledby="home-entry"] a').last();
    await expect(link.locator("[data-tv-title]")).toHaveText(await last.textContent());
    const destination = new URL(await last.getAttribute("href"), page.url()).href;
    await link.click();
    await expect(page).toHaveURL(destination);
  });

  test("the viewer follows the actual recent list and gives focus back on close", async ({ page }) => {
    await open(page, "/ko");
    const links = recent(page).locator("a[data-meme-card]");
    const trigger = recent(page).getByRole("button", { name: "한 장씩 보기" });
    const next = links.nth(1);
    const expected = await next.locator("[data-meme-card-title]").textContent();
    const href = await next.getAttribute("href");
    await trigger.click();
    const viewer = page.getByRole("dialog", { name: "한 장씩 보기" });
    await expect(viewer).toBeVisible();
    await page.keyboard.press("ArrowRight");
    await expect(viewer.getByRole("heading")).toHaveText(expected);
    await expect(viewer.getByRole("link")).toHaveAttribute("href", new URL(href, page.url()).href);
    await page.keyboard.press("Escape");
    await expect(viewer).toHaveCount(0);
    await expect(trigger).toBeFocused();
  });
});

test.describe("the recent memes", () => {
  test("six cards at most, each opening its document, and the whole list one link away", async ({ page }) => {
    await open(page, "/ko");
    const cards = recent(page).locator("a[data-meme-card]");
    const count = await cards.count();
    expect(count).toBeGreaterThan(0);
    expect(count).toBeLessThanOrEqual(6);
    // A phrase card is not a scene: the home shows none (AC-L3-04).
    await expect(recent(page).locator('img[src*="/api/media/meme-card-art/"]')).toHaveCount(0);
    await expect(recent(page).getByRole("link", { name: /전체 보기/ })).toHaveAttribute("href", "/explore?sort=recent");

    const first = cards.first();
    const title = (await first.locator("[data-meme-card-title]").textContent()).trim();
    await first.click();
    await expect(page).toHaveURL(/\/memes\/[a-z0-9]{8}-/);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
  });
});

test.describe("the ways in", () => {
  test("the Korean guide is a normal link outside the TV category inventory", async ({ page }) => {
    await open(page, "/ko");
    const guideNav = main(page).getByRole("navigation", { name: "밈 가이드", exact: true });
    const guide = guideNav.getByRole("link", { name: "밈 뜻·사용 가이드", exact: true });
    await expect(guide).toBeVisible();
    await expect(guide).toHaveAttribute("href", "/guides");
    const categories = main(page).getByRole("region", { name: "분류", exact: true });
    await expect(categories.locator('a[href="/guides"]')).toHaveCount(0);
    await guide.click();
    await expect(page).toHaveURL(/\/guides$/);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("밈캐치 가이드");
  });

  test("the category hubs and the timeline, and no closed page", async ({ page }) => {
    await open(page, "/ko");
    const entry = page.getByRole("region", { name: "분류", exact: true });
    const links = entry.getByRole("link");
    await expect(links).toHaveText(HUBS.map(([label]) => label));
    expect(await links.evaluateAll((items) => items.map((item) => item.getAttribute("href")))).toEqual(HUBS.map(([, href]) => href));
    for (const closed of CLOSED) {
      await expect(main(page).locator(`a[href="${closed}"]`)).toHaveCount(0);
    }
    await links.first().click();
    await expect(page).toHaveURL(/\/slang$/);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("유행어·줄임말");
  });

  test("how the site is made links the editorial policy and the editor", async ({ page }) => {
    await open(page, "/ko");
    const how = page.getByRole("region", { name: "이렇게 만듭니다" });
    await expect(how.getByRole("link", { name: "편집 원칙" })).toHaveAttribute("href", "/editorial");
    await how.getByRole("link", { name: "편집자 소개" }).click();
    await expect(page).toHaveURL(/\/about#editor$/);
  });
});

test.describe("the edition hint", () => {
  test("a saved home language wins over the English default", async ({ page, context, baseURL }) => {
    await context.addCookies([{ name: "memecatch_locale", value: "ja", url: baseURL }]);
    await page.goto("/?utm_source=x", { waitUntil: "commit" });
    await expect(page).toHaveURL(/\/ja\?utm_source=x$/);
    await context.addCookies([{ name: "memecatch_locale", value: "ko", url: baseURL }]);
    await open(page, "/");
    await expect(page).toHaveURL(/\/ko$/);
    await expect(page.locator("html")).toHaveAttribute("lang", "ko");
    await main(page).locator('a[hreflang|="en"][href="/"]').click();
    await expect(page).toHaveURL(/\/$/);
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await context.addCookies([{ name: "memecatch_locale", value: "fr", url: baseURL }]);
    await open(page, "/");
    await expect(page).toHaveURL(/\/$/);
  });
});

test.describe("an edition's home", () => {
  test("opens in English, explains Korean phrases and searches its translations", async ({ page }) => {
    await open(page, "/");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Korean memes, explained.");
    await main(page).getByText("Bring it on!", { exact: false }).first().click();
    await expect(main(page).getByText("deuruwa")).toBeVisible();
    // No run of Korean in the page's own text (AC-L3-06).
    expect(await main(page).evaluate((element) => /[가-힣]{10}/.test(element.innerText))).toBe(false);
    await expect(main(page).getByRole("link", { name: "All translated memes" })).toHaveAttribute("href", "/en/explore");
    const box = main(page).getByRole("searchbox");
    await box.fill("parity");
    await box.press("Enter");
    await expect(page).toHaveURL(/\/en\/search\?q=parity$/);
  });
});
