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
    "main[data-meme-id] > article > .essay-intro",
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
      const title = heading.dataset.indexTitle || (weekly ? heading.querySelector("h2") : heading).textContent.trim();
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

// The explore shortcuts stay outside the replaceable grid and never reorder it.
for (const row of document.querySelectorAll("[data-browse-replies]")) {
  const items = [...row.querySelectorAll("[data-browse-example]")];
  const next = row.querySelector("[data-browse-next]");
  if (!next || items.length < 2) continue;
  let index = 0;
  next.hidden = false;
  next.addEventListener("click", () => {
    items[index].hidden = true;
    index = (index + 1) % items.length;
    items[index].hidden = false;
  });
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
    const index = ((positions.get(scene) || 0) + advance + choices.length) % choices.length;
    positions.set(scene, index);
    for (const tab of tabs) tab.setAttribute("aria-pressed", String(tab.dataset.scene === scene));
    for (const el of examples) el.hidden = el !== choices[index];
    position.textContent = (index + 1) + " / " + choices.length;
    foot.hidden = choices.length < 2;
  };
  const select = (scene, delta) => {
    show(scene, delta);
    const key = examples.find((el) => !el.hidden)?.dataset.replyKey;
    if (key && picker.id === "replies" && location.pathname === "/records") {
      history.replaceState(history.state, "", "#reply-" + key);
    }
  };
  const fromAddress = () => {
    const target = examples.find((el) => el.dataset.replyKey && location.hash === "#reply-" + el.dataset.replyKey);
    if (!target) return;
    const scene = target.dataset.reply;
    positions.set(scene, examples.filter((el) => el.dataset.reply === scene).indexOf(target));
    show(scene);
    picker.scrollIntoView?.({ block: "start" });
  };
  for (const tab of tabs) tab.addEventListener("click", () => select(tab.dataset.scene));
  next.addEventListener("click", () => select(active, 1));
  picker.querySelector("[data-prev-reply]")?.addEventListener("click", () => select(active, -1));
  show(active);
  fromAddress();
  addEventListener("hashchange", fromAddress);
  picker.querySelector(".reply-tabs").hidden = false;
}

// Search the visible editorial copy locally. Restore the reader's open years
// after filtering, including years folded by hand before the search.
for (const library of document.querySelectorAll("#usage-library")) {
  const tools = library.querySelector(".usage-tools");
  const input = tools.querySelector("input");
  const types = tools.querySelector("[data-usage-type]");
  const scenes = tools.querySelector("[data-usage-scene]");
  const status = library.querySelector("[data-match-count]");
  // Match common past-tense forms as in records/situation.rs.
  const normalize = (value) => value.normalize("NFKC").toLowerCase()
    .replace(/[^\p{L}\p{N}]/gu, "").replace(/[었았]을/g, "을").replace(/했을/g, "할");
  const years = [...library.querySelectorAll("[data-usage-year]")].map((year) => ({
    year,
    count: year.querySelector("[data-year-count]"),
    entries: [...year.querySelectorAll("[data-entry]")].map((el) => ({ el, text: normalize(el.textContent) })),
  }));
  let wasFiltering = false;
  const apply = () => {
    const words = input.value.trim().split(/\s+/).map(normalize).filter(Boolean);
    const query = words.join("");
    const filtering = Boolean(query || types.value !== "all" || scenes.value);
    let total = 0;
    for (const group of years) {
      const { year, entries, count } = group;
      if (!wasFiltering) group.expanded = year.open;
      let visible = 0;
      for (const { el, text } of entries) {
        const typeMatches = types.value === "all" || (types.value === "mixed") === el.hasAttribute("data-mixed");
        const sceneMatches = !scenes.value || el.dataset.use === scenes.value;
        el.hidden = !typeMatches || !sceneMatches || !(text.includes(query) || words.every((word) => text.includes(word)));
        const pair = el.querySelector(".usage-match");
        if (pair) pair.hidden = el.hidden || !(query || scenes.value);
        if (!el.hidden) visible++;
      }
      count.textContent = String(visible);
      year.hidden = visible === 0;
      year.open = filtering ? visible > 0 : group.expanded;
      total += visible;
    }
    status.textContent = !filtering ? "" : total ? "검색 결과 " + total + "편" : "맞는 기록이 없어요. 검색어를 줄이거나 필터를 초기화해 보세요.";
    wasFiltering = filtering;
  };
  input.addEventListener("input", apply);
  types.addEventListener("change", apply);
  scenes.addEventListener("change", apply);
  tools.querySelector("[data-reset-usage]").addEventListener("click", () => {
    input.value = "";
    types.value = "all";
    scenes.value = "";
    apply();
    input.focus();
  });
  tools.hidden = false;
  apply();
}
// Report a reached example only after the reader could see it. No new IDs,
// storage, beacon or SDK. Both counts use the existing analytics preference.
{
  const essay = document.querySelector("article[data-essay]");
  const comparison = essay?.querySelector("[data-essay-compare]");
  if (comparison && typeof IntersectionObserver === "function" && typeof window.gtag === "function") {
    const params = { short_id: essay.dataset.essay };
    let visible = false;
    let started = false;
    let timer;
    const update = () => {
      clearTimeout(timer);
      if (document.visibilityState !== "visible") return;
      if (!started) {
        track("essay_open", params, "ga");
        started = true;
      }
      if (!visible) return;
      timer = setTimeout(() => {
        if (document.visibilityState !== "visible") return;
        observer.disconnect();
        document.removeEventListener("visibilitychange", update);
        track("essay_compare", params, "ga");
      }, 2000);
    };
    const observer = new IntersectionObserver(entries => {
      const entry = entries.at(-1);
      visible = entry.isIntersecting && entry.intersectionRatio >= 0.5;
      update();
    }, { threshold: 0.5 });
    observer.observe(comparison);
    document.addEventListener("visibilitychange", update);
    update();
  }
}
