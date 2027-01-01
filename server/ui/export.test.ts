// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const start = new Function("onFrame", readFileSync("server/ui/export.js", "utf8"));
const copies = JSON.parse(readFileSync("server/i18n/frame.json", "utf8")).export;

const pick = (selector: string) => document.querySelector<HTMLButtonElement>(selector)!;
const saved = vi.fn();
const request = vi.fn();

beforeEach(() => {
  document.body.innerHTML = `
    <button data-export="synthet1" data-export-locale="ko">Export</button>
    <template data-export-panel>
      <section>
        <button data-export-close></button>
        <button data-export-template="classic"></button>
        <button data-export-template="bold"></button>
        <button data-export-format="card"></button>
        <button data-export-format="story"></button>
        <button data-export-quality="standard" data-copy-key="standard"></button>
        <button data-export-quality="hd" data-copy-key="hd"></button>
        <p data-copy-key="qualityNote"></p>
        <p data-export-error></p>
        <button data-export-download></button>
      </section>
    </template>`;
  pick("[data-export]").dataset.exportCopy = JSON.stringify(copies.ko);
  vi.stubGlobal("fetch", request);
  class TestURL extends URL {
    static createObjectURL = vi.fn(() => "blob:synthetic");
    static revokeObjectURL = vi.fn();
  }
  vi.stubGlobal("URL", TestURL);
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
    saved(this.download);
  });
  start(vi.fn());
  pick("[data-export]").click();
});

afterEach(() => {
  request.mockReset();
  saved.mockReset();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("export quality", () => {
  it("keeps standard the default and offers the Plus HD choice", async () => {
    request.mockResolvedValue({ ok: true, blob: async () => new Blob() });
    expect(pick("[data-export-quality=standard]").getAttribute("aria-pressed")).toBe("true");
    expect(pick("[data-export-quality=hd]").textContent).toContain("Plus");
    pick("[data-export-download]").click();
    await vi.waitFor(() => expect(saved).toHaveBeenCalledWith("memecatch-synthet1-classic-card.png"));
    expect(request).toHaveBeenCalledWith("/memes/synthet1/export?template=classic&format=card", { cache: "no-store" });
  });

  it("uses server denial, not a browser hint, and supports a standard retry", async () => {
    request.mockResolvedValueOnce({ ok: false, status: 403, json: async () => ({ error: "plus_required" }) });
    pick("[data-export-quality=hd]").click();
    pick("[data-export-download]").click();
    await vi.waitFor(() => expect(document.querySelector("[data-export-error]")?.textContent).toBe(copies.ko.plusRequired));
    expect(request).toHaveBeenCalledWith("/memes/synthet1/export?template=classic&format=card&quality=hd", { cache: "no-store" });
    expect(saved).not.toHaveBeenCalled();
    request.mockResolvedValueOnce({ ok: true, blob: async () => new Blob() });
    pick("[data-export-quality=standard]").click();
    pick("[data-export-download]").click();
    await vi.waitFor(() => expect(saved).toHaveBeenCalledWith("memecatch-synthet1-classic-card.png"));
  });

  it("names the actual requested quality and format even if the selection changes while rendering", async () => {
    let finish!: (value: { ok: boolean; blob: () => Promise<Blob> }) => void;
    request.mockReturnValue(new Promise((resolve) => { finish = resolve; }));
    pick("[data-export-quality=hd]").click();
    pick("[data-export-format=story]").click();
    pick("[data-export-download]").click();
    pick("[data-export-quality=standard]").click();
    pick("[data-export-format=card]").click();
    finish({ ok: true, blob: async () => new Blob() });
    await vi.waitFor(() => expect(saved).toHaveBeenCalledWith("memecatch-synthet1-classic-story-hd.png"));
  });
});
