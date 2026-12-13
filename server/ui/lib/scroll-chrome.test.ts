import { describe, expect, it, vi } from "vitest";
import { attachScrollChrome, reduceScrollChrome, type ScrollListenerTarget } from "@/server/ui/lib/scroll-chrome";

function fakeWindow(initial = 0) {
  let y = initial;
  const listeners = { scroll: new Set<() => void>(), resize: new Set<() => void>() };
  const target: ScrollListenerTarget = {
    get scrollY() {
      return y;
    },
    addEventListener(type, listener) {
      listeners[type].add(listener);
    },
    removeEventListener(type, listener) {
      listeners[type].delete(listener);
    },
  };
  return {
    target,
    scrollTo(next: number) {
      y = next;
      for (const listener of listeners.scroll) listener();
    },
    listenerCount: () => listeners.scroll.size + listeners.resize.size,
  };
}

describe("scroll chrome", () => {
  it("can reveal navigation with a slow reverse drag and after scrolling stops", () => {
    vi.useFakeTimers();
    const phone = fakeWindow();
    const root = { dataset: {} as { chrome?: string } };
    const detach = attachScrollChrome(phone.target, root);
    try {
      phone.scrollTo(750);
      expect(root.dataset.chrome).toBe("hidden");
      for (const y of [747, 744, 741, 738]) phone.scrollTo(y);
      expect(root.dataset.chrome).toBe("shown");
      phone.scrollTo(1000);
      expect(root.dataset.chrome).toBe("hidden");
      vi.advanceTimersByTime(1600);
      expect(root.dataset.chrome).toBe("shown");
    } finally {
      detach();
      vi.useRealTimers();
    }
  });

  it("hides on the way down and shows on the way up or at the top", () => {
    expect(reduceScrollChrome(0, "shown", 40)).toBe("hidden");
    expect(reduceScrollChrome(40, "hidden", 20)).toBe("shown");
    expect(reduceScrollChrome(20, "shown", 24)).toBe("shown");
    expect(reduceScrollChrome(80, "hidden", 0)).toBe("shown");
  });

  it("writes the visibility the header and bottom nav read", () => {
    const windowLike = fakeWindow(0);
    const root = { dataset: {} as { chrome?: string } };
    const stop = attachScrollChrome(windowLike.target, root, () => true);

    expect(root.dataset.chrome).toBe("shown");
    windowLike.scrollTo(80);
    expect(root.dataset.chrome).toBe("hidden");
    windowLike.scrollTo(40);
    expect(root.dataset.chrome).toBe("shown");

    stop();
    windowLike.scrollTo(200);
    expect(root.dataset.chrome).toBe("shown");
    expect(windowLike.listenerCount()).toBe(0);
  });

  it("keeps chrome shown when the viewport is not a phone", () => {
    const windowLike = fakeWindow(0);
    const root = { dataset: {} as { chrome?: string } };
    attachScrollChrome(windowLike.target, root, () => false);
    windowLike.scrollTo(200);
    expect(root.dataset.chrome).toBe("shown");
  });
});
