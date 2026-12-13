import { PerspectiveCamera, Scene } from "three";
import { CSS3DObject, CSS3DRenderer } from "three/addons/renderers/CSS3DRenderer.js";

export interface Slide {
  title: string;
  summary: string;
  src?: string;
  href: string;
  signal?: HTMLElement;
}

/** Only use the reader-visible results, in their current filtered order. */
export function readSlides(scope: Element) {
  const slides: Slide[] = [];
  const anchors = scope.querySelectorAll<HTMLAnchorElement>("a[data-meme-card], a[data-dictionary-entry], a[data-directory-entry]");
  for (const anchor of anchors) {
    if (anchor.closest('[hidden], [aria-hidden="true"]')) continue;
    if (anchor.closest("[data-image-only]") && anchor.querySelector('[data-meme-card-art="fallback"]')) continue;
    const text = (selector: string) => anchor.querySelector(selector)?.textContent?.trim() || "";
    const directory = anchor.hasAttribute("data-directory-entry");
    const title = directory ? anchor.textContent?.trim() : text("[data-meme-card-title], b");
    if (!title || anchor.origin !== location.origin) continue;
    const img = anchor.querySelector<HTMLImageElement>("img[data-meme-card-art]");
    slides.push({
      title,
      summary: directory
        ? anchor.parentElement?.querySelector("p")?.textContent?.trim() || ""
        : text("[data-meme-card-summary], [data-entry-summary]"),
      src: img?.currentSrc || img?.src,
      href: anchor.href,
      signal: anchor.querySelector<HTMLElement>(".meme-card-safety > span, [data-entry-signal]") ?? undefined,
    });
  }
  return slides;
}

const copy: Record<string, string[]> = {
  ko: ["이전 밈", "다음 밈", "닫기", "밈 해설 보기"],
  en: ["Previous meme", "Next meme", "Close", "Read the entry"],
  ja: ["前のミーム", "次のミーム", "閉じる", "解説を読む"],
  zh: ["上一个梗", "下一个梗", "关闭", "阅读解说"],
  "zh-tw": ["上一個迷因", "下一個迷因", "關閉", "閱讀解說"],
};

function element<K extends keyof HTMLElementTagNameMap>(tag: K, cls: string, text?: string) {
  const el = document.createElement(tag);
  el.className = cls;
  if (text) el.textContent = text;
  return el;
}

function button(label: string, path: string) {
  const el = element("button", "deck-button");
  el.type = "button";
  el.setAttribute("aria-label", label);
  const graphic = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  graphic.setAttribute("viewBox", "0 0 24 24");
  graphic.setAttribute("aria-hidden", "true");
  const line = document.createElementNS(graphic.namespaceURI, "path");
  line.setAttribute("d", path);
  graphic.append(line);
  el.append(graphic);
  return el;
}

const wrap = (value: number, length: number) => ((value % length) + length) % length;

function photograph(slide: Slide) {
  const card = element("div", "deck-print");
  const text = element("span", "deck-quote", slide.title);
  card.append(text);
  if (slide.src) {
    const img = element("img", "deck-image");
    img.alt = "";
    img.draggable = false;
    img.referrerPolicy = "no-referrer";
    img.addEventListener("error", () => img.remove(), { once: true });
    img.src = slide.src;
    card.append(img);
  }
  return new CSS3DObject(card);
}

/** Animate a window of at most five DOM images. A remote still is never
 * copied to WebGL, so thumbnails work with the provider's normal headers. */
