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

// Switch only between complete, published conversations. Without JS the
// first example, the article links and every year of the archive still work.
for (const picker of document.querySelectorAll("[data-reply-picker]")) {
  const tabs = [...picker.querySelectorAll("[data-scene]")];
  const examples = [...picker.querySelectorAll("[data-reply]")];
  const next = picker.querySelector("[data-next-reply]");
  const position = picker.querySelector("[data-position]");
  const foot = picker.querySelector(".reply-foot");
  if (!tabs.length || !examples.length || !next || !position || !foot) continue;
  const positions = new Map();
  let active = examples[0].dataset.reply;
  const show = (scene, advance = 0) => {
    const choices = examples.filter((el) => el.dataset.reply === scene);
    if (!choices.length) return;
    active = scene;
    const index = ((positions.get(scene) || 0) + advance) % choices.length;
    positions.set(scene, index);
    for (const tab of tabs) tab.setAttribute("aria-pressed", String(tab.dataset.scene === scene));
    for (const el of examples) el.hidden = el !== choices[index];
    position.textContent = (index + 1) + " / " + choices.length;
    foot.hidden = choices.length < 2;
  };
  for (const tab of tabs) tab.addEventListener("click", () => show(tab.dataset.scene));
  next.addEventListener("click", () => show(active, 1));
  show(active);
  picker.querySelector(".reply-tabs").hidden = false;
}

// Search the visible editorial copy locally. Restore the reader's open years
// after filtering, including years folded by hand before the search.
for (const library of document.querySelectorAll("#usage-library")) {
  const tools = library.querySelector(".usage-tools");
  const input = tools.querySelector("input");
  const types = tools.querySelector("select");
  const status = library.querySelector("[data-match-count]");
  const normalize = (value) => value.normalize("NFC").toLowerCase().replace(/\s+/g, "");
  const years = [...library.querySelectorAll("[data-usage-year]")].map((year) => ({
    year,
    count: year.querySelector("[data-year-count]"),
    entries: [...year.querySelectorAll("[data-entry]")].map((el) => ({ el, text: normalize(el.textContent) })),
  }));
  let wasFiltering = false;
  const apply = () => {
    const query = normalize(input.value);
    const filtering = Boolean(query || types.value !== "all");
    let total = 0;
    for (const group of years) {
      const { year, entries, count } = group;
      if (!wasFiltering) group.expanded = year.open;
      let visible = 0;
      for (const { el, text } of entries) {
        const matches = types.value === "all" || (types.value === "example" ? el.hasAttribute("data-example") : el.hasAttribute("data-mixed"));
        el.hidden = !matches || !text.includes(query);
        if (!el.hidden) visible++;
      }
      count.textContent = String(visible);
      year.hidden = visible === 0;
      year.open = filtering ? visible > 0 : group.expanded;
      total += visible;
    }
    status.textContent = !filtering ? "" : total ? "검색 결과 " + total + "편" : "맞는 기록이 없어요. 검색어를 줄이거나 자료 유형을 바꿔 보세요.";
    wasFiltering = filtering;
  };
  input.addEventListener("input", apply);
  types.addEventListener("change", apply);
  tools.querySelector("[data-reset-usage]").addEventListener("click", () => {
    input.value = "";
    types.value = "all";
    apply();
    input.focus();
  });
  tools.hidden = false;
  apply();
}
