// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, expect, it, vi } from "vitest";

const start = new Function(readFileSync("server/ui/gallery.js", "utf8"));
const get = <T extends HTMLElement = HTMLElement>(selector: string) => document.querySelector<T>(selector)!;

afterEach(() => {
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

it("keeps links usable, loads only a requested scene and releases it on navigation", () => {
  document.body.innerHTML = `
    <main data-gallery>
      <button hidden data-gallery-mode><span>간단히 보기</span></button>
      <ul><li>
        <a data-dictionary-entry href="/memes/one"><b>첫 노래</b><span data-entry-summary>한 소절</span></a>
        <button data-scene="hubTest0001" hidden></button>
      </li></ul>
      <dialog data-scene-dialog>
        <h2 id="scene-title"></h2><button data-scene-close></button>
        <div data-scene-player></div><p data-scene-summary></p>
        <a data-scene-article></a><a data-scene-original></a>
      </dialog>
    </main>`;
  const modal = get<HTMLDialogElement>("dialog");
  modal.showModal = () => { modal.open = true; };
  modal.close = () => { modal.open = false; modal.dispatchEvent(new Event("close")); };
  start();
  const button = get("[data-scene]");
  expect(button.hidden).toBe(false);
  get("[data-gallery-mode]").click();
  expect(get("main").hasAttribute("data-compact")).toBe(true);
  expect(document.querySelector("iframe")).toBeNull();
  button.click();
  expect(modal.open).toBe(true);
  expect(get("#scene-title").textContent).toBe("첫 노래");
  expect(get<HTMLIFrameElement>("iframe").src).toContain("https://www.youtube-nocookie.com/embed/hubTest0001?");
  expect(get<HTMLAnchorElement>("[data-scene-article]").pathname).toBe("/memes/one");
  expect(get<HTMLAnchorElement>("[data-scene-original]").search).toBe("?v=hubTest0001");
  get("[data-scene-close]").click();
  expect(document.activeElement).toBe(button);
  expect(document.querySelector("iframe")).toBeNull();
  button.click();
  window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
  expect(modal.open).toBe(false);
  expect(document.querySelector("iframe")).toBeNull();
  button.dataset.scene = "../invalid";
  button.click();
  expect(modal.open).toBe(false);
  expect(get<HTMLAnchorElement>("[data-dictionary-entry]").pathname).toBe("/memes/one");
});
