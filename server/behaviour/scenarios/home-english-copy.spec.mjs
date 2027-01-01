// English-only display copy for the three existing starter cards. The
// original Korean search keys still go to the existing search route.
import { expect, open, test } from "../lib.mjs";

test("English starter cards show the original English meanings and readings only", async ({ page }) => {
  await open(page, "/");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  const section = page.getByRole("region", { name: "Three K-memes you can use" });
  await expect(section).toBeVisible();
  const cards = [
    ["오히려 좋아", "ohiryeo joa", "Even better!"],
    ["드루와", "deuruwa", "Bring it on!"],
    ["떡지순례", "tteok-jisullye", "Rice cake pilgrimage"],
  ];
  await expect(section.locator("details")).toHaveCount(cards.length);
  for (const [index, [term, reading, meaning]] of cards.entries()) {
    const details = section.locator("details").nth(index);
    const summary = details.locator("summary");
    await expect(summary).toHaveText(meaning);
    if (await details.getAttribute("open") === null) {
      await summary.click();
    }
    await expect(details.getByText(reading, { exact: true })).toBeVisible();
    const link = details.getByRole("link", { name: `Look up “${meaning}” →`, exact: true });
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute("href", `/en/search?q=${encodeURIComponent(term)}`);
    expect((await details.innerText()).match(/\p{Script=Hangul}/gu)).toBeNull();
  }
  await expect(section.locator("summary")).toHaveCount(3);
  expect((await section.innerText()).match(/\p{Script=Hangul}/gu)).toBeNull();
});
