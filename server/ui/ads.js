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
  }, { rootMargin: "0px" });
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

// Google's certified CMP decides which message applies. Expose its own
// withdrawal action only after TCF confirms that the visitor is in scope.
// https://developers.google.com/funding-choices/fc-api-docs
function connectConsentSettings() {
  const item = document.querySelector("[data-consent-link]");
  const button = item?.querySelector("button");
  if (!button) return;
  const fc = (window.googlefc ||= {});
  (fc.callbackQueue ||= []).push({
    CONSENT_API_READY: () => {
      if (typeof window.__tcfapi !== "function") return;
      window.__tcfapi("addEventListener", 0, (tc, ok) => {
        item.hidden = !(ok && tc?.gdprApplies === true &&
          typeof window.googlefc?.showRevocationMessage === "function");
      });
    },
  });
  button.addEventListener("click", () => {
    if (!item.hidden) window.googlefc?.showRevocationMessage?.();
  });
}

// The server marks qualifying pages. Keep the verification meta tag on
// every page, even when this particular visit must not contact the ad host.
const adsClient = root.dataset.ads;
const liveHost = location.protocol === "https:" && !location.port &&
  (location.hostname === "catchmeme.com" || location.hostname === "www.catchmeme.com");

function adContextAllowed() {
  if (!adsClient || !liveHost || root.dataset.plan !== "free" || window.top !== window.self) return false;
  if (location.search || (location.hash && !/^#(?:guide-part-\d+|guide-references|item-\d+|weekly-sources|work-(?:question|intro|memes)|meme-[a-z-]+)$/.test(location.hash))) return false;
  if (document.referrer) {
    try {
      const ref = new URL(document.referrer);
      if (ref.search || ref.hash || ref.pathname.startsWith("/quiz/r/")) return false;
    } catch { return false; }
  }
  return true;
}
currentUser().then(() => {
  const skip = () => {
    for (const slot of document.querySelectorAll("main .ad-slot")) slot.remove();
  };
  if (!adContextAllowed()) return skip();
  const startAds = () => {
    if (!adContextAllowed()) return skip();
    if (document.visibilityState !== "visible") {
      document.addEventListener("visibilitychange", startAds, { once: true });
      return;
    }
    if (document.getElementById("adsense")) return;
    connectConsentSettings();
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
