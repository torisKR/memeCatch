// The account control in the header, signed out and signed in, and saving a
// meme, which needs to know who is signed in.
import { MEME, cookieValue, databaseSql, expect, focusRing, focused, localStorageItem, open, requestsDuring, sqlText, test } from "../lib.mjs";

const asksFor = (requests, path, text) =>
  requests.some((request) => request.method === "POST" && request.path === path && JSON.stringify(request.body).includes(text));

for (const path of ["/about", MEME.path]) {
  test.describe(`account on ${path}`, () => {
    test("signed out: the header offers a sign-in link that comes back here", async ({ page }) => {
      await open(page, path);
      await expect(page.locator("header").getByRole("link", { name: "로그인", exact: true })).toHaveAttribute("href", `/login?next=${encodeURIComponent(path)}`);
    });

    for (const role of ["user", "operator"]) {
      test(`signed in as ${role}: the account menu names the user, traps nothing, and signs out`, async ({ page, signIn }) => {
        const session = await signIn(role);
        const loading = await requestsDuring(page, () => open(page, path));
        const name = `${session.nickname} · 내 계정`;
        const button = page.getByRole("button", { name });
        await expect(button).toBeVisible();
        await expect(button).toHaveText(session.nickname[0].toUpperCase(), { useInnerText: true });
        await expect(page.locator("header").getByRole("link", { name: "로그인", exact: true })).toHaveCount(0);
        expect(loading).toContainEqual(expect.objectContaining({ method: "GET", path: "/api/auth/get-session" }));
        expect(asksFor(loading, "/api/db/query", "nickname")).toBe(true);
        // Kept so that the next page shows the avatar without waiting.
        expect(await localStorageItem(page, "mc_auth_nick")).toBe(session.nickname);

        await expect(button).toHaveAttribute("aria-haspopup", "menu");
        await expect(button).toHaveAttribute("aria-expanded", "false");
        await button.click();
        const menu = page.getByRole("menu", { name: "내 계정" });
        await expect(menu).toBeVisible();
        await expect(button).toHaveAttribute("aria-expanded", "true");
        await expect.poll(() => focused(page)).toBe("menuitem: MY");
        // The same four entries for an operator: the frame has no operator link.
        await expect(menu.getByRole("menuitem")).toHaveText(["MY", "저장한 밈", "Plus 혜택 보기", "로그아웃"]);
        expect(await menu.getByRole("menuitem").evaluateAll((items) => items.map((item) => item.getAttribute("href")))).toEqual(["/my", "/my#saved", "/plus", null]);
        await expect(menu.getByText(session.nickname, { exact: true })).toBeVisible();
        await expect(menu.getByText("일반 · 무료 이용 중")).toBeVisible();

        await page.keyboard.press("Escape");
        await expect(menu).toHaveCount(0);
        await expect(button).toHaveAttribute("aria-expanded", "false");
        expect(await focused(page)).toBe(`button: ${name}`);
        expect(await focusRing(page)).toBe("solid 2px");

        await button.click();
        await expect(menu).toBeVisible();
        await page.mouse.click(4, 330);
        await expect(menu).toHaveCount(0);

        await button.click();
        const leaving = await requestsDuring(page, async () => {
          await menu.getByRole("menuitem", { name: "로그아웃" }).click();
          await page.waitForURL((url) => url.pathname === "/");
        });
        // Next posts a server action; a page without Next's runtime posts to
        // better-auth's own endpoint. Either ends the session.
        expect(leaving.some((request) => request.method === "POST" && ["/api/auth/sign-out"].includes(request.path))).toBe(true);
        expect(await cookieValue(page, session.cookieName)).toBeNull();
        await open(page, path);
        await expect(page.locator("header").getByRole("link", { name: "로그인", exact: true })).toBeVisible();
        expect(await localStorageItem(page, "mc_auth_nick")).toBeNull();
      });
    }
  });
}

test.describe("signing out when the server cannot end the session", () => {
  // The session row refuses to be deleted, so better-auth's deleteSession
  // fails on both servers. Next's server action catches it, clears the
  // cookies and goes home. Axum answers 500 FAILED_TO_SIGN_OUT with the same
  // cookie expiry lines (PLAN.md A1-4); its script goes home too.
  test("this device is signed out all the same and lands where Next lands", async ({ page, signIn }) => {
    const session = await signIn("user");
    const value = decodeURIComponent(session.cookieValue);
    const token = value.slice(0, value.lastIndexOf("."));
    databaseSql(`create or replace function public.behaviour_refuse_delete() returns trigger
                   language plpgsql as $$ begin raise exception 'behaviour gate: delete refused'; end $$;
                 create trigger behaviour_refuse_delete before delete on public.session for each row
                   when (old.token = ${sqlText(token)}) execute function public.behaviour_refuse_delete();`);
    try {
      await open(page, "/about");
      const button = page.getByRole("button", { name: `${session.nickname} · 내 계정` });
      await button.click();
      const answer = page.waitForResponse((response) => new URL(response.url()).pathname === "/api/auth/sign-out");
      const logout = page.getByRole("menu", { name: "내 계정" }).getByRole("menuitem", { name: "로그아웃" });
      await expect(logout).toBeVisible();
      await logout.press("Enter");
      await page.waitForURL((url) => url.pathname === "/");
      expect((await answer).status()).toBe(500);
      expect(await cookieValue(page, session.cookieName)).toBeNull();
      await open(page, "/about");
      await expect(page.locator("header").getByRole("link", { name: "로그인", exact: true })).toBeVisible();
      expect(await localStorageItem(page, "mc_auth_nick")).toBeNull();
      // The failure was real: the row is still there on both servers.
      expect(databaseSql(`select count(*) from public.session where token = ${sqlText(token)}`)).toBe("1");
    } finally {
      databaseSql("drop trigger if exists behaviour_refuse_delete on public.session; drop function if exists public.behaviour_refuse_delete();");
    }
  });
});

