// Batch B3, the Korean meme document: what its sections do below the answer
// card (the frame and saving are in frame.spec.mjs and account.spec.mjs). On
// seeds/seed.sql and seeds/b3-seed.sql.
import { MEME, databaseSql, expect, expirePageCaches, open, requestsDuring, sqlText, test } from "../lib.mjs";

// components/export-button.tsx. The PNG is answered here: what is compared
// is the request and the download, not Next's image renderer.
test.describe("the card export", () => {
  const PNG = Buffer.from(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
    "base64",
  );

  test("opens in place, keeps the choices, downloads the chosen card and closes", async ({ page }) => {
    const asked = [];
    await page.route("**/memes/pgrich01/export?*", (route) => {
      asked.push(new URL(route.request().url()).search);
      return route.fulfill({ status: 200, contentType: "image/png", body: PNG });
    });
    await open(page, MEME.path);
    await page.getByRole("button", { name: "카드 내보내기" }).click();
    const panel = page.getByRole("region", { name: "밈 카드로 저장" });
    await expect(panel).toBeVisible();
    await expect(page.getByRole("button", { name: "카드 내보내기" })).toHaveCount(0);
    await expect(panel.getByRole("button", { name: "클래식" })).toHaveAttribute("aria-pressed", "true");
    await expect(panel.getByRole("button", { name: "미니멀" })).toHaveAttribute("aria-pressed", "false");
    await expect(panel.getByRole("button", { name: "카드", exact: true })).toHaveAttribute("aria-pressed", "true");
    await expect(panel).toContainText("저장한 카드에는 catchmeme.com 표시가 들어가요.");

    await panel.getByRole("button", { name: "미니멀" }).click();
    await panel.getByRole("button", { name: "스토리" }).click();
    await expect(panel.getByRole("button", { name: "미니멀" })).toHaveAttribute("aria-pressed", "true");
    await expect(panel.getByRole("button", { name: "클래식" })).toHaveAttribute("aria-pressed", "false");
    await expect(panel.getByRole("button", { name: "스토리" })).toHaveAttribute("aria-pressed", "true");

    const downloaded = page.waitForEvent("download");
    const requests = await requestsDuring(page, () => panel.getByRole("button", { name: "다운로드" }).click());
    expect((await downloaded).suggestedFilename()).toBe("memecatch-pgrich01-minimal-story.png");
    expect(asked).toEqual(["?template=minimal&format=story"]);
    expect(requests.filter((request) => request.path.includes("/export"))).toEqual([
      { method: "GET", path: "/memes/pgrich01/export", body: null, shape: null },
    ]);

    await panel.getByRole("button", { name: "닫기" }).click();
    await expect(page.getByRole("region", { name: "밈 카드로 저장" })).toHaveCount(0);
    await page.getByRole("button", { name: "카드 내보내기" }).click();
    await expect(page.getByRole("region", { name: "밈 카드로 저장" }).getByRole("button", { name: "미니멀" })).toHaveAttribute("aria-pressed", "true");
  });

  test("says so while rendering and when the export fails, until the next choice", async ({ page }) => {
    let release;
    const held = new Promise((resolve) => (release = resolve));
    await page.route("**/memes/pgrich01/export?*", async (route) => {
      await held;
      await route.fulfill({ status: 500, body: "" });
    });
    await open(page, MEME.path);
    await page.getByRole("button", { name: "카드 내보내기" }).click();
    const panel = page.getByRole("region", { name: "밈 카드로 저장" });
    await panel.getByRole("button", { name: "다운로드" }).click();
    await expect(panel.getByRole("button", { name: "만드는 중…" })).toBeDisabled();
    release();
    await expect(panel.getByText("저장에 실패했어요. 다시 시도해 주세요.")).toBeVisible();
    await expect(panel.getByRole("button", { name: "다운로드" })).toBeEnabled();
    await panel.getByRole("button", { name: "볼드" }).click();
    await expect(panel.getByText("저장에 실패했어요. 다시 시도해 주세요.")).toHaveCount(0);
  });

  test("speaks the language chosen in place", async ({ page }) => {
    await open(page, MEME.path);
    await page.getByRole("combobox", { name: "언어 선택" }).selectOption("ar");
    await expect(page.locator("html")).toHaveAttribute("lang", "ar");
    await page.getByRole("button", { name: "Export card" }).click();
    const panel = page.getByRole("region", { name: "Save as meme card" });
    await expect(panel.getByRole("button", { name: "Classic" })).toHaveAttribute("aria-pressed", "true");
    await expect(panel.getByRole("button", { name: "Download" })).toBeVisible();
  });
});

