// A real list is always the first view. Load the optional deck renderer only
// on demand. Delegation keeps fragment updates from the search and browse pages working.
{
  const url = document.body.dataset.deckModule;
  if (url && typeof window.HTMLDialogElement?.prototype.showModal === "function" && typeof ResizeObserver === "function") {
    root.dataset.decks = "";
    document.addEventListener("click", async (event) => {
      const trigger = event.target instanceof Element && event.target.closest("[data-deck-open]");
      if (!trigger || trigger.hasAttribute("aria-busy")) return;
      trigger.setAttribute("aria-busy", "true");
      try {
        const { openDeck } = await import(url);
        if (trigger.isConnected && !document.querySelector("dialog[open]")) openDeck(trigger);
      } catch {
        // Offline or an old cached page. Its list is still usable.
        const first = trigger.closest("section, main")?.querySelector("a[data-meme-card], a[data-dictionary-entry], a[data-directory-entry]");
        first?.focus();
        delete root.dataset.decks;
      } finally {
        trigger.removeAttribute("aria-busy");
      }
    });
  }
}

// Build the article index from headings that actually exist on this page.
// Nothing is printed for a missing scene, short entry or unreviewed section.
{
  const intro = document.querySelector([
    "main[data-meme-id] > article > .answer-card-in",
    "main > article[lang] > header + nav",
    '#content[data-section="guides"] article > .page-lede',
    '#content[data-section="weekly"] main > .page-lede',
  ].join(","));
  const weekly = intro?.closest('[data-section="weekly"]');
  const headings = Array.from(intro?.parentElement.querySelectorAll(weekly
    ? 'article[id^="item-"]'
    : ':scope > section h2[id], :scope > div > section h2[id]') ?? []);
  if (headings.length >= 3) {
    const nav = document.createElement("nav");
    nav.className = "reading-index";
    const labels = { ko: "이 문서에서", ja: "このページの目次", "zh-Hans": "本页目录", "zh-Hant": "本頁目錄" };
    const lang = intro.closest("article[lang]")?.lang || "ko";
    nav.setAttribute("aria-label", labels[lang] || "On this page");
    const list = document.createElement("div");
    const links = headings.map((heading, index) => {
      const a = document.createElement("a");
      a.href = "#" + heading.id;
      const title = (weekly ? heading.querySelector("h2") : heading).textContent.trim();
      if (weekly) {
        a.textContent = String(index + 1).padStart(2, "0");
        const caption = document.createElement("span");
        caption.textContent = title;
        a.append(caption);
      } else a.textContent = title;
      list.append(a);
      return a;
    });
    nav.append(list);
    intro.after(nav);
    let last = -1;
    let pending = 0;
    const update = () => {
      pending = 0;
      const edge = Math.min(200, innerHeight * 0.34);
      let active = 0;
      headings.forEach((heading, index) => { if (heading.getBoundingClientRect().top <= edge) active = index; });
      if (last === active) return;
      links[last]?.removeAttribute("aria-current");
      links[active].setAttribute("aria-current", "location");
      // Keep the current entry on the phone rail without scrolling the
      // document or taking keyboard focus away from the article.
      if (list.scrollWidth > list.clientWidth && !nav.contains(document.activeElement)) {
        const link = links[active];
        const left = link.offsetLeft - (list.clientWidth - link.offsetWidth) / 2;
        list.scrollLeft = left;
      }
      last = active;
    };
    const schedule = () => { if (!pending) pending = requestAnimationFrame(update); };
    addEventListener("scroll", schedule, { passive: true });
    addEventListener("resize", schedule);
    update();
  }
}
