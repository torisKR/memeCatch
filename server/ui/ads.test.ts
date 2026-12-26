// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { parseUtm } from "./lib/attribution";

const ads = new Function("root", "location", "currentUser", readFileSync("server/ui/ads.js", "utf8"));
const guide = "https://catchmeme.com/guides/usage-signals";
const root = document.documentElement;
const start = async (href = guide) => {
  ads(root, new URL(href), () => Promise.resolve(null));
  await Promise.resolve();
};
const loader = () => document.getElementById("adsense");
const settings = () => document.querySelector<HTMLElement>("[data-consent-link]")!;
beforeEach(() => {
  document.body.innerHTML = '<main><div class="ad-slot"></div></main><li hidden data-consent-link><button>광고·쿠키 설정</button></li>';
  root.dataset.ads = "test-seller";
  root.dataset.plan = "free";
  vi.spyOn(document, "readyState", "get").mockReturnValue("complete");
  vi.spyOn(document, "visibilityState", "get").mockReturnValue("visible");
  vi.stubGlobal("googlefc", {});
});
afterEach(() => {
  delete root.dataset.ads;
  delete root.dataset.plan;
  document.body.replaceChildren();
  loader()?.remove();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("advertising and privacy", () => {
  it.each(["plus", undefined])("keeps paid and unconfirmed plans ad-free (%s)", async (plan) => {
    if (plan === undefined) delete root.dataset.plan;
    else root.dataset.plan = plan;
    await start();
    expect(loader()).toBeNull();
    expect(document.querySelector(".ad-slot")).toBeNull();
  });

  it.each([guide + "?source=mail", guide + "#untrusted", "http://catchmeme.com/", "https://qa.catchmeme.com/"])(
    "does not send advertising requests for %s", async (href) => {
      await start(href);
      expect(loader()).toBeNull();
    },
  );

  it("excludes query referrers, quiz tokens and unmarked pages", async () => {
    const ref = vi.spyOn(document, "referrer", "get");
    for (const value of ["https://catchmeme.com/search?q=test", "https://catchmeme.com/quiz/r/private"]) {
      ref.mockReturnValue(value);
      await start();
      expect(loader()).toBeNull();
    }
    ref.mockReturnValue("");
    delete root.dataset.ads;
    await start();
    expect(loader()).toBeNull();
  });

  it("waits until the tab is visible and never initializes the script twice", async () => {
    const visibility = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    await start(guide + "#guide-part-2");
    expect(loader()).toBeNull();
    visibility.mockReturnValue("visible");
    document.dispatchEvent(new Event("visibilitychange"));
    document.dispatchEvent(new Event("visibilitychange"));
    expect(document.querySelectorAll("script#adsense")).toHaveLength(1);
    expect(loader()?.getAttribute("src")).toBe("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=test-seller");
  });

  it("only offers the certified CMP's withdrawal flow once its API is available and in scope", async () => {
    const revoke = vi.fn();
    const fc = { callbackQueue: [] as { CONSENT_API_READY: () => void }[], showRevocationMessage: revoke };
    vi.stubGlobal("googlefc", fc);
    type Notify = (data: { gdprApplies: boolean; purpose?: { consents: Record<number, boolean> } } | null, success: boolean) => void;
    let notify: Notify;
    vi.stubGlobal("__tcfapi", (command: string, version: number, listener: Notify) => {
      expect([command, version]).toEqual(["addEventListener", 0]);
      notify = listener;
    });
    await start();
    expect(settings().hidden).toBe(true);
    fc.callbackQueue[0].CONSENT_API_READY();
    notify!({ gdprApplies: false }, true);
    expect(settings().hidden).toBe(true);
    // In scope, an opt-out must remain just as reversible as an opt-in.
    for (const choice of [true, false]) {
      notify!({ gdprApplies: true, purpose: { consents: { 1: choice } } }, true);
      expect(settings().hidden).toBe(false);
    }
    expect(revoke).not.toHaveBeenCalled();
    settings().querySelector("button")!.click();
    expect(revoke).toHaveBeenCalledTimes(1);
    notify!(null, false);
    expect(settings().hidden).toBe(true);
  });

  it("keeps private fields out of attribution labels", () => {
    expect(parseUtm("?utm_source=naver&utm_campaign=fall&utm_term=name%40example.org&utm_content=010-0000-0000"))
      .toMatchObject({ source: "naver", campaign: "fall", term: undefined, content: undefined });
  });

  it("sets regional defaults before measurement and removes identifying URL parts", () => {
    const core = readFileSync("server/ui/core.js", "utf8");
    const measure = new Function("root", "location", "document", "window", "measureVisits",
      core.slice(core.indexOf("function analyticsPath"), core.indexOf("// lib/analytics.ts")));
    const queue: ArrayLike<unknown>[] = [];
    const append = vi.fn();
    const doc = { referrer: "https://catchmeme.com/quiz/r/private?token=hidden", createElement: () => ({}), head: { append } };
    const site = new URL("https://catchmeme.com/search?q=hidden#detail");
    measure({ dataset: { ga: "G-TEST" } }, site, doc, { dataLayer: queue }, false);
    expect(queue).toHaveLength(0);
    expect(append).not.toHaveBeenCalled();
    measure({ dataset: { ga: "G-TEST" } }, site, doc, { dataLayer: queue }, true);
    expect(append).toHaveBeenCalledWith(expect.objectContaining({
      src: "https://www.googletagmanager.com/gtag/js?id=G-TEST", referrerPolicy: "origin",
    }));
    expect(Array.from(queue[0])).toMatchObject(["consent", "default", {
      analytics_storage: "denied", ad_storage: "denied", ad_user_data: "denied", ad_personalization: "denied",
      region: expect.arrayContaining(["FR", "GB", "CH", "NO"]),
    }]);
    expect(Array.from(queue.at(-1)!)).toMatchObject(["config", "G-TEST", {
      page_location: "https://catchmeme.com/search", page_referrer: "https://catchmeme.com/quiz/r",
      allow_ad_personalization_signals: false,
    }]);
    expect(JSON.stringify(queue)).not.toMatch(/hidden|private/);
  });
});
