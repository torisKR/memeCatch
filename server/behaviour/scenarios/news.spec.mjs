// /news, closed by the renewal (03-tasks L3, AC-L3-05): the generation news
// page is gone and its address moves once, permanently, to 「이번 주 밈」.
import { expect, open, test } from "../lib.mjs";

test.describe("the generation news", () => {
  test("its address moves once to the weekly series", async ({ page, request }) => {
    const moved = await request.get("/news", { maxRedirects: 0 });
    expect(moved.status()).toBe(301);
    expect(new URL(moved.headers().location, moved.url()).pathname).toBe("/weekly");

    await open(page, "/news");
    await expect(page).toHaveURL(/\/weekly$/);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("이번 주 밈");
  });
});
