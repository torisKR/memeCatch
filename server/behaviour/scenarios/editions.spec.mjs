// Batch B5, the translated editions' pages besides the home (home.spec.mjs):
// /{locale}/meme-cards, /{locale}/rankings and /{locale}/search, on
// seeds/b2b-seed.sql and b5-seed.sql.
import { databaseSql, expect, expirePageCaches, open, recordEvents, sentEvents, sqlText, test } from "../lib.mjs";

const reveal = (page) => page.locator("section").filter({ has: page.locator("#meme-card-reveal-title") });

test.describe("an edition's meme cards", () => {
  test("the gallery in English; choosing a card moves the address to /meme-cards", async ({ page }) => {
    await open(page, "/en/meme-cards");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Scratch a meme. Collect your taste.");
    await expect(page.getByRole("heading", { name: "Browse cards" })).toBeVisible();
    await page.getByRole("button", { name: "Choose unrevealed card 3", exact: true }).click();
    await expect(page).toHaveURL(/\/meme-cards\?card=mc-\d{4}#reveal$/);
    // Next's copy turns Korean here (the address lost its prefix), Axum's
    // stays English (PLAN.md B5-4): only what both do is asserted.
    await expect(reveal(page).getByRole("heading", { level: 2 })).toBeVisible();
  });
});

test.describe("an edition's rankings", () => {
  test("the Korean board in another language's frame, right to left for Arabic", async ({ page }) => {
    await open(page, "/ar/rankings");
    await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("밈캐치 내 급상승");
    await expect(page.getByRole("radio")).toHaveCount(2);
    await page.locator('label[for="rank-tab-again"]').click();
    await expect(page.locator("#rank-tab-again")).toBeChecked();
  });
});

test.describe("an edition's search", () => {
  const box = (page) => page.locator("#search-q");
  const summary = (page) => page.getByRole("region", { name: "Search results" }).locator("p").first();

  const popularTerms = async (page) => JSON.parse(await page.locator("[data-search-box]").getAttribute("data-search-box")).popular;
  const koreanScript = /[\u1100-\u11ff\u302e-\u302f\u3130-\u318f\u3200-\u321e\u3260-\u327e\ua960-\ua97f\uac00-\ud7ff\uffa0-\uffdc]/u;
  const suggestions = (page, query) => page.evaluate(async (q) => {
    const response = await fetch(`/_axum/en/search/suggestions?q=${encodeURIComponent(q)}`);
    return { status: response.status, items: await response.json() };
  }, query);

  test("English results in place, with no untranslated cards or fallback trending", async ({ page }) => {
    await recordEvents(page);
    await open(page, "/en/search");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Search Korean memes");
    await expect(box(page)).toBeFocused();
    await expect(box(page)).toHaveAttribute("placeholder", "What meme are you looking for?");
    // The baseline seeds have Korean trending rows but none with a current
    // reviewed English overlay. Do not advertise empty popular/trending
    // sections or silently fill them with Korean cards.
    expect(await popularTerms(page)).toEqual([]);
    await expect(page.getByText("Popular searches")).toHaveCount(0);
    await expect(page.getByText("Search by meme name or Korean initials")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Trending now" })).toHaveCount(0);
    await page.evaluate(() => { window.stillHere = true; });

    await box(page).fill("카드");
    await expect(page).toHaveURL(/\/en\/search\?q=%EC%B9%B4%EB%93%9C$/);
    const results = page.getByRole("region", { name: "Search results" });
    await expect(results.locator('a[href^="/en/memes/pgb2art1-"]')).toHaveCount(1);
    const cards = results.locator('div[data-track="search_result_click"] > ul > li');
    const resultCount = await cards.count();
    expect(resultCount).toBeGreaterThan(0);
    await expect(summary(page)).toHaveText(`${resultCount} result${resultCount === 1 ? "" : "s"}.`);
    await expect(box(page)).toHaveValue("카드");
    await expect(results.locator('a[href^="/en/memes/"]')).toHaveCount(resultCount);
    await expect(results.locator('a[href^="/memes/"]')).toHaveCount(0);
    await expect(results.getByText("Korean original")).toHaveCount(0);
    for (const card of await cards.all()) expect(await card.innerText()).not.toMatch(koreanScript);
    const reviewed = await suggestions(page, "카드");
    expect(reviewed.status).toBe(200);
    expect(reviewed.items.some(({ short_id }) => short_id === "pgb2art1")).toBe(true);
    for (const item of reviewed.items) {
      expect(item.href).toMatch(/^\/en\/memes\//);
      expect(item.title + item.summary).not.toMatch(koreanScript);
    }
    await expect(page.getByRole("heading", { name: "Trending now" })).toHaveCount(0);
    await page.waitForTimeout(1300);

    // Matching Korean-language entries, but none of these results has a
    // reviewed English overlay: count zero and offer a deliberate choice.
    await box(page).fill("밈");
    await expect(page).toHaveURL(/\?q=%EB%B0%88$/);
    const recovery = page.getByRole("status").filter({ hasText: "No reviewed English translation available" });
    await expect(recovery).toBeVisible();
    await expect(recovery.getByRole("link", { name: "Search Korean-language entries" })).toHaveAttribute("href", "/search?q=%EB%B0%88");
    expect(await recovery.innerText()).not.toMatch(koreanScript);
    await expect(results).toHaveCount(0);
    await expect(page.getByRole("heading", { name: "Trending now" })).toHaveCount(0);
    expect(await suggestions(page, "밈")).toEqual({ status: 200, items: [] });
    await page.waitForTimeout(1300);

    await box(page).fill("zzzqqq");
    const missing = page.getByRole("status").filter({ hasText: "We do not know this meme yet" });
    await expect(missing).toBeVisible();
    await expect(missing.getByRole("link", { name: "Submit “zzzqqq”" })).toHaveAttribute("href", "/submit?name=zzzqqq");
    await expect(page.getByRole("heading", { name: "Trending now" })).toHaveCount(0);
    await page.waitForTimeout(1300);

    await box(page).fill("");
    await expect(page).toHaveURL(/\/en\/search$/);
    expect(await page.evaluate(() => window.stillHere)).toBe(true);
    const events = (await sentEvents(page)).filter(([name]) => name.startsWith("search_"));
    expect(events).toEqual([
      ["search_submit", { result_count: resultCount }],
      ["search_submit", { result_count: 0 }],
      ["search_no_result", {}],
      ["search_submit", { result_count: 0 }],
      ["search_no_result", {}],
    ]);
  });

  test("reviewed English trending and popular terms are usable, not Korean fallbacks", async ({ page }) => {
    // The shared disposable B5 fixtures have reviewed English translations
    // for these three public entries; pgb2ver6 is a public untranslated
    // control. Temporarily make all four current-year trending candidates.
    const ids = "'pgb2art1','pgpas006','pgrich01','pgb2ver6'";
    const snapshotSql = `select json_agg(json_build_object(
      'short_id', short_id, 'origin_year', origin_year, 'trend_score', trend_score,
      'updated_at', updated_at) order by short_id)
      from public.memes where short_id in (${ids});`;
    const snapshot = databaseSql(snapshotSql);
    expect(JSON.parse(snapshot)).toHaveLength(4);
    try {
      // No revision changes: the tested translations remain current.
      databaseSql(`begin; set local session_replication_role = replica;
        update public.memes set origin_year=2026, trend_score=case short_id
          when 'pgb2ver6' then 10004 when 'pgb2art1' then 10003
          when 'pgpas006' then 10002 else 10001 end
        where short_id in (${ids}); commit;`);
      await expirePageCaches();
      // Prove the untranslated control really is in the underlying trending
      // candidates: Korean browsing must still be able to find it.
      await open(page, "/search");
      const koreanTrending = page.locator('section[aria-labelledby="search-trending"]');
      await expect(koreanTrending.getByRole("heading", { name: "오늘의 급상승" })).toBeVisible();
      await expect(koreanTrending.locator('a[href^="/memes/pgb2ver6-"]')).toHaveCount(1);

      await open(page, "/en/search");
      const popular = await popularTerms(page);
      expect(popular).toEqual(expect.arrayContaining(["Edition art1", "Parity Passport", "Edition rich"]));
      for (const term of popular) expect(term).not.toMatch(koreanScript);
      const trending = page.locator('section[aria-labelledby="search-trending"]');
      await expect(trending.getByRole("heading", { name: "Trending now" })).toBeVisible();
      for (const id of ["pgb2art1", "pgpas006", "pgrich01"]) {
        await expect(trending.locator(`a[href^="/en/memes/${id}-"]`)).toHaveCount(1);
      }
      await expect(trending.locator('a[href^="/memes/"]')).toHaveCount(0);
      await expect(trending.locator('a[href*="pgb2ver6"]')).toHaveCount(0);
      expect(await trending.innerText()).not.toMatch(koreanScript);

      // A visible reviewed popular term actually performs an English search.
      const chip = page.getByText("Popular searches").locator("xpath=..").getByRole("button", { name: "Edition art1", exact: true });
      await expect(chip).toBeVisible();
      await chip.click();
      await expect(box(page)).toHaveValue("Edition art1");
      await expect.poll(() => new URL(page.url()).searchParams.get("q")).toBe("Edition art1");
      const results = page.getByRole("region", { name: "Search results" });
      await expect(results.locator('a[href^="/en/memes/pgb2art1-"]')).toHaveCount(1);
      await expect(results.locator('a[href^="/memes/"]')).toHaveCount(0);
      await expect(summary(page)).toHaveText("1 result for “Edition art1”.");

      // No matching English meme can still show reviewed English trending.
      await box(page).fill("zzzqqq");
      await expect(page.getByRole("status").filter({ hasText: "We do not know this meme yet" })).toBeVisible();
      await expect(trending.getByRole("heading", { name: "Trending now" })).toBeVisible();
      await expect(trending.locator('a[href^="/en/memes/pgb2art1-"]')).toHaveCount(1);
      await expect(trending.locator('a[href^="/memes/"]')).toHaveCount(0);
      await expect(trending.locator('a[href*="pgb2ver6"]')).toHaveCount(0);
    } finally {
      databaseSql(`begin; set local session_replication_role = replica;
        update public.memes m set origin_year=p.origin_year, trend_score=p.trend_score, updated_at=p.updated_at
        from jsonb_to_recordset(${sqlText(snapshot)}::jsonb)
          as p(short_id text, origin_year integer, trend_score double precision, updated_at timestamptz)
        where m.short_id=p.short_id; commit;`);
      await expirePageCaches();
      expect(databaseSql(snapshotSql)).toBe(snapshot);
    }
  });

  test("English recovery preserves the query only through a deliberate Korean search", async ({ page }) => {
    const nonsense = "zzzqqq쀫쩁쀯";
    const encoded = encodeURIComponent(nonsense);
    await open(page, `/en/search?q=${encoded}`);
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(box(page)).toHaveValue(nonsense);
    const missing = page.getByRole("status").filter({ hasText: "We do not know this meme yet" });
    await expect(missing).toBeVisible();
    await expect(missing.getByRole("link", { name: "Submit this meme" })).toHaveAttribute("href", `/submit?name=${encoded}`);
    expect(await missing.innerText()).not.toMatch(koreanScript);

    await open(page, "/en/search?q=%EB%B0%88");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(box(page)).toHaveValue("밈");
    const recovery = page.getByRole("status").filter({ hasText: "No reviewed English translation available" });
    await expect(recovery).toBeVisible();
    const korean = recovery.getByRole("link", { name: "Search Korean-language entries" });
    await expect(korean).toHaveAttribute("href", "/search?q=%EB%B0%88");
    expect(await recovery.innerText()).not.toMatch(koreanScript);
    await korean.click();
    await expect(page).toHaveURL(/\/search\?q=%EB%B0%88$/);
    expect(new URL(page.url()).pathname).toBe("/search");
    await expect(page.locator("html")).toHaveAttribute("lang", "ko");
    await expect(box(page)).toHaveValue("밈");
    await expect(page.getByRole("region", { name: "검색 결과" }).locator("p").first()).toHaveText("‘밈’ 검색 결과 20개예요.");
  });

  test("recent terms in the edition's words; a suggestion opens the Korean page", async ({ page }) => {
    await open(page, "/ja/search");
    await box(page).fill("밈");
    await box(page).press("Enter");
    await expect(page).toHaveURL(/\/ja\/search\?q=%EB%B0%88$/);
    await box(page).fill("");
    await box(page).blur();
    await box(page).focus();
    await expect(page.getByText("最近の検索")).toBeVisible();
    await expect(page.getByRole("button", { name: "最近の検索を削除 '밈'" })).toBeVisible();

    await box(page).fill("밈");
    await box(page).blur();
    await box(page).focus();
    const options = page.getByRole("listbox", { name: "検索候補" }).getByRole("option");
    await expect(options).toHaveCount(6);
    await box(page).press("ArrowDown");
    await box(page).press("Enter");
    await expect(page).toHaveURL(/\/memes\/[a-zA-Z0-9]+-/);
    expect(new URL(page.url()).pathname.startsWith("/ja/")).toBe(false);
  });
});

// /{locale}/memes/{key}: the reviewed translation of a meme.
test.describe("an edition's meme document", () => {
  // Next's service worker would answer the page's fetches before page.route.
  test.use({ serviceWorkers: "block" });
  const PNG = Buffer.from(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
    "base64",
  );

  test("its languages, the passport's translated variant, and a related translation", async ({ page }) => {
    await open(page, "/en/memes/pgpas006-parity-passport");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    const languages = page.getByRole("navigation", { name: "Available languages" });
    const korean = languages.getByRole("link", { name: "Korean-language edition" });
    await expect(korean).toHaveAttribute("href", "/memes/pgpas006-parity-passport");
    await expect(korean).toHaveAttribute("hreflang", "ko");
    await expect(languages.getByRole("link", { name: "English" })).toHaveAttribute("aria-current", "page");
    await expect(languages.getByRole("link", { name: "Japanese", exact: true })).toHaveAttribute("href", "/ja/memes/pgpas006-parity-passport-ja");
    // The Korean entry is opened only after an explicit choice.
    await korean.click();
    await expect(page).toHaveURL(/\/memes\/pgpas006-parity-passport$/);
    await expect(page.locator("html")).toHaveAttribute("lang", "ko");
    await expect(page.getByRole("heading", { level: 1 })).toContainText("패리티 패스포트");
    await open(page, "/en/memes/pgpas006-parity-passport");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { name: "What should I be careful about?" })).toBeVisible();
    const passport = page.getByRole("region", { name: "Where does this meme travel?" });
    await expect(passport.getByRole("link")).toHaveCount(1);
    await passport.getByRole("link", { name: /Edition rich/ }).click();
    await expect(page).toHaveURL(/\/en\/memes\/pgrich01-parity-rich-en$/);

    // Related memes are memes with a real relation (two shared tags, the same
    // work or a semantic neighbour), never the same category to fill the row
    // (02-plan §6.2, AC-L1-07): pgb2art1 has none, so no section.
    await open(page, "/en/memes/pgb2art1-pgb2art1-en");
    await expect(page.locator("h1")).toBeVisible();
    await expect(page.getByRole("region", { name: "Related memes" })).toHaveCount(0);
  });

  test("saving asks to sign in, and the card export speaks the edition's language", async ({ page }) => {
    const asked = [];
    await page.route("**/memes/pgpas006/export?*", (route) => {
      asked.push(new URL(route.request().url()).search);
      return route.fulfill({ status: 200, contentType: "image/png", body: PNG });
    });
    await open(page, "/ja/memes/pgpas006-parity-passport-ja");
    await page.getByRole("button", { name: "このミームを保存" }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
    await page.keyboard.press("Escape");

    await page.getByRole("button", { name: "カード書き出し" }).click();
    const panel = page.getByRole("region", { name: "ミームカードとして保存" });
    const downloaded = page.waitForEvent("download");
    await panel.getByRole("button", { name: "ダウンロード" }).click();
    expect((await downloaded).suggestedFilename()).toBe("memecatch-pgpas006-classic-card.png");
    expect(asked).toEqual(["?template=classic&format=card&locale=ja"]);
  });

  test.describe("sharing", () => {
    test.use({ permissions: ["clipboard-read", "clipboard-write"] });

    test("without a share sheet, the link is copied and said so", async ({ page, baseURL }) => {
      await page.addInitScript(() => { delete Navigator.prototype.share; });
      await open(page, "/en/memes/pgb2art1-pgb2art1-en");
      await page.getByRole("button", { name: "Share", exact: true }).click();
      await expect(page.getByRole("status").filter({ hasText: "Link copied." })).toHaveCount(1);
      expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(
        `${new URL(baseURL).origin}/en/memes/pgb2art1-pgb2art1-en?utm_source=share&utm_medium=link`,
      );
    });
  });

  test("a TikTok-only document keeps its localized player with noindex", async ({ page }) => {
    const youtube = "where content_id = left(md5('pgb2tik3'),11) and platform='YouTube'";
    databaseSql(`update public.meme_contents set availability='dead' ${youtube}`);
    try {
      await expirePageCaches();
      await page.route(/^https:\/\/www\.tiktok\.com\//, (route) =>
        route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html><title>player</title>" }));
      await page.route("**/api/oembed?*", (route) => route.fulfill({ status: 502, contentType: "application/json", body: "{}" }));
      await open(page, "/en/memes/pgb2tik3-pgb2tik3-en");
      await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", "noindex, follow");
      await expect(page.getByText("If the video appears blank, open it directly on TikTok.")).toBeVisible();
      await expect(page.getByRole("link", { name: "View on TikTok" })).toBeVisible();
      const player = page.locator("figure").filter({ has: page.locator('iframe[src^="https://www.tiktok.com/player/v1/"]') });
      await expect(player).toHaveCount(1);
      await expect(player.getByRole("alert")).toHaveCount(0);
    } finally {
      databaseSql(`update public.meme_contents set availability='unchecked' ${youtube}`);
      await expirePageCaches();
    }
  });
});
