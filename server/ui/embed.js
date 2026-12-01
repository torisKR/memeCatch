// components/meme-embed.tsx and components/related-video-list.tsx: what the
// players of the meme page do. Every YouTube video, the original scene too,
// is a still until it is pressed. A social post is checked with Next's /api/oembed before its
// player is trusted (the TikTok and Instagram players the server already
// put in stay unless the check fails). The related videos past the first
// four are links until their region is opened.
{
  const ERROR = "콘텐츠를 불러오지 못했습니다.";
  const TIKTOK_UNAVAILABLE = "이 TikTok 콘텐츠를 현재 재생할 수 없습니다.";

  // isTrustedEmbedUrl.
  const trusted = (provider, raw) => {
    try {
      const url = new URL(raw);
      if (url.protocol !== "https:") return false;
      if (provider === "tiktok") return url.hostname === "www.tiktok.com" && url.pathname.startsWith("/player/v1/");
      if (provider === "instagram") return url.hostname === "www.instagram.com" && url.pathname.endsWith("/embed/captioned/");
      if (provider === "threads") return false;
      return url.hostname === "www.facebook.com" && url.pathname.startsWith("/plugins/");
    } catch {
      return false;
    }
  };

  const playerOf = (box, embed) => {
    const frame = document.createElement("iframe");
    if (embed.embedUrl) frame.src = embed.embedUrl;
    if (embed.embedHtml) {
      frame.srcdoc = `<!doctype html><html><head><meta name="referrer" content="strict-origin-when-cross-origin"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body{margin:0;background:transparent}body{display:flex;justify-content:center}</style></head><body>${embed.embedHtml}</body></html>`;
    }
    frame.title = box.dataset.socialTitle;
    frame.setAttribute("sandbox", box.dataset.socialSandbox);
    frame.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    frame.allowFullscreen = true;
    frame.loading = "lazy";
    frame.referrerPolicy = "strict-origin-when-cross-origin";
    frame.className = `${box.dataset.socialFrame} block rounded-2xl border border-border bg-white shadow-sm`;
    return frame;
  };

  // An edition's page gives its own copy (components/meme-embed.tsx PLAYER_COPY):
  // its error replaces the check's message, as the component does outside Korean.
  const copyOf = (box) => (box.dataset.socialCopy ? JSON.parse(box.dataset.socialCopy) : null);

  const showError = (box, message) => {
    const panel = document.createElement("div");
    panel.className = "mx-auto flex min-h-32 w-full max-w-[540px] flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-surface-2 p-5 text-center";
    const text = document.createElement("p");
    text.setAttribute("role", "alert");
    text.className = "text-sm text-muted";
    text.textContent = message;
    panel.append(text);
    if (box.dataset.social !== "tiktok") {
      const link = document.createElement("a");
      link.href = box.dataset.socialUrl;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      link.className = "inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-4 text-sm font-bold transition-colors hover:border-accent hover:text-accent";
      link.append(`${copyOf(box)?.open ?? `${box.dataset.socialName}에서 보기`} `);
      const arrow = document.createElement("span");
      arrow.setAttribute("aria-hidden", "true");
      arrow.textContent = "↗";
      link.append(arrow);
      panel.append(link);
    }
    box.lastElementChild.replaceWith(panel);
  };

  const check = async (box) => {
    const provider = box.dataset.social;
    try {
      const response = await fetch(`/api/oembed?url=${encodeURIComponent(box.dataset.socialUrl)}`);
      const data = await response.json();
      if (!response.ok || !("embedUrl" in data)) throw new Error("error" in data ? data.error : undefined);
      const ok = provider === "threads"
        ? typeof data.embedHtml === "string" && data.embedHtml.length > 0
        : typeof data.embedUrl === "string" && trusted(provider, data.embedUrl);
      if (data.provider !== provider || !ok) throw new Error("안전한 임베드 주소를 확인하지 못했습니다.");
      if (box.dataset.unavailable) return;
      const current = box.lastElementChild;
      if (current.localName !== "iframe" || current.src !== (data.embedUrl ?? "")) current.replaceWith(playerOf(box, data));
    } catch (error) {
      // A player the link named stays: the component draws it before the error.
      if (box.lastElementChild.localName === "iframe") return;
      const copy = copyOf(box);
      showError(box, copy ? copy.error : error instanceof Error && error.message ? error.message : ERROR);
    }
  };

  const watch = (box) => {
    // A TikTok player says when its video cannot be played; reload it once
    // the listener is there, as the component does after hydration.
    if (box.dataset.social === "tiktok") {
      const frame = box.querySelector("iframe");
      addEventListener("message", (event) => {
        const player = box.querySelector("iframe");
        if (event.origin !== "https://www.tiktok.com" || !player || event.source !== player.contentWindow) return;
        const message = event.data;
        if (!message || typeof message !== "object" || message["x-tiktok-player"] !== true || message.type !== "onPlayerError") return;
        if (message.value?.errorCode === 1001 && message.value?.errorType === "INVALID_VIDEO") {
          box.dataset.unavailable = "true";
          showError(box, copyOf(box)?.unavailable ?? TIKTOK_UNAVAILABLE);
        }
      });
      if (frame?.src) {
        const src = frame.src;
        frame.src = "about:blank";
        frame.src = src;
      }
    }
    // With a player already in place the check runs at once; otherwise
    // when the box comes within 200px of the viewport.
    if (box.querySelector("iframe") || typeof IntersectionObserver === "undefined") {
      check(box);
      return;
    }
    const observer = new IntersectionObserver((entries) => {
      if (!entries[0]?.isIntersecting) return;
      observer.disconnect();
      check(box);
    }, { rootMargin: "200px" });
    observer.observe(box);
  };

  for (const box of document.querySelectorAll("[data-social]")) watch(box);

  // A YouTube still (`data-youtube`) becomes its player when pressed. YouTube
  // picks the quality from the size of its player, so the player is laid out
  // at 1280×720 (720×1280 for a Short) and scaled down to the still's box, as
  // the card players are (DESIGN.md §20): HD in a 375px column too.
  const YOUTUBE = "https://www.youtube-nocookie.com";
  const players = new Set();
  document.addEventListener("click", (event) => {
    const still = event.target instanceof Element ? event.target.closest("[data-youtube]") : null;
    if (!still) return;
    const box = still.parentElement;
    const [width, height] = still.hasAttribute("data-youtube-short") ? [720, 1280] : [1280, 720];
    const frame = document.createElement("iframe");
    frame.src = `${YOUTUBE}/embed/${still.dataset.youtube}?rel=0&autoplay=1&playsinline=1&enablejsapi=1&origin=${encodeURIComponent(location.origin)}`;
    frame.title = still.dataset.youtubeTitle;
    frame.width = width;
    frame.height = height;
    frame.setAttribute("sandbox", "allow-scripts allow-same-origin allow-popups allow-presentation");
    frame.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    frame.allowFullscreen = true;
    frame.className = "absolute left-1/2 top-1/2 max-w-none border-0";
    frame.style.transform = "translate(-50%, -50%) scale(var(--player-scale, 1))";
    const fit = () => {
      if (box.clientWidth && box.clientHeight) box.style.setProperty("--player-scale", String(Math.min(box.clientWidth / width, box.clientHeight / height)));
    };
    fit();
    new ResizeObserver(fit).observe(box);
    // Asked to report itself, the player says which quality it chose.
    frame.addEventListener("load", () => {
      frame.contentWindow?.postMessage('{"event":"listening","id":1,"channel":"widget"}', YOUTUBE);
    }, { once: true });
    still.replaceWith(frame);
    players.add(frame);
    frame.focus();
    if (still.dataset.playShortId) track("meme_video_play", { short_id: still.dataset.playShortId }, "ga");
  });
  window.addEventListener("message", (event) => {
    if (event.origin !== YOUTUBE || typeof event.data !== "string") return;
    const frame = [...players].find((player) => player.contentWindow === event.source);
    if (!frame) return;
    let message;
    try {
      message = JSON.parse(event.data);
    } catch {
      return;
    }
    const quality = message?.info?.playbackQuality;
    if (message?.event === "infoDelivery" && typeof quality === "string" && quality !== "unknown") frame.parentElement.dataset.quality = quality;
  });

  // Some videos have no maxresdefault still: YouTube answers with an error or
  // a 120×90 grey picture. The still every video has replaces it.
  const checkStill = (image) => {
    const fallback = image.dataset.stillFallback;
    if (!fallback || image.naturalWidth > 120 || image.src === fallback) return;
    image.removeAttribute("srcset");
    image.src = fallback;
  };
  const onStill = (event) => {
    if (event.target instanceof HTMLImageElement && event.target.dataset.stillFallback) checkStill(event.target);
  };
  document.addEventListener("load", onStill, true);
  document.addEventListener("error", onStill, true);
  for (const image of document.querySelectorAll("img[data-still-fallback]")) {
    if (image.complete) checkStill(image);
  }

  // RelatedVideoList: opening the region plays four more, then four at a time.
  const BATCH = 4;
  for (const details of document.querySelectorAll("details[data-related-extra]")) {
    const region = details.querySelector("#related-videos-extra");
    const embeds = [...details.querySelector("template[data-related-embeds]").content.children];
    const links = [...region.querySelectorAll("[data-related-index]")];
    let mounted = 0;
    const more = document.createElement("button");
    more.type = "button";
    more.setAttribute("aria-controls", "related-videos-extra");
    more.className = "min-h-11 rounded-lg border border-accent/40 bg-surface px-4 py-3 text-sm font-bold text-accent-text hover:border-accent";
    const render = () => {
      region.replaceChildren();
      for (const embed of embeds.slice(0, mounted)) {
        const node = embed.firstElementChild.cloneNode(true);
        region.append(node);
        for (const box of node.querySelectorAll("[data-social]")) watch(box);
      }
      for (const link of links) {
        if (Number(link.dataset.relatedIndex) >= mounted) region.append(link);
      }
      const next = Math.min(BATCH, embeds.length - mounted);
      if (details.open && next > 0) {
        more.textContent = `관련 영상 ${next}개 더 재생하기`;
        region.append(more);
      }
    };
    more.addEventListener("click", () => {
      mounted = Math.min(mounted + BATCH, embeds.length);
      render();
    });
    details.addEventListener("toggle", () => {
      mounted = details.open ? BATCH : 0;
      render();
    });
  }
}
