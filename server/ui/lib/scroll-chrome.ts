export type ChromeVisibility = "shown" | "hidden";

export type ScrollListenerTarget = {
  scrollY: number;
  addEventListener(
    type: "scroll" | "resize",
    listener: () => void,
    options?: { passive?: boolean },
  ): void;
  removeEventListener(type: "scroll" | "resize", listener: () => void): void;
};

export type ChromeRoot = {
  dataset: { chrome?: string };
};

const TOP_ALWAYS_SHOWN = 8;
const DELTA = 6;

/**
 * Downward window scroll hides the header and bottom nav. Upward scroll, or
 * sitting at the top, shows them. Sub-threshold noise keeps the last state.
 */
export function reduceScrollChrome(
  previousY: number,
  previous: ChromeVisibility,
  nextY: number,
): ChromeVisibility {
  if (nextY <= TOP_ALWAYS_SHOWN) return "shown";
  const delta = nextY - previousY;
  if (delta > DELTA) return "hidden";
  if (delta < -DELTA) return "shown";
  return previous;
}

export function attachScrollChrome(
  target: ScrollListenerTarget,
  root: ChromeRoot,
  enabled: () => boolean = () => true,
): () => void {
  let y = target.scrollY;
  let visibility: ChromeVisibility = "shown";
  let settled: ReturnType<typeof setTimeout> | undefined;

  const publish = (next: ChromeVisibility) => {
    visibility = next;
    root.dataset.chrome = next;
    if (typeof document === "undefined") return;
    const inert = next === "hidden";
    for (const element of document.querySelectorAll("[data-site-header], [data-site-bottom-nav]")) {
      element.toggleAttribute("inert", inert);
    }
  };

  const show = () => {
    clearTimeout(settled);
    y = target.scrollY;
    publish("shown");
  };
  const apply = () => {
    if (!enabled()) return;
    const next = reduceScrollChrome(y, visibility, target.scrollY);
    // Measure from the furthest position in the current direction. Otherwise
    // a slow upward swipe never crosses DELTA and both bars remain inert.
    y = next === "hidden" ? Math.max(y, target.scrollY) : Math.min(y, target.scrollY);
    if (next !== visibility) {
      y = target.scrollY;
      publish(next);
    }
    clearTimeout(settled);
    if (next === "hidden") settled = setTimeout(show, 1100);
  };

  target.addEventListener("scroll", apply, { passive: true });
  target.addEventListener("resize", show);
  if (typeof window !== "undefined") window.addEventListener("pageshow", show);
  show();

  return () => {
    target.removeEventListener("scroll", apply);
    target.removeEventListener("resize", show);
    if (typeof window !== "undefined") window.removeEventListener("pageshow", show);
    clearTimeout(settled);
  };
}
