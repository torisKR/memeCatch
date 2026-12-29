// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

const core = readFileSync("server/ui/core.js", "utf8");
const run = new Function("window", "location", "navigator", "fetch",
  core.slice(0, core.indexOf("/** `whenGtagReady()`")) + "\nreturn track;");
const TOKEN = "phc_test";
const root = document.documentElement;
const prefs = (lang: string) =>
  `<main lang="${lang}"><div data-measurement-prefs hidden><button data-measurement-toggle></button><p role="status"></p></div></main>`;

type Config = { persistence: string; before_send: (event: { properties: Record<string, string> }) => unknown };
type Sdk = { init: Mock<(token: string, config: Config) => void>; capture: Mock; set_config: Mock };

function visit(url = "https://catchmeme.com/memes/a") {
  const win = { localStorage, sessionStorage, addEventListener: vi.fn(), posthog: undefined as Sdk | undefined };
  const track = run(win, Object.assign(new URL(url), { reload: vi.fn() }), { sendBeacon: () => true }, vi.fn()) as
    (event: string, params?: Record<string, string>, destination?: string) => void;
  const tag = document.head.querySelector("script");
  // What the page sees when array.js arrives.
  const arrive = () => {
    const sdk: Sdk = { init: vi.fn(), capture: vi.fn(), set_config: vi.fn() };
    win.posthog = sdk;
    tag!.onload!(new Event("load"));
    return sdk;
  };
  return { track, tag, arrive };
}

beforeEach(() => {
  root.lang = "ko";
  root.dataset.posthogKey = TOKEN;
  root.dataset.posthogHost = "https://us.i.posthog.com";
});

afterEach(() => {
  vi.restoreAllMocks();
  document.head.replaceChildren();
  document.body.replaceChildren();
  localStorage.clear();
  sessionStorage.clear();
  delete root.dataset.posthogKey;
  delete root.dataset.posthogHost;
});

describe("PostHog", () => {
  it.each([
    ["on the production host", "https://catchmeme.com/", TOKEN, false, true],
    ["over plain http", "http://catchmeme.com/", TOKEN, false, false],
    ["on another host", "https://preview.example.com/", TOKEN, false, false],
    ["without a key", "https://catchmeme.com/", "", false, false],
    ["with statistics off", "https://catchmeme.com/", TOKEN, true, false],
  ])("loads its SDK only when allowed: %s", (_, url, key, off, loads) => {
    if (!key) delete root.dataset.posthogKey;
    if (off) localStorage.setItem("mc:measurement:off", "1");
    expect(visit(url).tag?.src).toBe(loads ? "https://us-assets.i.posthog.com/static/array.js" : undefined);
  });

  it.each([
    ["Europe/Paris", "memory"],
    ["Europe/London", "memory"],
    ["Europe/Zurich", "memory"],
    ["Atlantic/Reykjavik", "memory"],
    ["Asia/Nicosia", "memory"],
    ["Asia/Seoul", "localStorage"],
    ["America/New_York", "localStorage"],
    ["Europe/Moscow", "localStorage"],
  ])("stores on the device according to the time zone: %s -> %s", (timeZone, persistence) => {
    vi.spyOn(Intl.DateTimeFormat.prototype, "resolvedOptions")
      .mockReturnValue({ timeZone } as Intl.ResolvedDateTimeFormatOptions);
    const [token, config] = visit().arrive().init.mock.calls[0];
    expect([token, config.persistence]).toEqual([TOKEN, persistence]);
  });

  it("sends one pageview and then what track() gives GA, holding events until the SDK arrives", () => {
    const { track, arrive } = visit();
    track("copy", { meme_id: "a", query: "secret" });
    track("traffic_source", { source: "x" }, "durable");
    const sdk = arrive();
    track("random_meme");
    expect(sdk.capture.mock.calls).toEqual([
      ["$pageview", undefined, { send_instantly: true }],
      ["copy", { meme_id: "a" }, { send_instantly: true }],
      ["random_meme", {}, { send_instantly: true }],
    ]);
  });

  it("sends no query string, fragment, search keyword or quiz result", () => {
    const config = visit("https://catchmeme.com/quiz/r/secret?score=9").arrive().init.mock.calls[0][1];
    const event = { properties: {
      $current_url: "https://catchmeme.com/quiz/r/secret?score=9#x",
      $pathname: "/quiz/r/secret",
      $referrer: "https://www.google.com/search?q=secret",
      $prev_pageview_pathname: "/quiz/r/secret",
      $session_entry_url: "https://catchmeme.com/search?q=secret",
      $session_entry_pathname: "/quiz/r/secret",
      $session_entry_referrer: "https://catchmeme.com/quiz/r/secret",
      $session_entry_utm_term: "secret",
      ph_keyword: "secret",
      to: "/submit?name=secret#secret",
      title: "secret 9/10",
    } };
    expect(config.before_send(event)).toEqual({ properties: {
      $current_url: "https://catchmeme.com/quiz/r",
      $pathname: "/quiz/r",
      $referrer: "https://www.google.com/search",
      $prev_pageview_pathname: "/quiz/r",
      $session_entry_url: "https://catchmeme.com/search",
      $session_entry_pathname: "/quiz/r",
      $session_entry_referrer: "https://catchmeme.com/quiz/r",
      to: "/submit",
      title: "밈력고사 친구 도전",
      app: "memecatch",
      page_lang: "ko",
    } });
  });

  it.each([
    ["https://catchmeme.com/search?q=a", "밈 검색"],
    ["https://catchmeme.com/en/search?q=a", "밈 검색"],
    ["https://catchmeme.com/memes/a", "typed title"],
  ])("replaces the title only where it can carry input: %s", (url, title) => {
    const config = visit(url).arrive().init.mock.calls[0][1];
    expect(config.before_send({ properties: { title: "typed title" } })).toHaveProperty("properties.title", title);
  });

  it("stops, and removes what it stored, when statistics are turned off", () => {
    document.body.innerHTML = prefs("en");
    const { track, arrive } = visit("https://catchmeme.com/en/privacy");
    const sdk = arrive();
    const config = sdk.init.mock.calls[0][1];
    localStorage.setItem(`ph_${TOKEN}_posthog`, "{}");
    sessionStorage.setItem(`ph_${TOKEN}_window_id`, "w");
    localStorage.setItem("memecatch_locale", "en");
    const button = document.querySelector("button")!;
    expect(button.textContent).toBe("Turn usage statistics off");
    button.click();
    expect(button.textContent).toBe("Turn usage statistics on");
    expect(sdk.set_config).toHaveBeenCalledWith({ disable_persistence: true });
    expect(Object.keys(localStorage).sort()).toEqual(["mc:measurement:off", "memecatch_locale"]);
    expect(sessionStorage.length).toBe(0);
    sdk.capture.mockClear();
    track("copy");
    expect(sdk.capture).not.toHaveBeenCalled();
    expect(config.before_send({ properties: {} })).toBeNull();
  });

  it("never starts when statistics are turned off while the SDK is on its way", () => {
    document.body.innerHTML = prefs("ko");
    const { arrive } = visit();
    document.querySelector("button")!.click();
    expect(arrive().init).not.toHaveBeenCalled();
  });
});
