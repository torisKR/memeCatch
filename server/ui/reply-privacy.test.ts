// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";

const core = readFileSync("server/ui/core.js", "utf8");
const page = readFileSync("server/ui/page.js", "utf8");
const enable = new Function("window", "location", "navigator", "fetch",
  core.slice(0, core.indexOf("/** `whenGtagReady()`")) + "\nreturn track;");
const id = "10000000-0000-4000-8000-000000000090";
const pref = "mc:measurement:off";

afterEach(() => {
  vi.restoreAllMocks();
  document.body.replaceChildren();
  localStorage.clear();
  sessionStorage.clear();
  delete document.documentElement.dataset.ga;
});

describe("optional visit statistics", () => {
  it("stops immediately, removes acquisition history and stays off on the next visit", () => {
    document.documentElement.dataset.ga = "G-TEST";
    document.body.innerHTML = '<div data-measurement-prefs hidden><button data-measurement-toggle></button><p role="status"></p></div>';
    localStorage.setItem("mc:attr:first", "source");
    sessionStorage.setItem("mc:attr:session", "source");
    const win = { localStorage, sessionStorage, addEventListener: vi.fn() };
    const location = { origin: "http://localhost", hostname: "localhost", pathname: "/privacy", reload: vi.fn() };
    const nav = { sendBeacon: vi.fn(() => true) };
    const fetch = vi.fn();
    const track = enable(win, location, nav, fetch);
    const button = () => document.querySelector<HTMLButtonElement>("[data-measurement-toggle]")!;
    expect(button().textContent).toBe("이용 통계 끄기");
    track("copy");
    expect(nav.sendBeacon).toHaveBeenCalledTimes(1);
    button().click();
    expect(button().textContent).toBe("이용 통계 켜기");
    expect(localStorage.getItem(pref)).toBe("1");
    expect(localStorage.getItem("mc:attr:first")).toBeNull();
    expect(sessionStorage.getItem("mc:attr:session")).toBeNull();
    track("copy");
    const fresh = { localStorage, sessionStorage, addEventListener: vi.fn() };
    document.body.innerHTML = document.body.innerHTML;
    enable(fresh, location, nav, fetch)("meme_view");
    expect(fresh).not.toHaveProperty("dataLayer");
    expect(nav.sendBeacon).toHaveBeenCalledTimes(1);
    expect(fetch).not.toHaveBeenCalled();
    button().click();
    expect(localStorage.getItem(pref)).toBeNull();
    expect(location.reload).toHaveBeenCalledOnce();
  });
});

describe("reply clipboard", () => {
  it("copies each tone, tracks its document without the text and reports errors locally", async () => {
    document.body.innerHTML = `<section data-reply-picker><div data-reply-id="${id}">
      <button data-copy="나란히!" data-reply-format="meme"></button>
      <button data-copy="같이 가자." data-reply-format="plain"></button>
      <span data-reply-status role="status"></span></div></section>`;
    const writeText = vi.fn().mockResolvedValue(undefined);
    const track = vi.fn();
    const bind = new Function("document", "navigator", "track", "viewedMemeId", "flash",
      page.slice(page.indexOf("document.addEventListener", page.indexOf("const flash"))));
    const listeners: ((e: {target: Element; preventDefault: () => void}) => Promise<void>)[] = [];
    bind({ addEventListener: (_: string, listener: typeof listeners[number]) => listeners.push(listener) },
      { clipboard: { writeText } }, track, undefined, vi.fn());
    const click = (tone: string) => listeners[0]({
      target: document.querySelector(`[data-reply-format="${tone}"]`)!, preventDefault: vi.fn(),
    });
    await click("meme");
    expect(writeText).toHaveBeenCalledWith("나란히!");
    expect(track).toHaveBeenCalledWith("copy", { meme_id: id, surface: "reply_picker", format: "meme", method: "clipboard" });
    document.querySelector("section")!.removeAttribute("data-reply-picker");
    await click("plain");
    expect(writeText).toHaveBeenCalledWith("같이 가자.");
    expect(track).toHaveBeenCalledWith("copy", { meme_id: id, surface: "reply_article", format: "plain", method: "clipboard" });
    expect(document.querySelector("[role=status]")?.textContent).toContain("평소 말투");
    writeText.mockRejectedValueOnce(new Error("blocked"));
    await click("plain");
    expect(document.querySelector("[role=status]")?.textContent).toContain("직접 선택");
    expect(track).toHaveBeenCalledTimes(2);
  });
});
