// Existing reviewed fixture, with public sources. The actual correction
// instructions are an English static page; the link never sends a report.
import { expect, open, test } from "../lib.mjs";

const EN = "/en/memes/pgrich01-parity-rich-en";
const LINK = "Suggest a correction";
const PATH = "/en/contact#correction";

test("an English entry links to the existing correction instructions", async ({ page }) => {
  await open(page, EN);
  await expect(page.locator("#meme-sources")).toBeVisible();
  const panel = page.getByRole("complementary", { name: "Editorial corrections" });
  await expect(panel).toBeVisible();
  await expect(panel).toContainText("Spotted an inaccurate translation or broken source? Share the page link and a public source.");
  const action = panel.getByRole("link", { name: LINK, exact: true });
  await expect(page.getByRole("link", { name: LINK, exact: true })).toHaveCount(1);
  await expect(action).toHaveAttribute("href", PATH);

  await action.click();
  await expect(page).toHaveURL(/\/en\/contact#correction$/);
  const instructions = page.locator("#correction");
  await expect(instructions).toBeVisible();
  await expect(instructions).toContainText("Correction report");
  await expect(instructions).toContainText("the page URL, the detail to fix, and a public source link");
});

test("the English correction action does not appear on other editions", async ({ page }) => {
  for (const path of ["/memes/pgrich01-parity-rich", "/ja/memes/pgpas006-parity-passport-ja"]) {
    await open(page, path);
    await expect(page.locator("#meme-summary")).toBeVisible();
    await expect(page.getByRole("complementary", { name: "Editorial corrections" })).toHaveCount(0);
    await expect(page.getByRole("link", { name: LINK, exact: true })).toHaveCount(0);
  }
});
