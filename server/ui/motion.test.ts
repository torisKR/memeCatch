// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const start = new Function("root", readFileSync("server/ui/motion.js", "utf8"));
const media = (reduce: boolean) => vi.stubGlobal("matchMedia", (query: string) => ({ matches: query.includes("reduce") ? reduce : true }));
const settled = () => new Promise((resolve) => setTimeout(resolve));
class Observer {
  observe() {}
  unobserve() {}
  disconnect() {}
}

beforeEach(() => {
  vi.stubGlobal("ResizeObserver", Observer);
  vi.stubGlobal("IntersectionObserver", Observer);
  vi.stubGlobal("CSS", { supports: () => false });
  document.documentElement.lang = "ko";
});
afterEach(() => {
  // A fresh body: the layer's observers sit on the old one and go with it.
  document.body = document.createElement("body");
  vi.unstubAllGlobals();
});

describe("motion layer", () => {
  it("rests the pill on the current link and leaves every link its text", async () => {
    document.body.innerHTML = `<header data-site-header><div><nav>
      <a href="/weekly">이번 주 밈</a><a href="/explore" aria-current="page">밈 찾기</a>
    </nav></div></header>
    <footer data-frame="footer"><nav><a href="/about">밈캐치 소개</a></nav></footer>`;
    media(false);
    start(document.documentElement);
    const nav = document.querySelector("nav")!;
    const pill = nav.querySelector(".motion-pill")!;
    expect(nav.firstElementChild).toBe(pill);
    expect(pill.getAttribute("aria-hidden")).toBe("true");
    expect(pill.hasAttribute("data-on")).toBe(true);
    expect([...nav.querySelectorAll("a")].map((a) => a.textContent)).toEqual(["이번 주 밈", "밈 찾기"]);
    // No current link, no highlight.
    nav.querySelector("[aria-current]")!.removeAttribute("aria-current");
    await settled();
    expect(pill.hasAttribute("data-on")).toBe(false);
    const about = document.querySelector("footer a")!;
    expect(about.textContent).toBe("밈캐치 소개");
    expect(about.querySelectorAll(".motion-roll > span")).toHaveLength(5);
  });

  it("says a button was copied and takes it back, also with motion reduced", async () => {
    document.body.innerHTML = `<button data-copy="밈"><svg></svg><span>복사</span></button>
      <footer data-frame="footer"><nav><a href="/about">밈캐치 소개</a></nav></footer>
      <h1>그 밈, <em data-word-roll="뜻|유래">원본 장면</em>부터.</h1>`;
    media(true);
    start(document.documentElement);
    const button = document.querySelector("button")!;
    button.setAttribute("data-copied", "");
    await settled();
    expect(button.textContent).toBe("복사됨");
    expect(button.querySelectorAll(".motion-check")).toHaveLength(1);
    button.removeAttribute("data-copied");
    await settled();
    expect(button.textContent).toBe("복사");
    expect(button.querySelector(".motion-check")).toBeNull();
    // Reduced motion: no letters are split and the headline is left alone.
    expect(document.querySelector(".motion-roll")).toBeNull();
    expect(document.querySelector("h1")!.hasAttribute("aria-label")).toBe(false);
  });
});
