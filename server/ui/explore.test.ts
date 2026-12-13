// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, expect, it, vi } from "vitest";

const start = new Function(readFileSync("server/ui/explore.js", "utf8"));

afterEach(() => {
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

it("uses the latest position when a fast scroll batches two crossings of the grid end", async () => {
  const parts = ["banner", "searching", "pending-more", "skeleton", "sentinel", "more", "failed", "end"];
  document.body.innerHTML = `
    <div data-explore-filters><form role="search"><input name="q"></form><button data-explore-panel-toggle></button></div>
    <section data-explore-grid='{"pending":[],"alternatives":[],"hasMore":true,"offset":48}'>
      <div><ul data-explore-list><li data-explore-item="a" data-key="a" data-pref="1"></li></ul></div>
      <template data-explore-parts>
        ${parts.map((name) => `<div data-part="${name}"><div><button></button></div></div>`).join("")}
      </template>
    </section>`;
  let notify!: (...positions: boolean[]) => void;
  vi.stubGlobal("IntersectionObserver", class {
    constructor(callback: (entries: { isIntersecting: boolean }[]) => void) {
      notify = (...positions) => callback(positions.map((isIntersecting) => ({ isIntersecting })));
    }
    observe() {}
    disconnect() {}
  });
  vi.stubGlobal("addEventListener", vi.fn());
  const request = vi.fn().mockResolvedValue({
    ok: true,
    json: async () => ({ items: [{ id: "b", key: "b", pref: 1, card: "<a>Next</a>" }], scanned: 1, hasMore: false }),
  });
  vi.stubGlobal("fetch", request);
  start();
  notify(true, false);
  expect(request).not.toHaveBeenCalled();
  notify(false, true);
  expect(request).toHaveBeenCalledExactlyOnceWith("/_axum/explore/more?from=48", { credentials: "same-origin" });
  await vi.waitFor(() => expect(document.querySelectorAll("[data-explore-item]")).toHaveLength(2));
});
