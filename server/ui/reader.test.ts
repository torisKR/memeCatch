// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const start = new Function("root", readFileSync("server/ui/reader.js", "utf8"));
const headings = ["장면", "뜻", "출처"].map((label, i) => `<section><h2 id="part-${i}">${label}</h2></section>`);
const links = () => [...document.querySelectorAll<HTMLAnchorElement>(".reading-index a")];

beforeEach(() => {
  vi.stubGlobal("addEventListener", vi.fn());
});
afterEach(() => {
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

describe("article index", () => {
  it("only links actual sections and leaves short articles untouched", () => {
    document.body.innerHTML = `<main data-meme-id="m"><article>
      <section class="answer-card-in"></section>${headings[0]}${headings[2]}
    </article></main>`;
    start(document.documentElement);
    expect(links()).toHaveLength(0);
    document.querySelector("article")!.insertAdjacentHTML("beforeend", headings[1]);
    start(document.documentElement);
    expect(links().map((el) => [el.hash, el.textContent])).toEqual([
      ["#part-0", "장면"], ["#part-2", "출처"], ["#part-1", "뜻"],
    ]);
    expect(links().filter((link) => link.hasAttribute("aria-current"))).toHaveLength(1);
  });

  it("uses the issue's public item anchors, excluding the ad and footnotes", () => {
    const picks = [1, 2, 3].map((i) => `<article id="item-${i}"><div><h2><a>대사 ${i}</a></h2></div></article>`);
    document.body.innerHTML = `<div id="content" data-section="weekly"><main>
      <p class="page-lede">호 소개</p>
      <div>${picks.join('<aside>광고</aside>')}</div>
      <section><h2 id="weekly-sources">출처</h2></section>
    </main></div>`;
    start(document.documentElement);
    expect(links().map((a) => a.hash)).toEqual(["#item-1", "#item-2", "#item-3"]);
    expect(links()[0].querySelector("span")?.textContent).toBe("대사 1");
    expect(links()[0].firstChild?.textContent).toBe("01");
  });

  it("uses the guide's own heading anchors", () => {
    document.body.innerHTML = `<div id="content" data-section="guides"><main><article>
      <p class="page-lede">가이드 소개</p>${headings.join("")}
    </article></main></div>`;
    start(document.documentElement);
    expect(document.querySelector(".page-lede + nav")?.getAttribute("aria-label")).toBe("이 문서에서");
    expect(links().every((a) => !!document.getElementById(a.hash.substring(1)))).toBe(true);
  });

  it("respects the edition language and sections grouped after the language menu", () => {
    document.body.innerHTML = `<main><article lang="ja"><header></header><nav></nav>
      <div>${headings.join("")}</div>
    </article></main>`;
    start(document.documentElement);
    expect(document.querySelector(".reading-index")?.getAttribute("aria-label")).toBe("このページの目次");
    expect(links()).toHaveLength(3);
  });
});

describe("reply picker and usage archive", () => {
  it("changes the explore prompt without moving the grid or replacing filters", () => {
    document.body.innerHTML = `<section data-browse-replies>
      <a data-browse-example>A</a><a data-browse-example hidden>B</a><button data-browse-next hidden></button>
    </section><div data-explore-grid>1 2 3</div>`;
    const grid = document.querySelector("[data-explore-grid]");
    start(document.documentElement);
    const next = document.querySelector<HTMLButtonElement>("[data-browse-next]")!;
    expect(next.hidden).toBe(false);
    for (const label of ["B", "A"]) {
      next.click();
      expect(document.querySelector("[data-browse-example]:not([hidden])")?.textContent).toBe(label);
      expect(document.querySelector("[data-explore-grid]")).toBe(grid);
    }
  });

  it("opens the bookmarked reply and keeps the next link shareable", () => {
    history.replaceState(null, "", "/records#reply-bbbb1111");
    try {
      document.body.innerHTML = `<section id="replies" data-reply-picker>
        <div class="reply-tabs" hidden><button data-scene="응원"></button></div>
        <div data-reply="응원" data-reply-key="aaaa1111">A</div><div data-reply="응원" data-reply-key="bbbb1111" hidden>B</div>
        <div class="reply-foot" hidden><span data-position></span><button data-next-reply></button></div>
      </section>`;
      start(document.documentElement);
      expect(document.querySelector("[data-reply]:not([hidden])")?.textContent).toBe("B");
      document.querySelector<HTMLButtonElement>("[data-next-reply]")!.click();
      expect(location.hash).toBe("#reply-aaaa1111");
    } finally {
      history.replaceState(null, "", "/");
    }
  });

  it("cycles within a scene and remembers a previous choice", () => {
    document.body.innerHTML = `<section data-reply-picker>
      <div class="reply-tabs" hidden><button data-scene="응원"></button><button data-scene="칭찬"></button></div>
      <div data-reply="응원" data-reply-key="aaaa1111">A</div><div data-reply="응원" data-reply-key="bbbb1111" hidden>B</div><div data-reply="칭찬" hidden>C</div>
      <div class="reply-foot" hidden><button data-prev-reply></button><span data-position></span><button data-next-reply></button></div>
    </section>`;
    start(document.documentElement);
    const click = (selector: string) => document.querySelector<HTMLButtonElement>(selector)!.click();
    const shown = () => [...document.querySelectorAll("[data-reply]:not([hidden])")].map(el => el.textContent);
    expect(shown()).toEqual(["A"]);
    click("[data-next-reply]");
    expect(shown()).toEqual(["B"]);
    click('[data-scene="칭찬"]');
    expect(shown()).toEqual(["C"]);
    expect(document.querySelector('.reply-foot[hidden]')).toBeTruthy();
    expect(document.querySelector('[aria-pressed="true"]')?.getAttribute("data-scene")).toBe("칭찬");
    click('[data-scene="응원"]');
    expect(shown()).toEqual(["B"]);
    click("[data-next-reply]");
    expect(shown()).toEqual(["A"]);
    click("[data-prev-reply]");
    expect(shown()).toEqual(["B"]);
  });

  it("filters headings and copy, handles no results and restores folded years", () => {
    document.body.innerHTML = `<section id="usage-library"><div class="usage-tools" hidden>
      <input type="search"><select data-usage-type><option value="all"></option><option value="headline"></option><option value="mixed"></option></select>
      <select data-usage-scene><option value=""></option><option value="약속·초대">약속·초대</option><option value="응원">응원</option></select>
      <button data-reset-usage></button></div><p data-match-count></p>
      <details data-usage-year open><summary data-year-count></summary><div data-entry data-mixed>연말정산</div></details>
      <details data-usage-year><summary data-year-count></summary><div data-entry data-use="약속·초대">SKY 캐슬 약속에 늦을 때<span class="usage-match" hidden>십 분 뒤 도착해</span></div></details></section>`;
    start(document.documentElement);
    const years = [...document.querySelectorAll("details")];
    const input = document.querySelector("input")!;
    const select = document.querySelector("select")!;
    input.value = "sky캐슬";
    input.dispatchEvent(new Event("input"));
    expect(years.map(el => el.hidden)).toEqual([true, false]);
    expect(years[1].open).toBe(true);
    select.value = "mixed";
    select.dispatchEvent(new Event("change"));
    expect(document.querySelector("[data-match-count]")?.textContent).toContain("없어요");
    select.value = "headline";
    select.dispatchEvent(new Event("change"));
    expect(document.querySelector("[data-match-count]")?.textContent).toContain("1편");
    const scene = document.querySelector<HTMLSelectElement>("[data-usage-scene]")!;
    scene.value = "응원";
    scene.dispatchEvent(new Event("change"));
    expect(years.every(el => el.hidden)).toBe(true);
    scene.value = "약속·초대";
    for (const query of ["약속 늦을 때", "약속에 늦었을 때", "약속에늦었을때", "십분", "도착해"]) {
      input.value = query;
      input.dispatchEvent(new Event("input"));
      expect(years.map(el => el.hidden)).toEqual([true, false]);
      expect(document.querySelector<HTMLElement>(".usage-match")?.hidden).toBe(false);
    }
    document.querySelector<HTMLButtonElement>("[data-reset-usage]")!.click();
    expect(scene.value).toBe("");
    expect(document.querySelector<HTMLElement>(".usage-match")?.hidden).toBe(true);
    expect(years.map(el => el.open)).toEqual([true, false]);
    expect(years.every(el => !el.hidden)).toBe(true);
    expect(document.activeElement).toBe(input);
  });
});
describe("editorial reading", () => {
  it("uses concise labels for section links while preserving the full heading", () => {
    document.body.innerHTML = `<main data-meme-id="m"><article data-essay="test">
      <header class="essay-intro"></header><section><h2 id="origin" data-index-title="뜻과 유래">어디에서 온 말일까?</h2></section>
      ${headings[1]}${headings[2]}
    </article></main>`;
    start(document.documentElement);
    expect(links().map(a => a.textContent)).toEqual(["뜻과 유래", "뜻", "출처"]);
    expect(links()[0].hash).toBe("#origin");
    expect(document.getElementById("origin")?.textContent).toBe("어디에서 온 말일까?");
  });

  it("requires two continuous visible seconds and only reports the public key", () => {
    vi.useFakeTimers();
    const track = vi.fn();
    const disconnect = vi.fn();
    let sample!: (ratio: number) => void;
    const state = vi.spyOn(document, "visibilityState", "get").mockReturnValue("visible");
    try {
      vi.stubGlobal("gtag", vi.fn());
      vi.stubGlobal("track", track);
      vi.stubGlobal("IntersectionObserver", class {
        constructor(cb: (samples: object[]) => void) {
          sample = ratio => cb([{ isIntersecting: ratio > 0, intersectionRatio: ratio }]);
        }
        observe() {}
        disconnect = disconnect;
      });
      document.body.innerHTML = '<article data-essay="m9qmrhxz"><div data-essay-compare>본문</div></article>';
      start(document.documentElement);
      sample(0.49);
      vi.advanceTimersByTime(3000);
      sample(0.6);
      vi.advanceTimersByTime(1700);
      state.mockReturnValue("hidden");
      document.dispatchEvent(new Event("visibilitychange"));
      vi.advanceTimersByTime(4000);
      state.mockReturnValue("visible");
      document.dispatchEvent(new Event("visibilitychange"));
      vi.advanceTimersByTime(1700);
      sample(0);
      vi.advanceTimersByTime(2100);
      expect(track).toHaveBeenCalledTimes(1);
      sample(0.5);
      vi.advanceTimersByTime(2000);
      document.dispatchEvent(new Event("visibilitychange"));
      vi.advanceTimersByTime(3000);
      expect(disconnect).toHaveBeenCalledOnce();
      expect(track.mock.calls).toEqual([
        ["essay_open", { short_id: "m9qmrhxz" }, "ga"],
        ["essay_compare", { short_id: "m9qmrhxz" }, "ga"],
      ]);
    } finally {
      state.mockRestore();
      vi.useRealTimers();
    }
  });
});