export function openDeck(trigger: HTMLButtonElement) {
  const scope = trigger.closest("section, main");
  if (!scope) return;
  const slides = readSlides(scope);
  if (!slides.length) return;
  const [prevText, nextText, closeText, readText] = copy[trigger.dataset.deckOpen || "ko"] || copy.en;
  const dialog = element("dialog", "deck-dialog");
  const title = trigger.textContent?.trim() || readText;
  dialog.setAttribute("aria-label", title);
  const bar = element("div", "deck-bar");
  const position = element("span", "deck-position");
  const close = button(closeText, "M6 6l12 12M6 18 18 6");
  bar.append(element("span", "deck-label", title), position, close);
  const stage = element("div", "deck-stage");
  stage.setAttribute("aria-hidden", "true");
  const live = element("div", "deck-live");
  live.setAttribute("aria-live", "polite");
  live.setAttribute("aria-atomic", "true");
  const name = element("h2", "deck-name");
  const summary = element("p", "deck-summary");
  const signal = element("div", "deck-signal");
  live.append(signal, name, summary);
  const controls = element("div", "deck-controls");
  const prev = button(prevText, "M15 5l-7 7 7 7");
  const next = button(nextText, "M9 5l7 7-7 7");
  const read = element("a", "deck-read", readText);
  controls.append(prev, read, next);
  dialog.append(bar, stage, live, controls);
  document.body.append(dialog);
  const renderer = new CSS3DRenderer();
  const scene = new Scene();
  const camera = new PerspectiveCamera(36, 1, 1, 3000);
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  const cards = new Map<number, CSS3DObject>();
  stage.append(renderer.domElement);
  let current = 0, target = 0, frame = 0, last = 0, width = 0;
  let drag: { id: number; x: number; y: number; start: number } | undefined;
  const single = slides.length === 1;
  prev.hidden = next.hidden = single;
  const draw = () => {
    const mid = Math.round(current);
    const reach = reduce.matches || single ? 0 : 2;
    for (const [n, obj] of cards) {
      if (Math.abs(n - mid) > reach) {
        scene.remove(obj);
        cards.delete(n);
      }
    }
    for (let n = mid - reach; n <= mid + reach; n++) {
      let obj = cards.get(n);
      if (!obj) {
        obj = photograph(slides[wrap(n, slides.length)]);
        scene.add(obj);
        cards.set(n, obj);
      }
      const x = n - current;
      const distance = Math.abs(x);
      obj.element.style.width = width + "px";
      obj.element.style.opacity = String(Math.max(0, 1 - distance * 0.56));
      obj.position.set(x * width * 0.84, -distance * 9, -distance * width * 0.49);
      obj.rotation.set(0, -x * 0.48, -x * 0.055);
    }
    renderer.render(scene, camera);
  };
  const resize = () => {
    const w = stage.clientWidth, h = stage.clientHeight;
    if (!w || !h) return;
    width = Math.min(w * 0.74, h * 1.59, 460);
    renderer.setSize(w, h);
    camera.aspect = w / h;
    camera.position.z = h / (2 * Math.tan(camera.fov * Math.PI / 360));
    camera.updateProjectionMatrix();
    draw();
  };
  const tick = (now: number) => {
    const dt = last ? Math.min(0.048, (now - last) / 1000) : 1 / 60;
    last = now;
    current += (target - current) * (1 - Math.exp(-19 * dt));
    if (Math.abs(target - current) < 0.002) current = target;
    draw();
    frame = current === target ? 0 : requestAnimationFrame(tick);
  };
  function show(n: number, immediate = false) {
    cancelAnimationFrame(frame);
    last = 0;
    target = n;
    const i = wrap(n, slides.length);
    const slide = slides[i];
    read.href = slide.href;
    name.textContent = slide.title;
    summary.textContent = slide.summary;
    summary.hidden = !slide.summary;
    position.textContent = (i + 1) + " / " + slides.length;
    signal.replaceChildren();
    if (slide.signal) signal.append(slide.signal.cloneNode(true));
    if (immediate || reduce.matches) {
      current = n;
      draw();
    } else frame = requestAnimationFrame(tick);
  }
  const motionChanged = () => show(target, true);
  const resizeObserver = new ResizeObserver(resize);
  // A page restored from the back/forward cache must not revive a modal
  // over its links. Drop the top layer while the old document is active.
  const leave = () => dialog.close();
  window.addEventListener("pagehide", leave, { once: true });
  dialog.addEventListener("close", () => {
    window.removeEventListener("pagehide", leave);
    cancelAnimationFrame(frame);
    resizeObserver.disconnect();
    reduce.removeEventListener("change", motionChanged);
    scene.clear();
    cards.clear();
    dialog.remove();
    if (trigger.isConnected) trigger.focus({ preventScroll: true });
  }, { once: true });
  close.addEventListener("click", () => dialog.close());
  dialog.addEventListener("click", (event) => {
    if (event.target !== dialog) return;
    const box = dialog.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) dialog.close();
  });
  prev.addEventListener("click", (e) => show(target - 1, !e.detail));
  next.addEventListener("click", (e) => show(target + 1, !e.detail));
  dialog.addEventListener("keydown", (event) => {
    if (event.altKey || event.metaKey || event.ctrlKey) return;
    const n = { ArrowLeft: target - 1, ArrowRight: target + 1, Home: 0, End: slides.length - 1 }[event.key];
    if (typeof n !== "number") return;
    event.preventDefault();
    show(n, true);
  });
  stage.addEventListener("pointerdown", (event) => {
    if (event.button !== 0 || !event.isPrimary) return;
    cancelAnimationFrame(frame);
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY, start: current };
    stage.setPointerCapture(event.pointerId);
  });
  stage.addEventListener("pointermove", (event) => {
    if (drag?.id !== event.pointerId || single || reduce.matches || !width) return;
    current = drag.start - Math.max(-1, Math.min(1, (event.clientX - drag.x) / width));
    draw();
  });
  const release = (event: PointerEvent) => {
    if (drag?.id !== event.pointerId) return;
    const dx = event.clientX - drag.x, dy = event.clientY - drag.y;
    drag = undefined;
    if (event.type === "pointerup" && Math.abs(dx) <= 6 && Math.abs(dy) <= 6) {
      const box = stage.getBoundingClientRect();
      const offset = event.clientX - box.left - box.width / 2;
      if (Math.abs(offset) <= width / 2 || reduce.matches || single) {
        read.click();
        return;
      }
      show(target + Math.sign(offset));
      return;
    }
    const moved = event.type === "pointerup" && !single && Math.abs(dx) > Math.abs(dy) && Math.abs(dx) > 28;
    show(target - (moved ? Math.sign(dx) : 0));
  };
  stage.addEventListener("pointerup", release);
  stage.addEventListener("pointercancel", release);
  stage.addEventListener("lostpointercapture", release);
  dialog.showModal();
  resize();
  show(0, true);
  resizeObserver.observe(stage);
  reduce.addEventListener("change", motionChanged);
}
