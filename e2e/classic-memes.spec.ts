import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

// 고전짤 만들기 (/studio/classics): pick a painting, caption it, save the PNG with its credit.
// Run against a server: E2E_BASE_URL=http://127.0.0.1:3217 npx playwright test e2e/classic-memes.spec.ts
// CLASSICS_SHOTS=<dir> also saves a full-page screenshot per width.

const PNG_SIGNATURE = "89504e470d0a1a0a";
// The credit band's paper colour (#f4efe6) in renderClassicArtifact.
const CREDIT_BAND = [0xf4, 0xef, 0xe6];

for (const width of [390, 1280]) {
  test(`classic meme is captioned and saved with its credit at ${width}`, async ({ page }) => {
    await page.setViewportSize({ width, height: width < 600 ? 844 : 900 });
    await page.goto("/studio/classics");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("고전짤 만들기");
    await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", "noindex, follow");
    const status = page.locator("[data-classics-status]");
    await expect(status).toContainText("씨름");

    const maker = page.getByRole("region", { name: "그림 고르고 자막 넣기" });
    // The radio is visually hidden; its thumbnail card is what a reader taps.
    await maker.locator("label", { has: page.getByRole("radio", { name: "서당" }) }).click();
    await expect(maker.getByRole("radio", { name: "서당" })).toBeChecked();
    await expect(status).toContainText("서당");
    await expect(maker.getByText("UCI G905-13216434")).toBeVisible();

    await maker.getByLabel("위 자막").fill("시험 범위 나만 몰랐을 때");
    await maker.getByLabel("아래 자막").fill("친구들 반응");
    await maker.getByLabel("말풍선", { exact: true }).fill("저만 몰랐나요?");
    await maker.getByLabel("말풍선 위치").selectOption({ label: "오른쪽 위" });

    // The bottom rows of the PNG are the credit band.
    const band = await page.locator("[data-classics-canvas]").evaluate((canvas: HTMLCanvasElement) => {
      const pixel = canvas.getContext("2d")!.getImageData(4, canvas.height - 4, 1, 1).data;
      return { width: canvas.width, rgb: [pixel[0], pixel[1], pixel[2]] };
    });
    expect(band.width).toBe(1080);
    expect(band.rgb).toEqual(CREDIT_BAND);

    const [download] = await Promise.all([page.waitForEvent("download"), maker.getByRole("button", { name: "PNG 저장" }).click()]);
    expect(download.suggestedFilename()).toBe("memecatch-classic-seodang.png");
    const png = readFileSync(await download.path());
    expect(png.subarray(0, 8).toString("hex")).toBe(PNG_SIGNATURE);
    expect(png.readUInt32BE(16)).toBe(1080);
    await expect(status).toContainText("저장했어요");

    const shots = process.env.CLASSICS_SHOTS;
    if (shots) {
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.screenshot({ path: `${shots}/classics-${width}.png`, fullPage: true });
    }

    // An explanation below picks its painting in the maker without leaving the page.
    await page.getByRole("link", { name: "이 그림으로 만들기 — 타작" }).click();
    await expect(page).toHaveURL(/\/studio\/classics\?work=tajak#classics-maker$/);
    await expect(maker.getByRole("radio", { name: "타작" })).toBeChecked();
    await expect(maker.getByText("UCI G905-13216436")).toBeVisible();
  });
}
