// A failed video still falls back to approved editorial art when available,
// then the poster. The official TikTok/Instagram player opens in a dialog.
// A YouTube card plays its video, muted, for a mouse that stays (DESIGN.md §20).
{
  const recoverArt = (image) => {
    const card = image.closest("[data-card]");
    const alternate = card?.querySelector("template[data-card-alt-image]");
    if (alternate) {
      const replacement = alternate.content.cloneNode(true);
      alternate.remove();
      image.replaceWith(replacement);
      return;
    }
    const fallback = card?.querySelector("template[data-card-fallback]");
    if (!fallback) return;
    const [poster, bubble] = fallback.content.cloneNode(true).children;
    image.replaceWith(poster);
    const face = card.querySelector(".meme-card-face");
    face.classList.add("meme-card-fallback");
    face.prepend(bubble);
    fallback.remove();
    card.dispatchEvent(new Event("meme-card:art-unavailable", { bubbles: true }));
  };
  // Delegated, so that cards a list adds later (the explore grid) behave too.
  const ART = "[data-card] img[data-meme-card-art]";
  // YouTube sometimes decodes a tiny placeholder as a successful image
  // for a missing hqdefault still. Keep real thumbnails and other hosts.
  const missingStill = (image) => image.naturalWidth === 120 && image.naturalHeight === 90
    && /^https:\/\/i\.ytimg\.com\/vi\/[\w-]{11}\/hqdefault\.jpg$/.test(image.src);
  for (const image of document.querySelectorAll(ART)) {
    if (image.complete && (!image.naturalWidth || missingStill(image))) recoverArt(image);
  }
  document.addEventListener("load", (event) => {
    const image = event.target;
    if (!(image instanceof HTMLImageElement) || !missingStill(image)) return;
    if (image.matches(ART)) recoverArt(image);
    else if (image.matches(".deck-image")) image.remove();
  }, true);
  document.addEventListener("error", (event) => {
    if (event.target instanceof HTMLImageElement && event.target.matches(ART)) recoverArt(event.target);
  }, true);

  let previews = 0;
  const openPreview = (button) => {
    const dialog = button.nextElementSibling;
    const template = dialog.nextElementSibling;
    const content = template.content.firstElementChild.cloneNode(true);
    const unavailable = template.content.lastElementChild;
    const heading = content.querySelector("[data-card-dialog-title]");
    heading.id = `card-preview-${(previews += 1)}`;
    dialog.setAttribute("aria-labelledby", heading.id);
    dialog.replaceChildren(content);
    const player = content.querySelector("iframe");
    let onMessage = null;
    if (template.hasAttribute("data-tiktok")) {
      // Listen before the player loads, so its first error is not missed.
      onMessage = (event) => {
        if (event.origin !== "https://www.tiktok.com" || event.source !== player.contentWindow) return;
        const data = event.data;
        if (!data || typeof data !== "object" || Array.isArray(data)) return;
        const value = data.value;
        if (data["x-tiktok-player"] !== true || data.type !== "onPlayerError" || !value || typeof value !== "object" || Array.isArray(value)) return;
        if (value.errorCode === 1001 && value.errorType === "INVALID_VIDEO") {
          player.replaceWith(unavailable.cloneNode(true));
          window.removeEventListener("message", onMessage);
        }
      };
      window.addEventListener("message", onMessage);
      player.src = template.dataset.embed;
    }
    content.querySelector("[data-card-dialog-close]").addEventListener("click", () => dialog.close());
    dialog.addEventListener("close", () => {
      if (onMessage) window.removeEventListener("message", onMessage);
      dialog.replaceChildren();
      dialog.removeAttribute("aria-labelledby");
    }, { once: true });
    if (typeof dialog.showModal === "function") dialog.showModal();
    else dialog.setAttribute("open", "");
  };
  document.addEventListener("click", (event) => {
    const button = event.target instanceof Element && event.target.closest("[data-card-preview]");
    if (button) openPreview(button);
  });

  // The one hover player of the page, for any card whose still names its
  // YouTube video (`data-youtube-id`). Nothing is asked of YouTube before a
  // mouse has stayed on a card; a touch, a keyboard focus or a request for
  // less motion never starts one. YouTube picks the quality from the size of
  // its player, so the player is laid out at 1280×720 (720×1280 for a Short)
  // and only scaled down to the card, which keeps 720p or better on a small card.
  const HOVER_DELAY = 450;
  const YOUTUBE = "https://www.youtube-nocookie.com";
  const hoverPlayback = matchMedia("(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)");
  let hoveredCard = null;
  let hoverTimer = 0;
  let hoverPlayer = null;

  const stopHover = () => {
    clearTimeout(hoverTimer);
    hoveredCard = null;
    hoverPlayer?.stop();
    hoverPlayer = null;
  };

  const startPlayer = (art, id, isShort) => {
    const [width, height] = isShort ? [720, 1280] : [1280, 720];
    const root = document.createElement("div");
    root.className = "meme-card-player";
    root.setAttribute("aria-hidden", "true");
    const frame = document.createElement("iframe");
    frame.title = "음소거 영상 미리보기";
    frame.tabIndex = -1;
    frame.width = width;
    frame.height = height;
    frame.setAttribute("sandbox", "allow-scripts allow-same-origin allow-presentation");
    frame.allow = "autoplay; encrypted-media";
    frame.src = `${YOUTUBE}/embed/${id}?autoplay=1&mute=1&playsinline=1&controls=0&disablekb=1&rel=0&enablejsapi=1&origin=${encodeURIComponent(location.origin)}`;
    root.append(frame);
    const fit = new ResizeObserver(() => {
      if (root.clientWidth && root.clientHeight) root.style.setProperty("--player-scale", String(Math.min(root.clientWidth / width, root.clientHeight / height)));
    });
    const player = {
      frame,
      stop() {
        fit.disconnect();
        root.remove();
      },
    };
    // Shown once the player has loaded, not while it is still blank.
    frame.addEventListener("load", () => {
      root.dataset.ready = "";
      frame.contentWindow?.postMessage('{"event":"listening","id":1,"channel":"widget"}', YOUTUBE);
    }, { once: true });
    art.append(root);
    fit.observe(root);
    return player;
  };

  // What the player says about itself: a video that cannot play here goes
  // back to its still, and the quality it chose is kept on the player.
  window.addEventListener("message", (event) => {
    if (event.origin !== YOUTUBE || !hoverPlayer || event.source !== hoverPlayer.frame.contentWindow || typeof event.data !== "string") return;
    let message;
    try {
      message = JSON.parse(event.data);
    } catch {
      return;
    }
    if (message?.event === "onError") stopHover();
    const quality = message?.info?.playbackQuality;
    if (message?.event === "infoDelivery" && typeof quality === "string") hoverPlayer.frame.parentElement.dataset.quality = quality;
  });

  const cardOf = (event) => (event.target instanceof Element ? event.target.closest("[data-meme-card]") : null);
  document.addEventListener("pointerover", (event) => {
    if (event.pointerType !== "mouse" || !hoverPlayback.matches) return;
    const card = cardOf(event);
    if (!card || card === hoveredCard || (event.relatedTarget instanceof Node && card.contains(event.relatedTarget))) return;
    stopHover();
    hoveredCard = card;
    hoverTimer = setTimeout(() => {
      if (document.hidden || !card.isConnected || !card.matches(":hover")) return;
      const art = card.querySelector(".meme-card-art");
      const still = art?.querySelector("img[data-meme-card-art='video'][data-youtube-id]");
      const id = still?.dataset.youtubeId ?? "";
      if (!/^[A-Za-z0-9_-]{11}$/.test(id)) return;
      const rect = art.getBoundingClientRect();
      if (Math.min(innerHeight, rect.bottom) - Math.max(0, rect.top) <= rect.height / 2) return;
      hoverPlayer = startPlayer(art, id, still.hasAttribute("data-youtube-short"));
    }, HOVER_DELAY);
  });
  document.addEventListener("pointerout", (event) => {
    if (hoveredCard && cardOf(event) === hoveredCard
      && !(event.relatedTarget instanceof Node && hoveredCard.contains(event.relatedTarget))) stopHover();
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") stopHover();
  });
  // A list that replaces its cards says so, as the explore grid does.
  document.addEventListener("meme-card:stop-preview", stopHover);
  document.addEventListener("visibilitychange", stopHover);
  addEventListener("blur", stopHover);
  addEventListener("pagehide", stopHover);
  hoverPlayback.addEventListener("change", stopHover);
}
