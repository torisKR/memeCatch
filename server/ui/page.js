// What the pages themselves do, as opposed to the frame around them. Each
// block names the React component whose browser behaviour it replaces.
const COPIED_MS = 2000;

function observeAdSlots() {
  const slots = [...document.querySelectorAll("main .ad-slot > ins.adsbygoogle")];
  if (!slots.length || !("IntersectionObserver" in window)) return;
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting || document.visibilityState !== "visible") continue;
      const ins = entry.target;
      const slot = ins.parentElement;
      observer.unobserve(ins);
      ins.dataset.adRequested = "";
      const status = new MutationObserver(() => {
        // Keep the reserved height for a slot already in or above the viewport.
        // Removing it there would move content the reader can see.
        if (ins.dataset.adStatus === "unfilled" && slot.getBoundingClientRect().top >= window.innerHeight) {
          slot.dataset.adCollapsed = "";
        }
        if (ins.dataset.adStatus === "filled") delete slot.dataset.adCollapsed;
      });
      status.observe(ins, { attributes: true, attributeFilter: ["data-ad-status"] });
      (window.adsbygoogle ||= []).push({});
    }
  }, { rootMargin: "200px 0px" });
  for (const ins of slots) observer.observe(ins);
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState !== "visible") return;
    for (const ins of slots) {
      if (ins.dataset.adRequested !== undefined) continue;
      observer.unobserve(ins);
      observer.observe(ins);
    }
  });
}

// The document marks eligible pages. Staging and development never fetch ads.
const adsClient = root.dataset.ads;
const liveHost = location.protocol === "https:" && !location.port
  && (location.hostname === "catchmeme.com" || location.hostname === "www.catchmeme.com");
// Wait for this account before loading ads. A stale hint must not decide
// the first page after login. On lookup failure, keep the ad-free hint.
currentUser().then(() => {
  const plus = root.dataset.plan === "plus" ||
    (!root.dataset.plan && /(?:^|;\s*)mc_plus=1(?:;|$)/.test(document.cookie));
  if (plus) {
    for (const slot of document.querySelectorAll("main .ad-slot")) slot.remove();
    return;
  }
  if (!adsClient || !liveHost) return;
  const startAds = () => {
    const loader = document.createElement("script");
    loader.id = "adsense";
    loader.async = true;
    loader.crossOrigin = "anonymous";
    loader.src = `https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=${encodeURIComponent(adsClient)}`;
    loader.addEventListener("load", observeAdSlots, { once: true });
    document.head.append(loader);
  };
  if (document.readyState === "complete") startAds();
  else window.addEventListener("load", startAds, { once: true });
});

// `/plus?paid=1`: back from Groble's payment window before its webhook
// (pages/plus.rs). Once the account has Plus the page is drawn again; the
// page's own button stays for a browser where this gives up.
if (document.querySelector("[data-plus-waiting]")) {
  const PLUS_CHECK_MS = 3000;
  const PLUS_CHECKS = 40;
  let checks = 0;
  const checkPlus = async () => {
    const answer = await fetch("/api/plus/status", { cache: "no-store" })
      .then((response) => (response.ok ? response.json() : null))
      .catch(() => null);
    if (answer?.plus) location.replace("/plus?paid=1");
    else if ((checks += 1) < PLUS_CHECKS) setTimeout(checkPlus, PLUS_CHECK_MS);
    else {
      // Given up: say so, and show the way back for who did not pay.
      document.querySelector("[data-plus-checking]").hidden = true;
      for (const late of document.querySelectorAll("[data-plus-late]")) late.hidden = false;
    }
  };
  setTimeout(checkPlus, PLUS_CHECK_MS);
}

