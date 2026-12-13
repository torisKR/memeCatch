// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openDeck, readSlides } from "./card-deck";

const markup = `
  <section>
    <button data-deck-open="ko">한 장씩 보기</button>
    <a data-meme-card href="/memes/zero">
      <img data-meme-card-art="video" src="/still.jpg" alt="">
      <span data-meme-card-title>첫 장</span>
      <span data-meme-card-summary>첫 번째 뜻</span>
      <span class="meme-card-safety"><span>써도 됨</span></span>
    </a>
    <a data-dictionary-entry href="/memes/one">
      <b>둘째 장</b>
      <span data-entry-summary>두 번째 뜻</span>
      <span data-entry-signal>맥락 주의</span>
    </a>
    <ol><li><a data-directory-entry href="/memes/two">셋째 장</a><p>세 번째 뜻</p></li></ol>
  </section>`;

const motion = Object.assign(new EventTarget(), { matches: false });
const disconnect = vi.fn();
const dialog = () => document.querySelector<HTMLDialogElement>("dialog")!;
const trigger = () => document.querySelector<HTMLButtonElement>("[data-deck-open]")!;
const press = (key: string) => dialog().dispatchEvent(new KeyboardEvent("keydown", { key, cancelable: true }));

beforeEach(() => {
  document.body.innerHTML = markup;
  motion.matches = false;
  vi.stubGlobal("matchMedia", () => motion);
  vi.stubGlobal("ResizeObserver", class {
    observe() {}
    disconnect = disconnect;
  });
  // jsdom does not implement the native top layer or a layout engine.
  Object.assign(HTMLDialogElement.prototype, {
    showModal(this: HTMLDialogElement) { this.open = true; },
    close(this: HTMLDialogElement) { this.open = false; this.dispatchEvent(new Event("close")); },
  });
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(360);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(206);
});
afterEach(() => {
  dialog()?.close();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("the optional Three.js viewer", () => {
  it("releases the modal scroll lock before a page is put in the back-forward cache", () => {
    openDeck(trigger());
    expect(dialog().open).toBe(true);
    window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
    expect(dialog()).toBeNull();
    expect(disconnect).toHaveBeenCalledOnce();
  });

  it("keeps current order, local links, captions and the safety level for each kind of entry", () => {
    const rows = readSlides(document.body);
    expect(rows.map((s) => [s.title, s.summary, new URL(s.href).pathname])).toEqual([
      ["첫 장", "첫 번째 뜻", "/memes/zero"],
      ["둘째 장", "두 번째 뜻", "/memes/one"],
      ["셋째 장", "세 번째 뜻", "/memes/two"],
    ]);
    expect(rows[0].src).toBe(new URL("/still.jpg", location.href).href);
    expect(rows[1].signal?.textContent).toBe("맥락 주의");
    expect(rows[2].src).toBeUndefined();
  });

  it("ignores hidden items, foreign URLs and missing images from image-only results", () => {
    document.body.innerHTML = `<div data-image-only>
      <a data-meme-card href="/hidden" hidden><b>hidden</b></a>
      <div aria-hidden="true"><a data-dictionary-entry href="/old"><b>old</b></a></div>
      <a data-meme-card href="/failed"><span data-meme-card-art="fallback"></span><b>failed</b></a>
      <a data-meme-card href="https://example.org/x"><b>external</b></a>
      <a data-meme-card href="/empty"></a>
    </div>`;
    expect(readSlides(document.body)).toEqual([]);
    document.body.firstElementChild!.removeAttribute("data-image-only");
    expect(readSlides(document.body).map((s) => s.title)).toEqual(["failed"]);
  });

  it("moves by keyboard, wraps, and restores the opener after releasing the renderer", () => {
    openDeck(trigger());
    expect(dialog().open).toBe(true);
    expect(dialog().querySelector("h2")?.textContent).toBe("첫 장");
    expect(dialog().querySelector(".deck-signal")?.textContent).toBe("써도 됨");
    expect(dialog().querySelectorAll(".deck-print").length).toBeLessThanOrEqual(5);
    expect(document.querySelector(".meme-card-safety")?.textContent).toBe("써도 됨");
    press("ArrowLeft");
    expect(dialog().querySelector(".deck-position")?.textContent).toBe("3 / 3");
    expect(dialog().querySelector("a")?.pathname).toBe("/memes/two");
    press("ArrowRight");
    expect(dialog().querySelector(".deck-position")?.textContent).toBe("1 / 3");
    press("End");
    press("ArrowLeft");
    expect(dialog().querySelector(".deck-signal")?.textContent).toBe("맥락 주의");
    press("Home");
    expect(dialog().querySelector("a")?.pathname).toBe("/memes/zero");
    dialog().close();
    expect(disconnect).toHaveBeenCalledTimes(1);
    expect(document.querySelector("dialog")).toBeNull();
    expect(document.activeElement).toBe(trigger());
  });

  it("switches to one still without losing the active entry when motion is reduced", () => {
    trigger().dataset.deckOpen = "ja";
    openDeck(trigger());
    press("ArrowRight");
    motion.matches = true;
    motion.dispatchEvent(new Event("change"));
    expect(dialog().querySelectorAll(".deck-print")).toHaveLength(1);
    expect(dialog().querySelector(".deck-quote")?.textContent).toBe("둘째 장");
    expect(dialog().querySelector(".deck-read")?.textContent).toBe("解説を読む");
    expect(dialog().querySelector("iframe")).toBeNull();
    dialog().querySelector<HTMLButtonElement>('[aria-label="次のミーム"]')!.click();
    expect(dialog().querySelector(".deck-quote")?.textContent).toBe("셋째 장");
  });

  it("leaves an empty section alone and never exposes a broken next action", () => {
    document.querySelectorAll("a").forEach((el) => el.remove());
    openDeck(trigger());
    expect(dialog()).toBeNull();
    trigger().insertAdjacentHTML("afterend", '<a data-dictionary-entry href="/only"><b>한 개</b></a>');
    openDeck(trigger());
    expect(dialog().querySelectorAll(".deck-controls button[hidden]")).toHaveLength(2);
    expect(dialog().querySelectorAll(".deck-print")).toHaveLength(1);
  });
});
