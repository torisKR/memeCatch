export const IMAGE_PRESETS = {
  square: { label: "정사각형 1080", width: 1080, height: 1080 },
  vertical: { label: "세로 1080 × 1920", width: 1080, height: 1920 },
  landscape: { label: "가로 1200 × 630", width: 1200, height: 630 },
} as const;

export type ImagePreset = keyof typeof IMAGE_PRESETS;

export function sanitizeStudioText(value: string) {
  return value.replace(/[\u2013\u2014]/g, "-");
}

type CaptionOptions = {
  topText: string;
  bottomText: string;
  attribution?: string;
};

/** `text` broken at spaces into lines no wider than `maxWidth`, at most `maxLines` (the last one ends in "…" when cut). */
function wrapLines(context: CanvasRenderingContext2D, text: string, maxWidth: number, maxLines: number) {
  const sanitized = sanitizeStudioText(text).trim();
  if (!sanitized) return [];
  const lines: string[] = [];
  let line = "";
  for (const word of sanitized.split(/\s+/)) {
    const next = line ? `${line} ${word}` : word;
    if (context.measureText(next).width <= maxWidth || !line) line = next;
    else {
      lines.push(line);
      line = word;
    }
  }
  if (line) lines.push(line);
  const visible = lines.slice(0, maxLines);
  if (lines.length > maxLines) visible[maxLines - 1] = `${visible[maxLines - 1]}…`;
  return visible;
}

function drawWrappedText(
  context: CanvasRenderingContext2D,
  text: string,
  centerX: number,
  startY: number,
  maxWidth: number,
  maxLines: number,
  fromBottom = false,
) {
  const visible = wrapLines(context, text, maxWidth, maxLines);
  if (!visible.length) return;
  const lineHeight = Number.parseInt(context.font, 10) * 1.16;
  visible.forEach((value, index) => {
    const y = fromBottom
      ? startY - (visible.length - 1 - index) * lineHeight
      : startY + index * lineHeight;
    context.strokeText(value, centerX, y);
    context.fillText(value, centerX, y);
  });
}

function fitCaptionFont(
  context: CanvasRenderingContext2D,
  text: string,
  width: number,
  height: number,
) {
  let size = Math.round(Math.min(width, height) * 0.09);
  const minimum = Math.round(Math.min(width, height) * 0.045);
  while (size > minimum) {
    context.font = `900 ${size}px Arial, sans-serif`;
    if (context.measureText(text).width <= width * 1.8) break;
    size -= 4;
  }
  context.font = `900 ${size}px Arial, sans-serif`;
  context.lineWidth = Math.max(6, Math.round(size * 0.12));
}

export function renderImageArtifact(
  canvas: HTMLCanvasElement,
  image: CanvasImageSource,
  preset: ImagePreset,
  options: CaptionOptions,
) {
  const { width, height } = IMAGE_PRESETS[preset];
  const context = canvas.getContext("2d");
  if (!context) throw new Error("canvas_unavailable");
  canvas.width = width;
  canvas.height = height;

  const sourceWidth = "videoWidth" in image ? image.videoWidth : "naturalWidth" in image ? image.naturalWidth : width;
  const sourceHeight = "videoHeight" in image ? image.videoHeight : "naturalHeight" in image ? image.naturalHeight : height;
  const scale = Math.max(width / sourceWidth, height / sourceHeight);
  const drawWidth = sourceWidth * scale;
  const drawHeight = sourceHeight * scale;
  context.drawImage(image, (width - drawWidth) / 2, (height - drawHeight) / 2, drawWidth, drawHeight);

  const gradient = context.createLinearGradient(0, 0, 0, height);
  gradient.addColorStop(0, "rgba(0,0,0,.68)");
  gradient.addColorStop(0.28, "rgba(0,0,0,0)");
  gradient.addColorStop(0.72, "rgba(0,0,0,0)");
  gradient.addColorStop(1, "rgba(0,0,0,.72)");
  context.fillStyle = gradient;
  context.fillRect(0, 0, width, height);

  context.textAlign = "center";
  context.textBaseline = "top";
  context.fillStyle = "#fff";
  context.strokeStyle = "#050505";
  context.lineJoin = "round";
  fitCaptionFont(context, `${options.topText} ${options.bottomText}`, width, height);
  drawWrappedText(context, options.topText, width / 2, height * 0.055, width * 0.9, 3);
  context.textBaseline = "bottom";
  drawWrappedText(context, options.bottomText, width / 2, height * 0.91, width * 0.9, 3, true);

  context.textAlign = "left";
  context.textBaseline = "bottom";
  context.font = `700 ${Math.max(20, Math.round(width * 0.022))}px Arial, sans-serif`;
  context.lineWidth = 4;
  const footer = options.attribution?.trim() ? `출처: ${sanitizeStudioText(options.attribution.trim())}  ·  밈캐치` : "밈캐치";
  context.strokeText(footer, width * 0.035, height * 0.975);
  context.fillText(footer, width * 0.035, height * 0.975);
}

