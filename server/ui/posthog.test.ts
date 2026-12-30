// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

const core = readFileSync("server/ui/core.js", "utf8");
const run = new Function("window", "location", "navigator", "fetch",
  core.slice(0, core.indexOf("/** lib/db/plan.ts")) + "\nreturn { track, currentUser, withPostHog };");
const TOKEN = "phc_test";
const root = document.documentElement;
const prefs = (lang: string) =>
  `<main lang="${lang}"><div data-measurement-prefs hidden><button data-measurement-toggle></button><p role="status"></p></div></main>`;

type Bag = Record<string, unknown>;
type Captured = { event?: string; properties: Bag; $set?: Bag; $set_once?: Bag };
type Config = Bag & {
  before_send: (event: Captured) => Captured | null;
  session_recording: {
    maskAttributeFn: (name: string, value: string) => string;
    maskCapturedNetworkRequestFn: (request: Bag) => Bag;
  };
};
type Core = {
  track: (event: string, params?: Record<string, string>) => void;
  currentUser: () => Promise<unknown>;
  withPostHog: (setup: (posthog: Sdk) => void) => void;
};
const METHODS = ["init", "capture", "set_config", "unregister", "identify", "reset", "get_property",
  "register_for_session", "stopSessionRecording", "opt_out_capturing"] as const;
type Sdk = Record<(typeof METHODS)[number], Mock>;
const mockSdk = () => Object.fromEntries(METHODS.map((name) => [name, vi.fn()])) as Sdk;

