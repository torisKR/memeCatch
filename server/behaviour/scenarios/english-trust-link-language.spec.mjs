// English trust-page links keep their Korean destinations, while the text
// presented to the English reader inherits English rather than Korean.
import { expect, open, test } from "../lib.mjs";

const PAGES = [
  ["/en/about", "Korean-language About page", "/about", "밈캐치 소개"],
  ["/en/editorial", "Korean corrections log", "/editorial#corrections", "편집 원칙"],
  ["/en/contact", "Korean-language contact page", "/contact", "문의"],
  ["/en/privacy", "Korean Privacy Policy", "/privacy", "개인정보처리방침"],
  ["/en/terms", "Korean Terms of Service", "/terms", "이용약관"],
];

for (const [path, label, destination, heading] of PAGES) {
  test(`English trust link on ${path} is understood before choosing the Korean page`, async ({ page }) => {
    await open(page, path === "/en/contact" ? path + "#correction" : path);
    await expect(page.locator("html")).toHaveAttribute("lang", "en");

    const main = page.getByRole("main");
    const link = main.getByRole("link", { name: label, exact: true });
    await expect(main.locator('a[hreflang="ko"]')).toHaveCount(1);
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute("href", destination);
    await expect(link).toHaveAttribute("hreflang", "ko");
    expect(await link.evaluate((anchor) => anchor.closest("[lang]")?.getAttribute("lang"))).toBe("en");

    // Document alternates still refer to the original paired pages.
    const alternate = page.locator('head link[rel="alternate"][hreflang="ko"]');
    await expect(alternate).toHaveCount(1);
    expect(new URL(await alternate.getAttribute("href"), page.url()).pathname).toBe(destination.split("#")[0]);

    if (path === "/en/contact") {
      await expect(page.locator("#correction")).toContainText("Correction report");
    }
    if (path === "/en/editorial") {
      await expect(main.getByRole("link", { name: "correction instructions" })).toHaveAttribute("href", "/en/contact#correction");
    }

    await link.click();
    await expect(page).toHaveURL((url) => url.pathname + url.hash === destination);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(heading);
    if (destination.endsWith("#corrections")) {
      await expect(page.locator("#corrections")).toBeVisible();
    }
  });
}
