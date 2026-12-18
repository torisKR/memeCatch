// The motion layer (DESIGN.md §24): how the frame and the shared controls
// move. One block per component; the curves and the looks are in
// ui/motion.css. Everything here decorates markup that already works: with
// this file missing, or with motion reduced, nothing is hidden or lost.
{
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  // The spring of motion.css, for the Web Animations API.
  const spring = (CSS.supports("transition-timing-function", "linear(0, 1)")
    && getComputedStyle(root).getPropertyValue("--spring").trim()) || "cubic-bezier(0.34, 1.4, 0.64, 1)";
  const positioned = (element) => {
    if (getComputedStyle(element).position === "static") element.style.position = "relative";
  };
  const decoration = (tag, className) => {
    const element = document.createElement(tag);
    element.className = className;
    element.setAttribute("aria-hidden", "true");
    return element;
  };

  // Tab pill: one highlight for a row of links. It rests on the current
  // one and, where `follow` is set, goes to the one under the pointer or
  // the keyboard.
  const pillGroup = (group, items, follow) => {
    const pill = decoration("span", "motion-pill");
    const all = () => items(group);
    const rest = () => all().find((item) => item.hasAttribute("aria-current") || item.getAttribute("aria-expanded") === "true");
    let shown = null;
    let left = 0;
    let held = false;
    const move = (item, jump) => {
      shown = item ?? null;
      if (!item) {
        pill.removeAttribute("data-on");
        return;
      }
      const box = group.getBoundingClientRect();
      const at = item.getBoundingClientRect();
      const next = at.left - box.left - group.clientLeft + group.scrollLeft;
      const fresh = jump || !pill.hasAttribute("data-on");
      if (fresh) pill.style.transition = "none";
      pill.dataset.dir = next < left ? "left" : "right";
      left = next;
      pill.style.left = `${next}px`;
      pill.style.right = `${group.clientWidth - next - at.width}px`;
      pill.style.top = `${at.top - box.top - group.clientTop + group.scrollTop}px`;
      pill.style.height = `${at.height}px`;
      if (fresh) {
        void pill.offsetWidth;
        pill.style.transition = "";
      }
      pill.dataset.on = "";
    };
    group.dataset.pillGroup = "";
    group.prepend(pill);
    move(rest(), true);
    if (follow) {
      const under = (event) => all().find((item) => item.contains(event.target));
      const enter = (event) => {
        const item = under(event);
        if (!item) return;
        held = true;
        move(item);
      };
      const leave = () => {
        held = false;
        move(rest());
      };
      group.addEventListener("pointerover", enter);
      group.addEventListener("focusin", enter);
      group.addEventListener("pointerleave", leave);
      group.addEventListener("focusout", leave);
    }
    new MutationObserver(() => held || move(rest()))
      .observe(group, { subtree: true, attributes: true, attributeFilter: ["aria-current", "aria-expanded"] });
    new ResizeObserver(() => move(shown, true)).observe(group);
  };
  const headerNav = document.querySelector("[data-site-header] > div > nav");
  if (headerNav) pillGroup(headerNav, (nav) => [...nav.querySelectorAll(":scope > a, :scope > [data-menu] > button")], true);
  // reader.js has built the index of a document by now.
  const index = document.querySelector(".reading-index > div");
  if (index) pillGroup(index, (list) => [...list.querySelectorAll(":scope > a")], false);

  // Bottom bar: the bar crosses to the tab that was pressed and its icon
  // pops. The next document draws the bar where this one left it.
  const tabs = document.querySelector("[data-site-bottom-nav]");
  tabs?.addEventListener("click", (event) => {
    const link = event.target instanceof Element ? event.target.closest("a") : null;
    if (!link || link.hasAttribute("aria-current") || event.button || event.metaKey || event.ctrlKey || event.shiftKey) return;
    link.querySelector("svg")?.classList.add("motion-pop");
    const bar = tabs.querySelector("[data-tab-bar]");
    if (!bar) return;
    const from = bar.getBoundingClientRect();
    const to = link.getBoundingClientRect();
    bar.style.translate = `${to.left + to.width / 2 - from.left - from.width / 2}px 0`;
  });
  // A page restored from the back-forward cache starts where it was drawn.
  window.addEventListener("pageshow", (event) => {
    if (!event.persisted || !tabs) return;
    tabs.querySelector("[data-tab-bar]")?.style.removeProperty("translate");
    tabs.querySelector(".motion-pop")?.classList.remove("motion-pop");
  });

  // Like burst: the bookmark squashes and a ring of dots leaves it when a
  // press saves the meme; it dips when a press takes the save back.
  for (const button of document.querySelectorAll("[data-save-meme]")) {
    let pressedAt = -Infinity;
    let was = button.getAttribute("aria-pressed");
    button.addEventListener("click", () => {
      pressedAt = performance.now();
    }, true);
    new MutationObserver(() => {
      const now = button.getAttribute("aria-pressed");
      if (now === was) return;
      was = now;
      const icon = button.querySelector("svg");
      if (!icon || reduced.matches || performance.now() - pressedAt > 2000) return;
      if (now !== "true") {
        icon.animate([{ scale: "1" }, { scale: "0.8", offset: 0.4 }, { scale: "1" }], { duration: 260, easing: "ease-out" });
        return;
      }
      positioned(button);
      const box = button.getBoundingClientRect();
      const at = icon.getBoundingClientRect();
      const burst = decoration("span", "motion-burst");
      burst.style.left = `${at.left - box.left - button.clientLeft + at.width / 2}px`;
      burst.style.top = `${at.top - box.top - button.clientTop + at.height / 2}px`;
      button.prepend(burst);
      setTimeout(() => burst.remove(), 700);
      icon.animate([
        { scale: "1", translate: "0 0" },
        { scale: "1.3 0.7", translate: "0 2px", offset: 0.25 },
        { scale: "0.9 1.2", translate: "0 -3px", offset: 0.55 },
        { scale: "1", translate: "0 0" },
      ], { duration: 520, easing: spring });
    }).observe(button, { attributes: true, attributeFilter: ["aria-pressed"] });
  }

  // Copy button: page.js marks a button `data-copied` for two seconds. Its
  // icon turns into a check and its label rolls to the word for "copied",
  // then both roll back.
  const COPIED = { ko: "복사됨", ja: "コピー済み", "zh-Hans": "已复制", "zh-Hant": "已複製" };
  const labelOf = (button) => {
    const last = [...button.childNodes].reverse().find((node) => node.textContent.trim() && (node.nodeType === Node.TEXT_NODE || node.nodeName === "SPAN"));
    if (!last || last.nodeType !== Node.TEXT_NODE) return last ?? null;
    const label = document.createElement("span");
    last.replaceWith(label);
    label.append(last);
    return label;
  };
  const rollLabel = async (button, label, text, direction) => {
    if (reduced.matches) {
      label.textContent = text;
      return;
    }
    label.classList.add("motion-label");
    const from = button.offsetWidth;
    try {
      await label.animate([{ translate: "0 0", opacity: 1 }, { translate: `0 ${-70 * direction}%`, opacity: 0 }], { duration: 110, easing: "ease-in" }).finished;
    } catch {
      /* cut short by the next roll */
    }
    label.textContent = text;
    const to = button.offsetWidth;
    if (from !== to) button.animate({ width: [`${from}px`, `${to}px`] }, { duration: 420, easing: spring });
    label.animate([{ translate: `0 ${70 * direction}%`, opacity: 0 }, { translate: "0 0", opacity: 1 }], { duration: 420, easing: spring });
  };
  const idleLabels = new WeakMap();
  new MutationObserver((records) => {
    for (const { target: button } of records) {
      if (!button.matches("[data-copy]")) continue;
      const copied = button.hasAttribute("data-copied");
      const label = labelOf(button);
      const icon = button.querySelector(":scope > svg:not(.motion-check)");
      button.querySelector(".motion-check")?.remove();
      if (copied && icon) {
        positioned(button);
        const box = button.getBoundingClientRect();
        const at = icon.getBoundingClientRect();
        const check = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        check.setAttribute("viewBox", "0 0 24 24");
        check.setAttribute("aria-hidden", "true");
        check.classList.add("motion-check");
        check.innerHTML = '<path d="M5 12.5l4.5 4.5L19 7.5"/>';
        Object.assign(check.style, {
          left: `${at.left - box.left - button.clientLeft}px`,
          top: `${at.top - box.top - button.clientTop}px`,
          width: `${at.width}px`,
          height: `${at.height}px`,
        });
        button.append(check);
      }
      if (!label) continue;
      if (copied) {
        if (!idleLabels.has(button)) idleLabels.set(button, label.textContent);
        rollLabel(button, label, COPIED[root.lang] ?? "Copied", 1);
      } else if (idleLabels.has(button)) {
        rollLabel(button, label, idleLabels.get(button), -1);
        idleLabels.delete(button);
      }
    }
  }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["data-copied"] });

  // Pagination dots: where a sideways rail is. Only while the rail scrolls.
  for (const rail of document.querySelectorAll(".home-picks, .home-recent, .meme-rail")) {
    const count = rail.children.length;
    if (count < 2 || count > 12) continue;
    const dots = decoration("div", "motion-dots");
    dots.hidden = true;
    for (let i = 0; i < count; i += 1) dots.append(document.createElement("i"));
    rail.after(dots);
    let frame = 0;
    const update = () => {
      frame = 0;
      const span = rail.scrollWidth - rail.clientWidth;
      dots.hidden = span < 8;
      if (dots.hidden) return;
      const at = Math.round((Math.abs(rail.scrollLeft) / span) * (count - 1));
      [...dots.children].forEach((dot, i) => dot.toggleAttribute("data-on", i === at));
    };
    const schedule = () => {
      frame ||= requestAnimationFrame(update);
    };
    rail.addEventListener("scroll", schedule, { passive: true });
    new ResizeObserver(schedule).observe(rail);
  }

  // Roll links: the letters of a footer link turn over one after another
  // under a pointer. The link's text stays what it was.
  if (!reduced.matches && matchMedia("(hover: hover)").matches) {
    for (const link of document.querySelectorAll('[data-frame="footer"] nav a')) {
      if (link.childElementCount) continue;
      const roll = document.createElement("span");
      roll.className = "motion-roll";
      [...link.textContent].forEach((letter, i) => {
        if (!letter.trim()) {
          roll.append(letter);
          return;
        }
        const cell = document.createElement("span");
        cell.textContent = letter;
        cell.dataset.ch = letter;
        cell.style.setProperty("--i", i);
        roll.append(cell);
      });
      link.replaceChildren(roll);
    }
  }

  // Odometer: a number rolls up from zero when it comes into view. The
  // columns are drawn over the text, which stays in the document.
  const odometer = (element) => {
    const text = element.textContent.trim();
    if (reduced.matches || !/\d/.test(text) || text.length > 12) return;
    if (getComputedStyle(element).display === "inline") element.style.display = "inline-block";
    positioned(element);
    const columns = decoration("span", "motion-odo");
    const digits = text.replace(/\D/g, "").length;
    let seen = 0;
    for (const letter of text) {
      const column = document.createElement("i");
      if (/\d/.test(letter)) {
        seen += 1;
        column.dataset.to = letter;
        // A higher column waits a beat longer.
        column.style.setProperty("--wait", `${(digits - seen) * 70}ms`);
      } else {
        column.dataset.ch = letter;
      }
      columns.append(column);
    }
    element.dataset.rolling = "";
    element.append(columns);
    requestAnimationFrame(() => requestAnimationFrame(() => {
      for (const column of columns.children) if (column.dataset.to) column.style.setProperty("--d", column.dataset.to);
    }));
    setTimeout(() => {
      columns.remove();
      delete element.dataset.rolling;
    }, 1100 + digits * 70);
  };
  const inView = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      inView.unobserve(entry.target);
      odometer(entry.target);
    }
  }, { threshold: 0.6 });
  for (const element of document.querySelectorAll("[data-odometer]")) inView.observe(element);
  // A page that fills a template in (the quiz result) adds its number later.
  if ([...document.querySelectorAll("template")].some((template) => template.content.querySelector("[data-odometer]"))) {
    new MutationObserver((records) => {
      for (const { addedNodes } of records) {
        for (const node of addedNodes) {
          if (!(node instanceof Element)) continue;
          for (const element of node.querySelectorAll("[data-odometer]")) inView.observe(element);
        }
      }
    }).observe(document.body, { subtree: true, childList: true });
  }

  // Word roll: the marked word of a headline turns through the words of
  // `data-word-roll`, once round, and stops on the one it started with.
  // It waits while the pointer is on the headline or the tab is hidden.
  const WORD_FIRST_MS = 3200;
  const WORD_HOLD_MS = 2400;
  for (const word of document.querySelectorAll("[data-word-roll]")) {
    const words = [word.textContent, ...word.dataset.wordRoll.split("|").filter(Boolean)];
    const heading = word.closest("h1, h2, p");
    if (reduced.matches || words.length < 2 || !heading) continue;
    // The name of the heading stays the one the document was sent with.
    heading.setAttribute("aria-label", heading.textContent);
    const letters = (text) => [...text].map((letter) => {
      const cell = document.createElement("span");
      cell.textContent = letter;
      return cell;
    });
    let at = 0;
    let held = false;
    heading.addEventListener("pointerenter", () => {
      held = true;
    });
    heading.addEventListener("pointerleave", () => {
      held = false;
    });
    const turn = async () => {
      if (held || document.hidden) {
        setTimeout(turn, 600);
        return;
      }
      const next = (at + 1) % words.length;
      const from = word.offsetWidth;
      word.dataset.rolling = "";
      try {
        const leaving = letters(words[at]);
        word.replaceChildren(...leaving);
        await Promise.all(leaving.map((cell, i) => cell.animate(
          [{ translate: "0 0" }, { translate: "0 -115%" }],
          { duration: 240, delay: i * 30, easing: "cubic-bezier(0.4, 0, 1, 1)", fill: "forwards" },
        ).finished));
        const arriving = letters(words[next]);
        word.replaceChildren(...arriving);
        const to = word.offsetWidth;
        word.animate({ width: [`${from}px`, `${to}px`] }, { duration: 520, easing: spring });
        await Promise.all(arriving.map((cell, i) => cell.animate(
          [{ translate: "0 115%" }, { translate: "0 0" }],
          { duration: 520, delay: i * 45, easing: spring, fill: "backwards" },
        ).finished));
      } catch {
        /* an animation was cut short: the word below is still set */
      }
      word.textContent = words[next];
      delete word.dataset.rolling;
      at = next;
      if (at) setTimeout(turn, WORD_HOLD_MS);
    };
    setTimeout(turn, WORD_FIRST_MS);
  }
}
