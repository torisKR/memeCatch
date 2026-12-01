// Batch B2, /rankings (app/rankings/page.tsx): the two tabs are radio
// inputs and CSS, no script; the seed gives the live board.
import { expect, open, test } from "../lib.mjs";

const tab = (page, name) => page.getByRole("region", { name, exact: true });

test.describe("the rankings", () => {
  test("the tabs show one board at a time", async ({ page }) => {
    await open(page, "/rankings");
    await expect(tab(page, "오늘의 급상승")).toBeVisible();
    await expect(tab(page, "다시 뜨는")).toBeHidden();
    await expect(tab(page, "오늘의 급상승").getByRole("listitem")).toHaveCount(20);
    // No board that is always empty, and no "small sample" chip.
    await expect(page.locator('label[for="rank-tab-week"]')).toHaveCount(0);
    await expect(page.getByText("표본 적음")).toHaveCount(0);

    await page.locator('label[for="rank-tab-again"]').click();
    await expect(tab(page, "다시 뜨는")).toBeVisible();
    await expect(tab(page, "오늘의 급상승")).toBeHidden();
    await expect(tab(page, "다시 뜨는").getByRole("listitem").first()).toContainText("1위");
    // The radio group takes arrow keys too.
    await page.locator("#rank-tab-again").focus();
    await page.keyboard.press("ArrowLeft");
    await expect(tab(page, "오늘의 급상승")).toBeVisible();
  });

  test("an entry opens its meme", async ({ page }) => {
    await open(page, "/rankings");
    const first = tab(page, "오늘의 급상승").getByRole("link").first();
    const href = await first.getAttribute("href");
    await first.click();
    await expect(page).toHaveURL(new RegExp(`${href}$`));
  });
});