// The meme whose card panel led to `/plus` (`data-plus-from`, in a panel
// that is mounted later) is where the page sends a new member back to.
const PLUS_FROM_KEY = "memecatch:plus-from";
document.addEventListener("click", (event) => {
  if (event.target instanceof Element && event.target.closest("[data-plus-from]")) kept.put(PLUS_FROM_KEY, location.pathname);
});
const plusBack = document.querySelector("[data-plus-back]");
const plusFrom = plusBack ? kept.get(PLUS_FROM_KEY) : null;
if (plusFrom && /^\/memes\/[^/?#\\]+$/.test(plusFrom)) {
  plusBack.href = plusFrom;
  plusBack.textContent = "보던 밈으로 돌아가 저장하기";
  plusBack.addEventListener("click", () => storage.remove("localStorage", PLUS_FROM_KEY));
}

// `/plus`: the highlight of the compare switch squashes only once the switch
// has been used, so nothing moves while the page is drawn (ui/globals.css).
document.querySelector("[data-plus-compare]")?.addEventListener(
  "change",
  (event) => {
    event.currentTarget.dataset.plusCompare = "used";
  },
  { once: true },
);

// app/(default)/memes/[key]/view-tracker.tsx.
const viewedMemeId = main?.dataset.memeId;
if (viewedMemeId) {
  track("meme_view", { meme_id: viewedMemeId });
  fetch("/api/memes/view", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ memeId: viewedMemeId }),
    keepalive: true,
  }).catch(() => {});
  try {
    const recent = JSON.parse(storage.get("localStorage", "mc_recent_memes") || "[]");
    storage.set("localStorage", "mc_recent_memes", JSON.stringify(
      [viewedMemeId, ...recent.filter((id) => id !== viewedMemeId)].slice(0, 6),
    ));
  } catch {
    /* a damaged list is replaced next time */
  }
}

const flash = (element, attribute) => {
  element.setAttribute(attribute, "");
  setTimeout(() => element.removeAttribute(attribute), COPIED_MS);
};

document.addEventListener("click", async (event) => {
  const target = event.target instanceof Element ? event.target : null;

  // components/copy-text-button.tsx.
  const copy = target?.closest("[data-copy]");
  if (copy) {
    event.preventDefault();
    try {
      await navigator.clipboard.writeText(copy.dataset.copy);
      const feedback = copy.closest(".reply-exchange")?.querySelector("[data-reply-status]");
      if (feedback) {
        feedback.classList.add("sr-only");
        feedback.textContent = "답장을 복사했어요.";
      }
      track("copy", { meme_id: viewedMemeId, method: "clipboard" });
      navigator.vibrate?.(15);
      flash(copy, "data-copied");
    } catch {
      const feedback = copy.closest(".reply-exchange")?.querySelector("[data-reply-status]");
      if (feedback) {
        feedback.classList.remove("sr-only");
        feedback.textContent = "복사할 수 없어요. 문장을 직접 선택해 주세요.";
      }
    }
    return;
  }

  // components/share-button.tsx.
  const share = target?.closest("[data-share]");
  if (share) {
    const path = share.dataset.share;
    const method = navigator.share ? "native" : "link";
    const url = `${location.origin}${path}?utm_source=share&utm_medium=${method}`;
    track("share_click", { method, to: path });
    try {
      if (navigator.share) {
        await navigator.share({ title: `${share.dataset.shareTitle} — ${share.dataset.shareSite ?? "밈캐치"}`, url });
        return;
      }
      await navigator.clipboard.writeText(url);
      const status = share.nextElementSibling;
      if (status) status.textContent = share.dataset.shareCopied ?? "링크가 복사되었어요.";
      setTimeout(() => status && (status.textContent = ""), COPIED_MS);
    } catch {
      /* the share sheet was closed */
    }
    return;
  }

  // components/context-nav.tsx: the previous or next meme of a collection.
  const step = target?.closest("[data-context-nav]");
  if (step) track("context_nav", { dir: step.dataset.contextNav, ctx: step.dataset.context });

  // components/tracked-block.tsx: a link followed inside a tracked block.
  const link = target?.closest("a");
  const block = link?.closest("[data-track]");
  if (block) {
    // The block's own parameters, then where the link goes.
    const { trackShortId, trackFrom, trackPlatform } = block.dataset;
    track(block.dataset.track, {
      short_id: trackShortId,
      ...(trackFrom === undefined ? {} : { from: trackFrom }),
      ...(trackPlatform === undefined ? {} : { platform: trackPlatform }),
      to: link.getAttribute("href") ?? "",
    });
  }
});