function visit(url = "https://catchmeme.com/memes/a", session: { ok?: boolean; user?: Bag } = {}) {
  const win = { localStorage, sessionStorage, addEventListener: vi.fn(), posthog: undefined as Sdk | undefined };
  const fetch = vi.fn(async () => ({
    ok: session.ok ?? true,
    headers: new Headers(),
    json: async () => (session.user ? { user: session.user } : null),
  }));
  const core = run(win, Object.assign(new URL(url), { reload: vi.fn() }), { sendBeacon: () => true }, fetch) as Core;
  const tag = document.head.querySelector("script");
  // What the page sees when array.js arrives.
  const arrive = (sdk = mockSdk()) => {
    win.posthog = sdk;
    tag!.onload!(new Event("load"));
    return sdk;
  };
  const config = () => arrive().init.mock.calls[0][1] as Config;
  return { ...core, tag, arrive, config };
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
    ["Europe/Paris", true],
    ["Europe/London", true],
    ["Europe/Zurich", true],
    ["Atlantic/Reykjavik", true],
    ["Asia/Nicosia", true],
    ["Asia/Seoul", false],
    ["America/New_York", false],
    ["Europe/Moscow", false],
  ])("turns every feature on, but stores and records nothing in Europe: %s -> %s", (timeZone, european) => {
    vi.spyOn(Intl.DateTimeFormat.prototype, "resolvedOptions")
      .mockReturnValue({ timeZone } as Intl.ResolvedDateTimeFormatOptions);
    expect(visit().config()).toMatchObject({
      persistence: european ? "memory" : "localStorage",
      disable_session_recording: european,
      disable_surveys: european,
      disable_product_tours: european,
      disable_conversations: european,
      capture_heatmaps: true,
      capture_dead_clicks: { element_attribute_ignorelist: expect.arrayContaining(["data-search-page", "data-copy"]) },
      capture_exceptions: true,
      capture_performance: { web_vitals: true, network_timing: true },
      disable_web_experiments: false,
      save_referrer: false,
      save_campaign_params: false,
      session_recording: { captureCanvas: { recordCanvas: false } },
    });
  });

  it.each([
    ["https://catchmeme.com/memes/a", false],
    ["https://catchmeme.com/", false],
    ["https://catchmeme.com/search", true],
    ["https://catchmeme.com/ja/search", true],
    ["https://catchmeme.com/explore", true],
    ["https://catchmeme.com/quiz/r/abc", true],
    ["https://catchmeme.com/reset-password", true],
    ["https://catchmeme.com/submit?name=secret", true],
  ])("keeps the support widget off where the address can hold input: %s", (url, off) => {
    expect(visit(url).config().disable_conversations).toBe(off);
  });

  it("lets neither autocapture nor replay keep a search, a sentence to copy or the plan", () => {
    const config = visit().config();
    const ignored = (config.autocapture as { element_attribute_ignorelist: string[] }).element_attribute_ignorelist;
    for (const name of ["data-search-page", "data-search-box", "data-explore-grid", "data-quiz", "data-copy", "data-plan"]) {
      expect(ignored).toContain(name);
      expect(config.session_recording.maskAttributeFn(name, "secret")).toBe("");
    }
  });

  it("registers the source before the pageview and holds events until the SDK arrives", () => {
    const { track, arrive, withPostHog } = visit();
    withPostHog((posthog) => posthog.register_for_session({ session_source: "threads" }));
    track("copy", { meme_id: "a", query: "secret" });
    const sdk = arrive();
    track("random_meme");
    expect(sdk.register_for_session.mock.calls).toEqual([[{ session_source: "threads" }]]);
    expect(sdk.register_for_session.mock.invocationCallOrder[0]).toBeLessThan(sdk.capture.mock.invocationCallOrder[0]);
    expect(sdk.unregister).toHaveBeenCalledWith("$initial_person_info");
    expect(sdk.capture.mock.calls).toEqual([
      ["$pageview", undefined, { send_instantly: true }],
      ["copy", { meme_id: "a" }, { send_instantly: true }],
      ["random_meme", {}, { send_instantly: true }],
    ]);
  });

  it("identifies the signed-in account by its id alone, whichever answers first", async () => {
    const early = visit(undefined, { user: { id: "u1", email: "a@example.org" } });
    await early.currentUser();
    expect(early.arrive().identify.mock.calls).toEqual([["u1"]]);

    document.head.replaceChildren();
    const late = visit(undefined, { user: { id: "u2" } });
    const sdk = late.arrive();
    await late.currentUser();
    expect(sdk.identify.mock.calls).toEqual([["u2"]]);
  });

  it.each([
    ["the session says signed out", true, 1],
    ["the session cannot be read", false, 0],
  ])("forgets the account only when %s", async (_, ok, resets) => {
    const { arrive, currentUser, withPostHog } = visit(undefined, { ok });
    const sdk = mockSdk();
    sdk.get_property.mockReturnValue("u1");
    arrive(sdk);
    const setup = vi.fn();
    withPostHog(setup);
    await currentUser();
    expect(sdk.reset).toHaveBeenCalledTimes(resets);
    // The source registered for the session is put back after a reset.
    expect(setup).toHaveBeenCalledTimes(1 + resets);
  });

  it("sends no query string, fragment, search keyword or quiz result from anywhere in an event", () => {
    const config = visit("https://catchmeme.com/quiz/r/secret?score=9").config();
    const cleaned = config.before_send({
      event: "$autocapture",
      properties: {
        $current_url: "https://catchmeme.com/quiz/r/secret?score=9#x",
        $pathname: "/quiz/r/secret",
        $session_entry_url: "https://catchmeme.com/search?q=secret",
        $session_entry_utm_term: "secret",
        ph_keyword: "secret",
        to: "/submit?name=secret#secret",
        $elements: [{ attr__href: "/search?q=secret", $el_text: "다음 페이지" }],
        $elements_chain: 'a:attr__href="/search?q=secret"href="?q=secret"',
        $heatmap_data: {
          "https://catchmeme.com/search?q=secret": [{ x: 1 }],
          "https://catchmeme.com/search?q=other": [{ x: 2 }],
        },
        $web_vitals_LCP_event: { $current_url: "https://catchmeme.com/search?q=secret" },
        $exception_list: [{ value: "Failed to fetch https://catchmeme.com/api/search?q=secret" }],
        title: "secret 9/10",
        $og_image: "https://catchmeme.com/og/quiz/secret",
      },
      $set: { $current_url: "https://catchmeme.com/?q=secret" },
      $set_once: { $initial_referrer: "https://www.google.com/search?q=secret" },
    });
    expect(cleaned).toEqual({
      event: "$autocapture",
      properties: {
        $current_url: "https://catchmeme.com/quiz/r",
        $pathname: "/quiz/r",
        $session_entry_url: "https://catchmeme.com/search",
        to: "/submit",
        $elements: [{ attr__href: "/search", $el_text: "다음 페이지" }],
        $elements_chain: 'a:attr__href="/search"href=""',
        $heatmap_data: { "https://catchmeme.com/search": [{ x: 1 }, { x: 2 }] },
        $web_vitals_LCP_event: { $current_url: "https://catchmeme.com/search" },
        $exception_list: [{ value: "Failed to fetch https://catchmeme.com/api/search" }],
        title: "밈력고사 친구 도전",
        $og_image: "https://catchmeme.com/og/quiz",
        $referrer: "$direct",
        $referring_domain: "$direct",
        app: "memecatch",
        page_lang: "ko",
      },
      $set: { $current_url: "https://catchmeme.com/" },
      $set_once: { $initial_referrer: "https://www.google.com/search" },
    });
  });

  it("adds the document's referrer itself, without its query", () => {
    vi.spyOn(document, "referrer", "get").mockReturnValue("https://www.google.com/search?q=secret");
    expect(visit().config().before_send({ event: "$pageview", properties: {} })?.properties).toMatchObject({
      $referrer: "https://www.google.com/search",
      $referring_domain: "www.google.com",
    });
  });

  it("leaves replay data as recorded and masks it while recording", () => {
    const config = visit().config();
    const data = [{ type: 2, data: { href: "/?q=kept-as-recorded" } }];
    expect(config.before_send({ event: "$snapshot", properties: { $snapshot_data: data } })?.properties)
      .toEqual({ $snapshot_data: data, app: "memecatch", page_lang: "ko" });
    const replay = config.session_recording;
    expect(replay.maskAttributeFn("data-search-page", '{"query":"secret"}')).toBe("");
    expect(replay.maskAttributeFn("href", "/search?q=secret")).toBe("/search");
    expect(replay.maskAttributeFn("data-dest", "/reset-password?token=secret")).toBe("/reset-password");
    expect(replay.maskAttributeFn("src", "/_next/image?url=a&w=1")).toBe("/_next/image?url=a&w=1");
    expect(replay.maskCapturedNetworkRequestFn({
      name: "https://catchmeme.com/api/search?q=secret", status: 200,
      requestHeaders: { cookie: "c" }, requestBody: "b", responseHeaders: {}, responseBody: "r",
    })).toEqual({ name: "https://catchmeme.com/api/search", status: 200 });
    expect(config.session_recording).toMatchObject({ maskAllInputs: true, recordHeaders: false, recordBody: false });
  });

  it.each([
    ["https://catchmeme.com/search?q=a", "밈 검색"],
    ["https://catchmeme.com/en/search?q=a", "밈 검색"],
    ["https://catchmeme.com/memes/a", "typed title"],
  ])("replaces the title only where it can carry input: %s", (url, title) => {
    expect(visit(url).config().before_send({ properties: { title: "typed title" } }))
      .toHaveProperty("properties.title", title);
  });

  it("stops, and removes what it stored, when statistics are turned off", () => {
    document.body.innerHTML = prefs("en");
    const { track, arrive } = visit("https://catchmeme.com/en/privacy");
    const sdk = arrive();
    const config = sdk.init.mock.calls[0][1] as Config;
    localStorage.setItem(`ph_${TOKEN}_posthog`, "{}");
    localStorage.setItem("seenSurvey_1", "true");
    localStorage.setItem("ph_product_tour_shown_1", "true");
    sessionStorage.setItem(`ph_${TOKEN}_window_id`, "w");
    localStorage.setItem("memecatch_locale", "en");
    const button = document.querySelector("button")!;
    expect(button.textContent).toBe("Turn usage statistics off");
    button.click();
    expect(button.textContent).toBe("Turn usage statistics on");
    expect(sdk.stopSessionRecording).toHaveBeenCalled();
    expect(sdk.opt_out_capturing).toHaveBeenCalled();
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
