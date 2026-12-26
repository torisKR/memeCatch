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
  it("cycles within a scene and remembers a previous choice", () => {
    document.body.innerHTML = `<section data-reply-picker>
      <div class="reply-tabs" hidden><button data-scene="응원"></button><button data-scene="칭찬"></button></div>
      <div data-reply="응원">A</div><div data-reply="응원" hidden>B</div><div data-reply="칭찬" hidden>C</div>
      <div class="reply-foot" hidden><span data-position></span><button data-next-reply></button></div>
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
  });

  it("filters headings and copy, handles no results and restores folded years", () => {
    document.body.innerHTML = `<section id="usage-library"><div class="usage-tools" hidden>
      <input type="search"><select><option value="all"></option><option value="example"></option><option value="mixed"></option></select>
      <button data-reset-usage></button></div><p data-match-count></p>
      <details data-usage-year open><summary data-year-count></summary><div data-entry data-mixed>연말정산</div></details>
      <details data-usage-year><summary data-year-count></summary><div data-entry data-example>SKY 캐슬</div></details></section>`;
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
    select.value = "example";
    select.dispatchEvent(new Event("change"));
    expect(document.querySelector("[data-match-count]")?.textContent).toContain("1편");
    document.querySelector<HTMLButtonElement>("[data-reset-usage]")!.click();
    expect(years.map(el => el.open)).toEqual([true, false]);
    expect(years.every(el => !el.hidden)).toBe(true);
    expect(document.activeElement).toBe(input);
  });
});