/** Width of a classic-painting PNG; its height follows the painting plus the credit band. */
export const CLASSIC_WIDTH = 1080;
const CLASSIC_FONT = '"Pretendard Variable", Pretendard, "Apple SD Gothic Neo", "Noto Sans KR", Arial, sans-serif';
const CREDIT_LINE = 36;
const CREDIT_PAD = 26;
const CREDIT_MIN_FONT = 16;

export type ClassicOptions = {
  topText: string;
  bottomText: string;
  bubbleText: string;
  /** Where the bubble's tail points, as fractions of the painting's width and height. */
  bubble: readonly [number, number];
  /** The attribution printed under the painting, one entry a line. A PNG is never drawn without it. */
  credit: readonly string[];
};

/** The PNG's size for a painting of `imageWidth` × `imageHeight` and `lines` credit lines. */
export function classicSize(imageWidth: number, imageHeight: number, lines: number) {
  const painting = Math.round((CLASSIC_WIDTH * imageHeight) / imageWidth);
  return { width: CLASSIC_WIDTH, painting, height: painting + lines * CREDIT_LINE + CREDIT_PAD * 2 };
}

/** The point of the painting under a click at (`x`, `y`) on the canvas shown `shownWidth` × `shownHeight`; null on the credit band. */
export function classicPoint(x: number, y: number, shownWidth: number, shownHeight: number, canvasHeight: number, painting: number) {
  const canvasY = (y / shownHeight) * canvasHeight;
  if (canvasY > painting) return null;
  const clamp = (value: number) => Math.min(1, Math.max(0, value));
  return [clamp(x / shownWidth), clamp(canvasY / painting)] as const;
}

function drawBubble(context: CanvasRenderingContext2D, text: string, anchor: readonly [number, number], width: number, painting: number) {
  const size = Math.round(width * 0.042);
  context.font = `800 ${size}px ${CLASSIC_FONT}`;
  const lines = wrapLines(context, text, width * 0.42, 3);
  if (!lines.length) return;
  const padX = size * 0.6;
  const padY = size * 0.45;
  const lineHeight = size * 1.2;
  const boxWidth = Math.max(...lines.map((line) => context.measureText(line).width)) + padX * 2;
  const boxHeight = lines.length * lineHeight + padY * 2;
  const tail = size * 0.9;
  const margin = width * 0.03;
  const ax = anchor[0] * width;
  const ay = anchor[1] * painting;
  const above = ay - tail - boxHeight >= margin;
  const x = Math.min(Math.max(ax - boxWidth / 2, margin), width - margin - boxWidth);
  const y = Math.min(above ? ay - tail - boxHeight : ay + tail, painting - margin - boxHeight);
  const baseY = above ? y + boxHeight : y;
  const tailX = Math.min(Math.max(ax, x + size), x + boxWidth - size);

  context.fillStyle = "#fffdf8";
  context.strokeStyle = "#1a1a1f";
  context.lineWidth = Math.max(3, Math.round(size * 0.08));
  context.lineJoin = "round";
  context.beginPath();
  context.roundRect(x, y, boxWidth, boxHeight, size * 0.55);
  context.fill();
  context.stroke();
  context.beginPath();
  context.moveTo(tailX - size * 0.35, baseY);
  context.lineTo(ax, ay);
  context.lineTo(tailX + size * 0.35, baseY);
  context.fill();
  context.stroke();
  // Hide the box's edge under the tail's base.
  context.fillRect(tailX - size * 0.35 + context.lineWidth, baseY - context.lineWidth / 2 - 1, size * 0.7 - context.lineWidth * 2, context.lineWidth + 2);

  context.fillStyle = "#1a1a1f";
  context.textAlign = "center";
  context.textBaseline = "top";
  lines.forEach((line, index) => context.fillText(line, x + boxWidth / 2, y + padY + index * lineHeight));
}

function drawCredit(context: CanvasRenderingContext2D, credit: readonly string[], width: number, top: number, height: number) {
  context.fillStyle = "#f4efe6";
  context.fillRect(0, top, width, height - top);
  context.fillStyle = "#2a2620";
  context.textAlign = "left";
  context.textBaseline = "top";
  const maxWidth = width - CREDIT_PAD * 2;
  credit.forEach((line, index) => {
    let size = index === 0 ? 24 : 21;
    const weight = index === 0 ? 800 : 600;
    do {
      context.font = `${weight} ${size}px ${CLASSIC_FONT}`;
      size -= 1;
    } while (context.measureText(line).width > maxWidth && size >= CREDIT_MIN_FONT);
    context.fillText(line, CREDIT_PAD, top + CREDIT_PAD + index * CREDIT_LINE);
  });
}

