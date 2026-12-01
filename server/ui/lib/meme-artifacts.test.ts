import { describe, expect, it } from "vitest";

import { CLASSIC_WIDTH, classicPoint, classicSize, renderClassicArtifact, sanitizeStudioText } from "@/server/ui/lib/meme-artifacts";

describe("meme artifact text", () => {
  it("replaces visible long dashes in rendered output", () => {
    expect(sanitizeStudioText("앞—뒤–끝")).toBe("앞-뒤-끝");
  });
});

/** A 2D context that records the text it is asked to draw; text is 0.6 of the font size wide a character. */
function recordingCanvas() {
  const drawn: string[] = [];
  const context = {
    font: "16px sans-serif",
    fillStyle: "",
    strokeStyle: "",
    lineWidth: 1,
    lineJoin: "",
    textAlign: "",
    textBaseline: "",
    measureText: (text: string) => ({ width: text.length * Number.parseInt(context.font.replace(/^\d+ /, ""), 10) * 0.6 }),
    fillText: (text: string) => drawn.push(text),
    strokeText: () => {},
    drawImage: () => {},
    fillRect: () => {},
    createLinearGradient: () => ({ addColorStop: () => {} }),
    beginPath: () => {},
    roundRect: () => {},
    moveTo: () => {},
    lineTo: () => {},
    fill: () => {},
    stroke: () => {},
  };
  const canvas = { width: 0, height: 0, getContext: () => context } as unknown as HTMLCanvasElement;
  return { canvas, drawn };
}

const painting = { naturalWidth: 3690, naturalHeight: 4442 } as unknown as HTMLImageElement;
const credit = [
  "김홍도 〈씨름〉 · 조선 18세기 후반 · 국립중앙박물관 소장",
  "출처: 공유마당(한국데이터베이스산업진흥원) UCI G905-13216448",
  "CC BY 4.0 · 원작에 자막을 더함 · catchmeme.com",
];
const options = { topText: "마지막 남은 치킨", bottomText: "형제의 난", bubbleText: "내 거야", bubble: [0.5, 0.4] as const, credit };

describe("classic painting PNG", () => {
  it("prints every credit line under the painting, with the captions and the bubble", () => {
    const { canvas, drawn } = recordingCanvas();
    renderClassicArtifact(canvas, painting, options);
    for (const line of credit) expect(drawn).toContain(line);
    expect(drawn).toContain("마지막 남은 치킨");
    expect(drawn).toContain("형제의 난");
    expect(drawn).toContain("내 거야");
    expect(canvas.width).toBe(CLASSIC_WIDTH);
    expect(canvas.height).toBe(classicSize(3690, 4442, credit.length).height);
  });

  it("still prints the credit when there are no captions", () => {
    const { canvas, drawn } = recordingCanvas();
    renderClassicArtifact(canvas, painting, { ...options, topText: " ", bottomText: "", bubbleText: "" });
    expect(drawn).toEqual(credit);
  });

  it("refuses to draw a painting without its credit", () => {
    const { canvas, drawn } = recordingCanvas();
    expect(() => renderClassicArtifact(canvas, painting, { ...options, credit: [] })).toThrow("credit_required");
    expect(() => renderClassicArtifact(canvas, painting, { ...options, credit: ["  ", ""] })).toThrow("credit_required");
    expect(drawn).toEqual([]);
  });

  it("keeps the painting's proportions and adds a band for the credit", () => {
    const size = classicSize(1880, 2206, 3);
    expect(size.painting).toBe(Math.round((1080 * 2206) / 1880));
    expect(size.height).toBeGreaterThan(size.painting);
  });

  it("maps a tap on the preview to the painting, and ignores taps on the credit band", () => {
    const { painting: paintingHeight, height } = classicSize(1000, 1000, 3);
    // Shown at half size: the middle of the width, a quarter of the painting's height.
    expect(classicPoint(270, paintingHeight / 8, 540, height / 2, height, paintingHeight)).toEqual([0.5, 0.25]);
    expect(classicPoint(270, height / 2 - 2, 540, height / 2, height, paintingHeight)).toBeNull();
  });
});
