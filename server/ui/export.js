// components/export-button.tsx: the card export panel of the meme page. The
// button opens the panel in its place and the close button puts it back, as
// the component swaps one for the other. The choices are kept while the page
// lives. The PNG comes from Next's /memes/{short_id}/export, as a download.
{
  const opener = document.querySelector("[data-export]");
  const template = opener?.nextElementSibling;
  if (opener && template?.matches("template[data-export-panel]")) {
    const SELECTED = ["border-accent", "bg-accent/10", "text-foreground"];
    const IDLE = ["border-border", "bg-surface", "text-text-muted"];
    // SEO_CONTENT_LOCALES of lib/i18n-routing.ts: the export speaks them.
    const SEO_LOCALES = new Set(["en", "ja", "zh", "zh-tw"]);
    const shortId = opener.dataset.export;
    const state = { template: "classic", format: "card", quality: "standard", busy: false, error: null };
    let panel = null;
    let failure = null;
    let objectUrl = null;

    const copy = () => JSON.parse(opener.dataset.exportCopy);

    const mark = (selector, key, value) => {
      for (const choice of panel.querySelectorAll(selector)) {
        const pressed = choice.dataset[key] === value;
        choice.setAttribute("aria-pressed", String(pressed));
        choice.classList.remove(...(pressed ? IDLE : SELECTED));
        choice.classList.add(...(pressed ? SELECTED : IDLE));
      }
    };

    const render = () => {
      const text = copy();
      opener.lastChild.textContent = text.open;
      if (!panel) return;
      panel.setAttribute("aria-label", text.title);
      panel.querySelector("[data-export-close]").setAttribute("aria-label", text.close);
      for (const element of panel.querySelectorAll("[data-copy-key]")) {
        element.textContent = text[element.dataset.copyKey];
      }
      mark("[data-export-template]", "exportTemplate", state.template);
      mark("[data-export-format]", "exportFormat", state.format);
      mark("[data-export-quality]", "exportQuality", state.quality);
      const download = panel.querySelector("[data-export-download]");
      // Absent rather than hidden, as the component renders it.
      failure.textContent = text[state.error] ?? text.failed;
      if (state.error) download.before(failure);
      else failure.remove();
      download.disabled = state.busy;
      download.textContent = state.busy ? text.downloading : text.download;
    };

    const download = async () => {
      state.busy = true;
      state.error = null;
      const { template, format, quality } = state;
      render();
      try {
        const query = new URLSearchParams({ template, format });
        if (quality === "hd") query.set("quality", "hd");
        const locale = opener.dataset.exportLocale;
        if (SEO_LOCALES.has(locale)) query.set("locale", locale);
        const response = await fetch(`/memes/${shortId}/export?${query}`, { cache: "no-store" });
        if (!response.ok) {
          const denied = await response.json().catch(() => null);
          state.error = response.status === 403 && denied?.error === "plus_required"
            ? "plusRequired"
            : response.status === 429 && denied?.error === "rate_limited" ? "quotaReached" : "failed";
          return;
        }
        const blob = await response.blob();
        if (objectUrl) URL.revokeObjectURL(objectUrl);
        objectUrl = URL.createObjectURL(blob);
        const link = document.createElement("a");
        link.href = objectUrl;
        link.download = `memecatch-${shortId}-${template}-${format}${quality === "hd" ? "-hd" : ""}.png`;
        document.body.append(link);
        link.click();
        link.remove();
      } catch {
        state.error = "failed";
      } finally {
        state.busy = false;
        render();
      }
    };

    opener.addEventListener("click", () => {
      panel = template.content.firstElementChild.cloneNode(true);
      failure = panel.querySelector("[data-export-error]");
      panel.addEventListener("click", (event) => {
        const target = event.target instanceof Element ? event.target : null;
        const choice = target?.closest("[data-export-template], [data-export-format], [data-export-quality]");
        if (choice) {
          state.error = null;
          if (choice.dataset.exportTemplate) state.template = choice.dataset.exportTemplate;
          else if (choice.dataset.exportFormat) state.format = choice.dataset.exportFormat;
          else state.quality = choice.dataset.exportQuality;
          render();
        } else if (target?.closest("[data-export-close]")) {
          panel.replaceWith(opener);
          panel = null;
        } else if (target?.closest("[data-export-download]") && !state.busy) {
          download();
        }
      });
      render();
      opener.replaceWith(panel);
    });
    onFrame(render);
  }
}