test.describe("saving a meme", () => {
  test("signed out: the choice is kept on this device and a sign-in dialog opens", async ({ page }) => {
    await open(page, MEME.path);
    const save = page.getByRole("button", { name: "이 밈 저장하기" });
    await expect(save).toHaveAttribute("aria-pressed", "false");
    const requests = await requestsDuring(page, () => save.click());

    const dialog = page.getByRole("dialog", { name: "로그인하면 밈을 저장할 수 있어요." });
    await expect(dialog).toBeVisible();
    await expect(dialog).toHaveAttribute("aria-modal", "true");
    await expect(page.getByRole("button", { name: "저장한 밈", exact: true })).toHaveAttribute("aria-pressed", "true");
    const intents = JSON.parse(await localStorageItem(page, "memecatch:save-intents:v1"));
    expect(intents).toEqual([{ memeId: MEME.id, createdAt: expect.any(Number) }]);
    expect(requests).toContainEqual(expect.objectContaining({
      path: "/api/analytics/events",
      body: expect.objectContaining({ eventName: "follow_click", params: { meme_id: MEME.id } }),
    }));

    const next = encodeURIComponent(MEME.path);
    await expect(dialog.getByRole("button", { name: "카카오로 시작하기" })).toBeVisible();
    await expect(dialog.getByRole("button", { name: "구글로 시작하기" })).toBeVisible();
    await expect(dialog.getByRole("link", { name: "TikTok으로 시작하기" })).toHaveAttribute("href", `/auth/tiktok?next=${next}`);
    await expect(dialog.locator(`a[href="/login?next=${next}"]`)).toBeVisible();
    // A modal: Tab never leaves it.
    for (let press = 0; press < 8; press += 1) {
      await page.keyboard.press("Tab");
      expect(await dialog.evaluate((element) => element.contains(document.activeElement))).toBe(true);
    }
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect.poll(() => focused(page)).toBe("button: 저장한 밈");
  });

  test("signed in: saving and removing are stored on the server and announced", async ({ page, signIn }) => {
    await signIn("user");
    const loading = await requestsDuring(page, () => open(page, MEME.path));
    expect(asksFor(loading, "/api/db/query", "saved_memes")).toBe(true);
    const save = page.getByRole("button", { name: "이 밈 저장하기" });
    const saved = page.getByRole("button", { name: "저장한 밈", exact: true });
    await expect(save).toHaveAttribute("aria-pressed", "false");

    const saving = await requestsDuring(page, () => save.click());
    expect(asksFor(saving, "/api/db/query", "toggle_save")).toBe(true);
    await expect(saved).toHaveAttribute("aria-pressed", "true");
    await expect(page.getByRole("status").filter({ hasText: "MY에 저장했어요." })).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);

    await open(page, MEME.path);
    await expect(saved).toHaveAttribute("aria-pressed", "true");
    await saved.click();
    await expect(save).toHaveAttribute("aria-pressed", "false");
    await expect(page.getByRole("status").filter({ hasText: "저장을 해제했어요." })).toBeVisible();
  });
});

test("Plus is visible on first visit and disappears when access expires", async ({ page, signIn }) => {
  const { userId, nickname } = await signIn("user");
  const id = sqlText(userId);
  databaseSql(`insert into public.groble_subscriptions
    (seller_reference, user_id, status, access_until, last_event_at)
    values (${id}, ${id}, 'cancel_requested', now() + interval '1 day', now())`);
  await open(page, MEME.path);
  const account = page.getByRole("button", { name: `${nickname} · Plus · 내 계정` });
  await expect(account.getByText("Plus")).toBeVisible();
  await account.click();
  await expect(page.getByRole("menuitem", { name: "Plus 구독 관리" })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "카드 내보내기" }).click();
  await expect(page.getByText("Plus · 워터마크 없이 저장돼요")).toBeVisible();
  await expect(page.getByText("Plus는 표시 없이 저장")).toBeHidden();

  databaseSql(`update public.groble_subscriptions set access_until = now() where user_id = ${id}`);
  await page.reload();
  await page.getByRole("button", { name: "카드 내보내기" }).click();
  await expect(page.getByText("Plus는 표시 없이 저장")).toBeVisible();
  await expect(page.getByText("Plus · 워터마크 없이 저장돼요")).toBeHidden();
  await expect(account).toHaveCount(0);
});
