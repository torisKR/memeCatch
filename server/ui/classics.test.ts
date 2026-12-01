// @vitest-environment jsdom

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { classicsMaker, classicWork } from "@/server/ui/classics";

const CREDIT = {
  ssireum: "김홍도 〈씨름〉 · 조선 18세기 후반 · 국립중앙박물관 소장\n출처: 공유마당(한국데이터베이스산업진흥원) UCI G905-13216448\nCC BY 4.0 · 원작에 자막을 더함 · catchmeme.com",
  seodang: "김홍도 〈서당〉 · 조선 18세기 후반 · 국립중앙박물관 소장\n출처: 공유마당(한국데이터베이스산업진흥원) UCI G905-13216434\nCC BY 4.0 · 원작에 자막을 더함 · catchmeme.com",
};

// The markup server/src/pages/studio/classics.rs prints, cut to what the script reads.
function page() {
  const radio = (slug: string, title: string, checked: boolean) => `
    <input type="radio" name="work" value="${slug}" ${checked ? "checked" : ""} data-image="/images/classics/${slug}.webp"
      data-title="${title}" data-bubble="0.4,0.3" data-credit="${CREDIT[slug as keyof typeof CREDIT]}" data-top="위 ${title}" data-bottom="아래 ${title}">`;
  document.body.innerHTML = `
    <main data-classics><section><form data-classics-form>
      ${radio("ssireum", "씨름", true)}${radio("seodang", "서당", false)}
      <canvas data-classics-canvas></canvas><span data-classics-credit></span>
      <input name="top"><input name="bottom"><input name="bubble">
      <select name="place"><option value="suggested" selected>추천</option><option value="0.2,0.25">왼쪽 위</option><option value="custom">누른 곳</option></select>
      <button type="button" data-classics-example>예시</button><button type="button" data-classics-clear>지우기</button>
      <button type="button" disabled data-classics-save>PNG 저장</button><button type="button" disabled data-classics-share>공유하기</button>
      <p role="status" data-classics-status></p>
    </form></section>
    <a href="/studio/classics?work=seodang#classics-maker" data-classics-pick="seodang">이 그림으로 만들기</a></main>`;
  return document.querySelector("main") as HTMLElement;
}

const drawn: string[] = [];

beforeEach(() => {
  drawn.length = 0;
  // jsdom has no canvas: a context that records text, and a PNG of one byte.
  const context = new Proxy(
    { font: "10px a", measureText: (text: string) => ({ width: text.length * 10 }), fillText: (text: string) => drawn.push(text), createLinearGradient: () => ({ addColorStop() {} }) },
    { get: (target, key) => (key in target ? target[key as keyof typeof target] : () => {}), set: (target, key, value) => Reflect.set(target, key, value) },
  );
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(context as unknown as CanvasRenderingContext2D);
  vi.spyOn(HTMLCanvasElement.prototype, "toBlob").mockImplementation((done) => done(new Blob(["p"], { type: "image/png" })));
  // Images load at once, as a 1000 × 1200 painting.
  vi.stubGlobal(
    "Image",
    class {
      naturalWidth = 1000;
      naturalHeight = 1200;
      onload: (() => void) | null = null;
      decoding = "";
      set src(_value: string) {
        queueMicrotask(() => this.onload?.());
      }
    },
  );
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => (callback(0), 1));
  vi.stubGlobal("cancelAnimationFrame", () => {});
  URL.createObjectURL = vi.fn(() => "blob:png");
  URL.revokeObjectURL = vi.fn();
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
const location = (search = "") => ({ origin: "https://catchmeme.com", pathname: "/studio/classics", search }) as Location;

describe("고전짤 만들기", () => {
  it("reads a choice as the server printed it", () => {
    const main = page();
    const work = classicWork(main.querySelector('input[value="ssireum"]') as HTMLInputElement);
    expect(work).toMatchObject({ slug: "ssireum", title: "씨름", bubble: [0.4, 0.3], image: "/images/classics/ssireum.webp" });
    expect(work.credit).toHaveLength(3);
  });

  it("opens the painting of ?work=, draws its credit and enables saving once it has loaded", async () => {
    const main = page();
    classicsMaker(main, { location: location("?work=seodang"), navigator });
    const save = main.querySelector("[data-classics-save]") as HTMLButtonElement;
    expect(save.disabled).toBe(true);
    await settle();
    expect((main.querySelector('input[value="seodang"]') as HTMLInputElement).checked).toBe(true);
    expect(main.querySelector("[data-classics-credit]")?.textContent).toBe(CREDIT.seodang);
    for (const line of CREDIT.seodang.split("\n")) expect(drawn).toContain(line);
    expect(save.disabled).toBe(false);
    expect(main.querySelector('[role="status"]')?.textContent).toContain("서당");
  });

  it("puts the example captions in, draws them, and saves a PNG named after the painting", async () => {
    const main = page();
    classicsMaker(main, { location: location(), navigator });
    await settle();
    (main.querySelector("[data-classics-example]") as HTMLButtonElement).click();
    expect((main.querySelector('input[name="top"]') as HTMLInputElement).value).toBe("위 씨름");
    expect(drawn).toContain("아래 씨름");

    const names: string[] = [];
    vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
      names.push(this.download);
    });
    (main.querySelector("[data-classics-save]") as HTMLButtonElement).click();
    await settle();
    expect(names).toEqual(["memecatch-classic-ssireum.png"]);
    // The PNG was drawn with the credit right before it was saved.
    expect(drawn.slice(-3)).toEqual(CREDIT.ssireum.split("\n"));
  });

  it("shares the file where the browser can, and copies a link to the painting otherwise", async () => {
    const main = page();
    const writeText = vi.fn(async () => {});
    classicsMaker(main, { location: location(), navigator: { clipboard: { writeText } } as unknown as Navigator });
    await settle();
    (main.querySelector("[data-classics-share]") as HTMLButtonElement).click();
    await settle();
    expect(writeText).toHaveBeenCalledWith("https://catchmeme.com/studio/classics?work=ssireum");

    const share = vi.fn(async () => {});
    const other = page();
    classicsMaker(other, { location: location(), navigator: { canShare: () => true, share } as unknown as Navigator });
    await settle();
    (other.querySelector("[data-classics-share]") as HTMLButtonElement).click();
    await settle();
    expect(share).toHaveBeenCalledTimes(1);
    const [{ files }] = share.mock.calls[0] as unknown as [{ files: File[] }];
    expect(files[0].name).toBe("memecatch-classic-ssireum.png");
  });

  it("picks a painting from its explanation without leaving the page", async () => {
    const main = page();
    Element.prototype.scrollIntoView = vi.fn();
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    classicsMaker(main, { location: location(), navigator });
    await settle();
    (main.querySelector("[data-classics-pick]") as HTMLAnchorElement).click();
    await settle();
    expect((main.querySelector('input[value="seodang"]') as HTMLInputElement).checked).toBe(true);
    expect(main.querySelector("[data-classics-credit]")?.textContent).toBe(CREDIT.seodang);
  });
});
