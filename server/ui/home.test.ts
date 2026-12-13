// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Run the same dependency-free page script that the asset builder wraps.
// Graphics are optional: this covers the dial before any JS bundle for Three loads.
const start = new Function(readFileSync("server/ui/home.js", "utf8"));
const media = Object.assign(new EventTarget(), { matches: false });
const get = <T extends HTMLElement = HTMLElement>(selector: string) => document.querySelector<T>(selector)!;
const channel = () => get<HTMLAnchorElement>("[data-tv-link]").pathname;
const next = () => get<HTMLButtonElement>('[data-tv-step="1"]').click();
const key = (name: string) => get("[data-tv-link]").dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true }));
let show: (visible: boolean) => void;

beforeEach(() => {
  document.body.dataset.tvModule = "/_axum/home-scene.test.js";
  document.body.innerHTML = `
    <div data-tv>
      <div data-tv-receiver><img data-tv-still alt=""><button data-tv-tune hidden></button></div>
      <button data-tv-step="-1" hidden></button>
      <a data-tv-link href="/explore"><span data-tv-number></span><span data-tv-title>둘러보기</span></a>
      <button data-tv-step="1" hidden></button>
    </div>
    <section aria-labelledby="home-entry">
      <a href="/explore">전체 목록</a><a href="/slang">유행어</a><a href="/timeline">연도별</a>
    </section>`;
  media.matches = false;
  vi.stubGlobal("matchMedia", () => media);
  vi.stubGlobal("IntersectionObserver", class {
    constructor(cb: (items: { isIntersecting: boolean }[]) => void) {
      show = (visible) => cb([{ isIntersecting: visible }]);
    }
    observe() {}
    disconnect() {}
  });
  vi.stubGlobal("requestIdleCallback", (callback: () => void) => callback());
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
});

afterEach(() => {
  window.dispatchEvent(new PageTransitionEvent("pagehide"));
  document.body.replaceChildren();
  delete document.body.dataset.tvModule;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("home TV dial", () => {
  it("keeps the real links usable if WebGL is missing and never requests it off screen", () => {
    start();
    show(false);
    expect(HTMLCanvasElement.prototype.getContext).not.toHaveBeenCalled();
    show(true);
    show(false);
    show(true);
    expect(HTMLCanvasElement.prototype.getContext).toHaveBeenCalledTimes(1);
    expect(document.querySelector("[data-tv] canvas")).toBeNull();
    expect(document.querySelector("[data-tv-still]")).not.toBeNull();
    expect(get("[data-tv-tune]").hidden).toBe(false);
    next();
    expect(channel()).toBe("/slang");
    expect(get("[data-tv-number]").textContent).toBe("CH. 02");
    key("End");
    expect(channel()).toBe("/timeline");
    key("ArrowRight");
    expect(channel()).toBe("/explore");
    expect(get("[data-tv-title]").textContent).toBe("둘러보기");
    key("ArrowLeft");
    expect(channel()).toBe("/timeline");
    key("Home");
    expect(channel()).toBe("/explore");
  });

  it("uses no graphics context with reduced motion and keeps the tuning controls", () => {
    media.matches = true;
    start();
    show(true);
    get("[data-tv-tune]").click();
    expect(channel()).toBe("/slang");
    expect(HTMLCanvasElement.prototype.getContext).not.toHaveBeenCalled();
  });

  it("a horizontal drag tunes once, a cancelled or vertical drag never tunes", () => {
    start();
    const button = get("[data-tv-tune]");
    button.setPointerCapture = vi.fn();
    const fire = (type: string, x: number, y: number) => button.dispatchEvent(new PointerEvent(type, {
      pointerId: 9, isPrimary: true, pointerType: "touch", button: 0, clientX: x, clientY: y,
    }));
    fire("pointerdown", 100, 100);
    fire("pointermove", 35, 104);
    fire("pointerup", 35, 104);
    button.dispatchEvent(new MouseEvent("click", { detail: 1 }));
    expect(channel()).toBe("/slang");
    fire("pointerdown", 100, 100);
    fire("pointerup", 60, 210);
    button.dispatchEvent(new MouseEvent("click", { detail: 1 }));
    fire("pointerdown", 100, 100);
    fire("pointercancel", 160, 95);
    button.dispatchEvent(new MouseEvent("click", { detail: 1 }));
    expect(channel()).toBe("/slang");
  });
});
