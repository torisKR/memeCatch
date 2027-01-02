// The global picker follows an existing reviewed counterpart with a different
// slug. The B5/renewal-gate pgrich01 fixture is reviewed and linked, but
// not indexed. Reusing the navigable edition does not add SEO alternates.
import { expect, open, test } from "../lib.mjs";

const KO = "/memes/pgrich01-parity-rich";
const EN = "/en/memes/pgrich01-parity-rich-en";

test("the language menu goes directly to the same entry in both directions", async ({ page }) => {
  await open(page, KO);
  const robots = page.locator('meta[name="robots"]');
  const englishAlternate = page.locator('link[rel="alternate"][hreflang="en"]');
  await expect(robots).toHaveAttribute("content", "noindex, follow");
  await expect(englishAlternate).toHaveCount(0);
  const navigations = [];
  page.on("request", (request) => {
    if (request.isNavigationRequest() && request.frame() === page.mainFrame()) {
      navigations.push(new URL(request.url()).pathname);
    }
  });

  const koMenu = page.getByRole("combobox", { name: "언어 선택" });
  await expect(koMenu.locator('option[value="en"]')).toHaveText("🇺🇸 영어");
  await koMenu.selectOption("en");
  await expect(page).toHaveURL((url) => url.pathname === EN);
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Edition rich");
  await expect(robots).toHaveAttribute("content", "noindex, follow");
  await expect(englishAlternate).toHaveCount(0);

  const enMenu = page.getByRole("combobox", { name: "Choose language" });
  await expect(enMenu.locator('option[value="ko"]')).toHaveText("🇰🇷 Korean");
  for (const label of await enMenu.locator("option").allTextContents()) {
    expect(label.replace(/\p{Regional_Indicator}/gu, "").trim()).toMatch(/^[a-zA-Z ()]+$/);
  }
  await enMenu.selectOption("ko");
  await expect(page).toHaveURL((url) => url.pathname === KO);
  await expect(page.locator("html")).toHaveAttribute("lang", "ko");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("패리티 리치");
  await expect(robots).toHaveAttribute("content", "noindex, follow");
  await expect(englishAlternate).toHaveCount(0);
  expect(navigations).toEqual([EN, KO]);
});

test("a Korean entry without a paired English page labels the guide before navigating", async ({ page }) => {
  await open(page, "/memes/pgthin02-parity-thin");
  const menu = page.getByRole("combobox", { name: "언어 선택" });
  await expect(menu.locator('option[value="en"]')).toHaveText("🇺🇸 영어 가이드 (이 글의 번역이 아닙니다)");
  await menu.selectOption("en");
  await expect(page).toHaveURL((url) => url.pathname === "/en/guides");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Korean Meme & Slang Guides in English");
});