/**
 * A caption meme on a licensed painting: the painting at full width, the top and bottom captions, an optional speech
 * bubble, and the attribution band under the painting. Throws `credit_required` without a credit line, so a PNG never
 * leaves without its attribution.
 */
export function renderClassicArtifact(
  canvas: HTMLCanvasElement,
  image: CanvasImageSource & { naturalWidth: number; naturalHeight: number },
  options: ClassicOptions,
) {
  const credit = options.credit.map((line) => sanitizeStudioText(line).trim()).filter(Boolean);
  if (!credit.length) throw new Error("credit_required");
  const context = canvas.getContext("2d");
  if (!context) throw new Error("canvas_unavailable");
  const { width, height, painting } = classicSize(image.naturalWidth, image.naturalHeight, credit.length);
  canvas.width = width;
  canvas.height = height;
  context.drawImage(image, 0, 0, width, painting);

  const hasTop = Boolean(options.topText.trim());
  const hasBottom = Boolean(options.bottomText.trim());
  if (hasTop || hasBottom) {
    const gradient = context.createLinearGradient(0, 0, 0, painting);
    gradient.addColorStop(0, hasTop ? "rgba(0,0,0,.55)" : "rgba(0,0,0,0)");
    gradient.addColorStop(0.24, "rgba(0,0,0,0)");
    gradient.addColorStop(0.76, "rgba(0,0,0,0)");
    gradient.addColorStop(1, hasBottom ? "rgba(0,0,0,.6)" : "rgba(0,0,0,0)");
    context.fillStyle = gradient;
    context.fillRect(0, 0, width, painting);
    context.textAlign = "center";
    context.textBaseline = "top";
    context.fillStyle = "#fff";
    context.strokeStyle = "#050505";
    context.lineJoin = "round";
    fitCaptionFont(context, `${options.topText} ${options.bottomText}`, width, painting);
    drawWrappedText(context, options.topText, width / 2, painting * 0.045, width * 0.9, 3);
    context.textBaseline = "bottom";
    drawWrappedText(context, options.bottomText, width / 2, painting * 0.955, width * 0.9, 3, true);
  }
  drawBubble(context, options.bubbleText, options.bubble, width, painting);
  drawCredit(context, credit, width, painting, height);
}

export function renderDictionaryCard(
  canvas: HTMLCanvasElement,
  preset: ImagePreset,
  input: { name: string; summary: string; safety: string; detailUrl: string; source: string },
) {
  const { width, height } = IMAGE_PRESETS[preset];
  const context = canvas.getContext("2d");
  if (!context) throw new Error("canvas_unavailable");
  canvas.width = width;
  canvas.height = height;
  const gradient = context.createLinearGradient(0, 0, width, height);
  gradient.addColorStop(0, "#241612");
  gradient.addColorStop(0.55, "#6a2b1d");
  gradient.addColorStop(1, "#d63c1b");
  context.fillStyle = gradient;
  context.fillRect(0, 0, width, height);
  context.fillStyle = "rgba(255,255,255,.1)";
  context.fillRect(width * 0.055, height * 0.07, width * 0.89, height * 0.86);
  context.textAlign = "left";
  context.textBaseline = "top";
  context.fillStyle = "#ffb19c";
  context.font = `800 ${Math.round(width * 0.035)}px Arial, sans-serif`;
  context.fillText("밈 사전", width * 0.09, height * 0.12);
  context.fillStyle = "#fff";
  context.strokeStyle = "rgba(0,0,0,.55)";
  context.lineJoin = "round";
  context.textAlign = "center";
  context.font = `900 ${Math.round(width * 0.075)}px Arial, sans-serif`;
  context.lineWidth = 6;
  drawWrappedText(context, input.name, width * 0.5, height * 0.23, width * 0.8, 2);
  context.textAlign = "center";
  context.font = `700 ${Math.round(width * 0.035)}px Arial, sans-serif`;
  context.lineWidth = 4;
  drawWrappedText(context, input.summary, width * 0.5, height * 0.43, width * 0.75, 4);
  context.fillStyle = "#ffb19c";
  context.font = `800 ${Math.round(width * 0.028)}px Arial, sans-serif`;
  context.fillText(`사용 안전: ${sanitizeStudioText(input.safety || "검수 필요")}`, width * 0.5, height * 0.72);
  context.fillStyle = "#fff";
  context.font = `600 ${Math.round(width * 0.021)}px Arial, sans-serif`;
  context.fillText(sanitizeStudioText(input.detailUrl), width * 0.5, height * 0.79);
  context.fillText(input.source ? `출처: ${sanitizeStudioText(input.source)}` : "출처: 밈캐치 편집 데이터", width * 0.5, height * 0.84);
  context.font = `900 ${Math.round(width * 0.028)}px Arial, sans-serif`;
  context.fillText("밈캐치", width * 0.5, height * 0.9);
}

export function downloadBlob(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}