// The renewal's document (02-plan §6.2) has no "비슷한 밈" stream, no
// "이어서 읽을 밈" and no link to the full list: only "관련 밈", for memes
// with a real relation (tests/renewal_detail.rs, e2e/renewal-detail.spec.ts).
test.describe("the links to other memes", () => {
  test("no stream of other memes fills the page", async ({ page }) => {
    await open(page, MEME.path);
    await expect(page.getByRole("region", { name: "비슷한 밈" })).toHaveCount(0);
    await expect(page.getByRole("region", { name: "이어서 읽을 밈" })).toHaveCount(0);
    await expect(page.getByRole("link", { name: "밈 전체 목록(가나다순) 보기" })).toHaveCount(0);
  });
});

// components/meme-contribute.tsx. Next submits with its server action, the
// native page posts to /api/memes/contribution: either is accepted by name.
const THIN = "/memes/pgthin02-parity-thin";
const THIN_ID = "00000000-0000-4000-8000-000000000002";
const SUBMITTED = (request) => request.method === "POST" && ["/api/memes/contribution"].includes(request.path);

test.describe("the contribution form", () => {
  test("its summary opens it on the source tab, and the button waits for the fields", async ({ page }) => {
    await open(page, THIN);
    const form = page.locator("details#contribute");
    await expect(form).not.toHaveAttribute("open");
    // The editorial block's folded form (02-plan §6.2 "접힌 보태기").
    await form.getByText("출처·예문 보태기").click();
    await expect(form).toHaveAttribute("open");
    await expect(form.getByRole("radio", { name: "출처 링크" })).toBeChecked();
    const send = form.getByRole("button", { name: "검수 요청 보내기" });
    await expect(send).toBeDisabled();
    await form.getByRole("textbox", { name: "링크" }).fill("   ");
    await expect(send).toBeDisabled();
    await form.getByRole("textbox", { name: "링크" }).fill("https://news.example.org/x");
    await expect(send).toBeEnabled();

    await form.getByText("사용 예문").click();
    await expect(form.getByRole("radio", { name: "사용 예문" })).toBeChecked();
    await expect(form.getByRole("textbox", { name: "링크" })).toHaveCount(0);
    await expect(send).toBeDisabled();
    await form.getByRole("textbox", { name: "어떤 상황에서 썼나요?" }).fill("단톡방");
    await expect(send).toBeDisabled();
    await form.getByRole("textbox", { name: "실제로 쓴 문장" }).fill("패리티 씬이네");
    await expect(send).toBeEnabled();
    // Back to the source tab: what was typed there is still there.
    await form.getByText("출처 링크").click();
    await expect(form.getByRole("textbox", { name: "링크" })).toHaveValue("https://news.example.org/x");
    await expect(form.getByRole("textbox", { name: "어떤 상황에서 썼나요?" })).toHaveCount(0);
  });

  test("signed out, sending asks to sign in and links back to the tab", async ({ page }) => {
    await open(page, `${THIN}#contribute-source`);
    const form = page.locator("details#contribute");
    await expect(form).toHaveAttribute("open");
    await form.getByRole("textbox", { name: "링크" }).fill("https://news.example.org/signed-out");
    const sent = await requestsDuring(page, () => form.getByRole("button", { name: "검수 요청 보내기" }).click());
    expect(sent.filter(SUBMITTED)).toHaveLength(1);
    const alert = form.getByRole("alert");
    await expect(alert).toHaveText("로그인하면 제보할 수 있어요. 로그인하고 이어서 쓰기");
    await expect(alert.getByRole("link", { name: "로그인하고 이어서 쓰기" }))
      .toHaveAttribute("href", `/login?next=${encodeURIComponent(`${THIN}#contribute-source`)}`);
  });

  test("signed in, an example is stored for review with the credit choice, and the fields empty", async ({ page, signIn }) => {
    const session = await signIn("user");
    await open(page, `${THIN}#contribute-example`);
    const form = page.locator("details#contribute");
    await form.getByRole("textbox", { name: "어떤 상황에서 썼나요?" }).fill("  시험이 끝났을 때  ");
    await form.getByRole("textbox", { name: "실제로 쓴 문장" }).fill(`패리티 씬 ${session.userId}`);
    await form.getByRole("checkbox", { name: "반영되면 내 닉네임을 기여자로 표시해 주세요" }).check();
    const sent = await requestsDuring(page, () => form.getByRole("button", { name: "검수 요청 보내기" }).click());
    expect(sent.filter(SUBMITTED)).toHaveLength(1);
    await expect(form.getByRole("status")).toHaveText("고마워요! 검수를 거쳐 반영되면 「함께 채운 사람」에 닉네임이 올라가요.");
    await expect(form.getByRole("textbox", { name: "어떤 상황에서 썼나요?" })).toHaveValue("");
    await expect(form.getByRole("textbox", { name: "실제로 쓴 문장" })).toHaveValue("");
    await expect(form.getByRole("checkbox")).toBeChecked();
    const row = databaseSql(`select meme_id, kind, source_url, note, example_situation, example_text, credit_public, status
                               from public.meme_contributions where contributor_id = ${sqlText(session.userId)}::uuid`);
    expect(row).toBe(`${THIN_ID}|example|||시험이 끝났을 때|패리티 씬 ${session.userId}|t|pending`);
  });

  test("signed in, the database's refusal is said in the form's words", async ({ page, signIn }) => {
    const session = await signIn("user");
    await open(page, `${MEME.path}#contribute-source`);
    const form = page.locator("details#contribute");
    await form.getByRole("textbox", { name: "링크" }).fill("https://news.example.org/articles/parity-rich");
    await form.getByRole("textbox", { name: "어떤 자료인가요? (선택)" }).fill("이미 있는 기사");
    await form.getByRole("button", { name: "검수 요청 보내기" }).click();
    await expect(form.getByRole("alert")).toHaveText("이미 이 문서에 연결된 링크예요.");
    await expect(form.getByRole("textbox", { name: "링크" })).toHaveValue("https://news.example.org/articles/parity-rich");
    expect(databaseSql(`select count(*) from public.meme_contributions where contributor_id = ${sqlText(session.userId)}::uuid`)).toBe("0");
  });
});

// The renewal dropped the sign-in invite from the document (02-plan §6.2):
// the same block on every page is a template, not content.
test.describe("the sign-in invite", () => {
  test("neither a guest nor a member sees one", async ({ page, signIn }) => {
    await open(page, MEME.path);
    await expect(page.getByRole("complementary", { name: "로그인 안내" })).toHaveCount(0);
    await expect(page.getByText("로그인하면 밈캐치를 200% 즐길 수 있어요")).toHaveCount(0);
    await signIn("user");
    await open(page, MEME.path);
    await expect(page.locator("header").getByRole("link", { name: "로그인", exact: true })).toHaveCount(0);
    await expect(page.getByText("로그인하면 밈캐치를 200% 즐길 수 있어요")).toHaveCount(0);
  });
});

// components/meme-market-passport.tsx: a reviewed variant is a link.
test.describe("the market passport", () => {
  test("lists the reviewed markets and opens a reviewed variant", async ({ page }) => {
    await open(page, "/memes/pgpas006-parity-passport");
    const passport = page.getByRole("region", { name: "이 밈은 어디에서 어떻게 쓰이나요?" });
    await expect(passport.getByRole("article")).toHaveCount(2);
    await expect(passport.getByRole("article").first()).toContainText("현재 사용 시장");
    await expect(passport.getByRole("link")).toHaveCount(1);
    await passport.getByRole("link", { name: /현지 변형/ }).click();
    await expect(page).toHaveURL(/\/memes\/pgrich01-parity-rich$/);
  });
});

// components/context-nav.tsx: a meme opened from a collection.
test.describe("the collection navigation", () => {
  test("steps to the next meme of the collection and back to the collection", async ({ page }) => {
    // The collections that keep their cards link with a context (lists.spec.mjs).
    await open(page, "/memes/pgrich01-parity-rich?ctx=beginner&prev=%2Fmemes%2Fpgthin02-parity-thin&next=%2Fmemes%2Fpgevt004-parity-event&i=2&total=10");
    const nav = page.getByRole("navigation", { name: "밈 입문 — 왕초보 필수 밈 이어보기" });
    const collection = nav.getByRole("link", { name: "밈 입문 — 왕초보 필수 밈" });
    await expect(collection).toHaveAttribute("href", "/collections/beginner");
    await expect(collection).toHaveText("밈 입문 — 왕초보 필수 밈(2/10)");
    await nav.getByRole("link", { name: "다음", exact: true }).click();
    await expect(page).toHaveURL(/\/memes\/pgevt004-parity-event$/);
    await expect(page.getByRole("navigation", { name: /이어보기$/ })).toHaveCount(0);
  });
});

// components/house-original-visual.tsx: a house original's card and storyboard.
test.describe("a house original", () => {
  test("shows its card and switches to the storyboard and back", async ({ page }) => {
    await open(page, "/memes/pgown009-parity-original");
    const slot = page.getByRole("region", { name: "대표 콘텐츠" });
    await expect(slot.getByRole("img", { name: "패리티 오리지널 자체 밈 카드" })).toBeVisible();
    await slot.getByRole("button", { name: "🎬 숏폼 스토리보드" }).click();
    await expect(slot.getByRole("img")).toHaveCount(0);
    await expect(slot).toContainText("\"패리티 오리지널\" 요즘 대세 밈 30초 완성");
    await expect(slot).toContainText("Scene 4 (00:12 - 00:15)");
    await slot.getByRole("button", { name: "🎨 밈 카드" }).click();
    await expect(slot.getByRole("img", { name: "패리티 오리지널 자체 밈 카드" })).toBeVisible();
    await expect(slot).not.toContainText("Scene 1");
    await expect(page.getByRole("heading", { name: "어떻게 만들었나요?" })).toBeVisible();
  });
});

// What the page reports to Google Analytics from its sections: tracked links
// (components/tracked-block.tsx), the collection steps and a contribution.
// Needs both servers built and started with NEXT_PUBLIC_GA_ID.
async function recordGaEvents(page) {
  await page.route("https://www.googletagmanager.com/**", (route) => route.abort());
  await page.route(/^https:\/\/(news|sports|tv)\.example\.org\//, (route) => route.fulfill({ status: 200, body: "" }));
  await page.route(/^https:\/\/(namu\.wiki|ko\.wikipedia\.org)\//, (route) => route.fulfill({ status: 200, body: "" }));
  await page.addInitScript(() => {
    let layer;
    Object.defineProperty(window, "dataLayer", {
      configurable: true,
      get: () => layer,
      set(value) {
        layer = value;
        const push = value.push.bind(value);
        value.push = (...items) => {
          for (const item of items) {
            const args = Array.from(item);
            if (args[0] !== "event") continue;
            const seen = JSON.parse(sessionStorage.getItem("ga-events") || "[]");
            sessionStorage.setItem("ga-events", JSON.stringify([...seen, args.slice(1)]));
          }
          return push(...items);
        };
      },
    });
  });
}
const gaEvents = (page, name) =>
  page.evaluate((wanted) => JSON.parse(sessionStorage.getItem("ga-events") || "[]").filter(([event]) => event === wanted), name);

test.describe("what the sections report", () => {
  test("a source link, the editorial block's report link, and a collection step", async ({ page }) => {
    await recordGaEvents(page);
    await open(page, MEME.path);
    const evidence = page.getByRole("region", { name: "출처", exact: true });
    const popup = page.waitForEvent("popup");
    await evidence.getByRole("link", { name: /패리티 리치가 퍼진 과정/ }).click();
    await (await popup).close();
    expect(await gaEvents(page, "meme_source_opened")).toEqual([
      ["meme_source_opened", { short_id: "pgrich01", platform: "other", to: "https://news.example.org/articles/parity-rich" }],
    ]);

    // The trust and status notes are gone (02-plan §6.2); the editorial block
    // says where to report a mistake.
    await open(page, THIN);
    await page.route("**/contact", (route) => route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html><title>contact</title>" }));
    await page.getByRole("region", { name: "편집 정보" }).getByRole("link", { name: "틀린 곳 알리기" }).click();
    await expect(page).toHaveURL(/\/contact$/);
    expect(await gaEvents(page, "correction_report_started")).toEqual([
      ["correction_report_started", { short_id: "pgthin02", from: "editorial", to: "/contact" }],
    ]);

    await open(page, "/memes/pgrich01-parity-rich?ctx=beginner&prev=%2Fmemes%2Fpgthin02-parity-thin&i=2&total=10");
    await page.getByRole("navigation", { name: "밈 입문 — 왕초보 필수 밈 이어보기" }).getByRole("link", { name: "이전", exact: true }).click();
    await expect(page).toHaveURL(/\/memes\/pgthin02-parity-thin$/);
    expect(await gaEvents(page, "context_nav")).toEqual([["context_nav", { dir: "prev", ctx: "beginner" }]]);
  });

  test("a contribution that was taken", async ({ page, signIn }) => {
    await recordGaEvents(page);
    await signIn("user");
    await open(page, `${THIN}#contribute-source`);
    const form = page.locator("details#contribute");
    await form.getByRole("textbox", { name: "링크" }).fill(`https://news.example.org/tracked-${Date.now()}`);
    await form.getByRole("button", { name: "검수 요청 보내기" }).click();
    await expect(form.getByRole("status")).toHaveText("고마워요! 검수를 거쳐 이 문서에 반영할게요.");
    expect(await gaEvents(page, "meme_contribution_submitted")).toEqual([
      ["meme_contribution_submitted", { short_id: "pgthin02", kind: "source" }],
    ]);
  });
});

// components/meme-embed.tsx and related-video-list.tsx. Nothing leaves the
// machine: the players, stills and Next's oEmbed check are answered here.
const PIXEL_GIF = Buffer.from("R0lGODlhAQABAIAAAP///wAAACH5BAEAAAAALAAAAAABAAEAAAICRAEAOw==", "base64");
async function stubPlayers(page, oembed) {
  await page.route(/^https:\/\/(www\.youtube-nocookie\.com|www\.tiktok\.com|www\.instagram\.com)\//, (route) =>
    route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html><title>player</title>" }));
  await page.route(/^https:\/\/i\.ytimg\.com\//, (route) => route.fulfill({ status: 200, contentType: "image/gif", body: PIXEL_GIF }));
  await page.route("**/api/oembed?*", (route) => route.fulfill(oembed));
}

test.describe("the media", () => {
  // L1's player (02-plan §6.2): a still with a play button, and the player
  // only once it is pressed; the other scenes are stills of their own.
  test("the scene plays in place only when it is pressed", async ({ page }) => {
    await stubPlayers(page, { status: 502, contentType: "application/json", body: "{}" });
    await open(page, "/memes/pgvid012-parity-video");
    const slot = page.getByRole("region", { name: "대표 콘텐츠" });
    await expect(slot.locator("iframe")).toHaveCount(0);
    await slot.getByRole("button", { name: "패리티 영상 장면 재생" }).click();
    await expect(slot.locator("iframe")).toHaveAttribute("src", /^https:\/\/www\.youtube-nocookie\.com\/embed\/pgvid012aaa\?rel=0&autoplay=1&/);
  });

  test("each other scene plays in its own place when pressed", async ({ page }) => {
    await stubPlayers(page, { status: 502, contentType: "application/json", body: "{}" });
    await open(page, "/memes/pgvid012-parity-video");
    const others = page.getByRole("region", { name: "다른 장면" });
    const stills = others.getByRole("button", { name: "패리티 영상 장면 재생" });
    // Four at first (embed.rs INITIAL_RELATED); the fifth waits behind its toggle.
    await expect(stills).toHaveCount(4);
    await expect(others.locator("iframe")).toHaveCount(0);
    await stills.first().click();
    await expect(others.locator("iframe")).toHaveCount(1);
    await expect(others.locator("iframe")).toHaveAttribute("src", /\/embed\/pgvid012bbb\?rel=0&autoplay=1&/);
  });

  test("a social post's player the link names stays when the post cannot be checked", async ({ page }) => {
    const youtube = "where content_id = left(md5('pgb2rel4'),11) and platform='YouTube'";
    databaseSql(`update public.meme_contents set availability='dead' ${youtube}`);
    try {
      await expirePageCaches();
      const checked = [];
      await stubPlayers(page, { status: 502, contentType: "application/json", body: JSON.stringify({ error: "게시물을 확인하지 못했어요." }) });
      page.on("request", (request) => {
        if (request.url().includes("/api/oembed?")) checked.push(new URL(request.url()).searchParams.get("url"));
      });
      await open(page, "/memes/pgb2rel4-b2-pgb2rel4");
      await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", "noindex, follow");
      const slot = page.getByRole("region", { name: "대표 콘텐츠" });
      await expect.poll(() => checked).toEqual(["https://www.instagram.com/reel/B2reelCode1/"]);
      await expect(slot.locator("iframe")).toHaveAttribute("src", "https://www.instagram.com/reel/B2reelCode1/embed/captioned/");
      await expect(slot.getByRole("alert")).toHaveCount(0);
      await expect(slot.getByRole("link", { name: "게시물 열기" })).toHaveAttribute("href", "https://www.instagram.com/reel/B2reelCode1/");
    } finally {
      databaseSql(`update public.meme_contents set availability='unchecked' ${youtube}`);
      await expirePageCaches();
    }
  });
});
