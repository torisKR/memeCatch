(() => {
"use strict";
const page = document.querySelector("main[data-gallery]");
const dialog = page?.querySelector("[data-scene-dialog]");
if (page && dialog) {
    const mode = page.querySelector("[data-gallery-mode]");
    const stage = dialog.querySelector("[data-scene-player]");
    const heading = dialog.querySelector("#scene-title");
    const summary = dialog.querySelector("[data-scene-summary]");
    const article = dialog.querySelector("[data-scene-article]");
    const original = dialog.querySelector("[data-scene-original]");
    const youtube = "https://www.youtube-nocookie.com";
    let trigger;
    let player;
    if (mode) {
        mode.hidden = false;
        mode.addEventListener("click", () => {
            const compact = page.toggleAttribute("data-compact");
            mode.setAttribute("aria-pressed", String(compact));
            mode.querySelector("span").textContent = compact ? "크게 보기" : "간단히 보기";
        });
    }
    const checkImage = (image) => {
        if (!(image instanceof HTMLImageElement) || !image.matches(".gallery-still img"))
            return;
        if (!image.complete || (image.naturalWidth && !(image.naturalWidth === 120 && image.naturalHeight === 90)))
            return;
        image.remove();
    };
    page.addEventListener("error", (event) => checkImage(event.target), true);
    page.addEventListener("load", (event) => checkImage(event.target), true);
    for (const image of page.querySelectorAll(".gallery-still img"))
        checkImage(image);
    if (typeof dialog.showModal === "function") {
        for (const button of page.querySelectorAll("[data-scene]"))
            button.hidden = false;
        const stop = () => {
            stage.replaceChildren();
            player = undefined;
        };
        const close = () => {
            stop();
            if (dialog.open)
                dialog.close();
        };
        const unavailable = () => {
            stop();
            const hint = document.createElement("p");
            hint.setAttribute("role", "status");
            hint.textContent = "여기서 재생할 수 없어요. YouTube에서 원본을 확인해 주세요.";
            stage.append(hint);
        };
        page.addEventListener("click", (event) => {
            const button = event.target.closest("[data-scene]");
            if (!button || dialog.open || !/^[\w-]{11}$/.test(button.dataset.scene))
                return;
            const entry = button.parentElement.querySelector("[data-dictionary-entry]");
            if (!entry)
                return;
            trigger = button;
            const id = button.dataset.scene;
            heading.textContent = entry.querySelector("b").textContent;
            summary.textContent = entry.querySelector("[data-entry-summary]")?.textContent || "";
            article.href = entry.href;
            original.href = "https://www.youtube.com/watch?v=" + id;
            dialog.showModal();
            const frame = document.createElement("iframe");
            frame.title = heading.textContent + " 원본 영상";
            frame.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
            frame.allowFullscreen = true;
            frame.referrerPolicy = "strict-origin-when-cross-origin";
            frame.src = youtube + "/embed/" + id + "?autoplay=1&playsinline=1&rel=0&enablejsapi=1&origin=" + encodeURIComponent(location.origin);
            frame.addEventListener("load", () => {
                if (player === frame)
                    frame.contentWindow?.postMessage('{"event":"listening","id":1,"channel":"widget"}', youtube);
            });
            frame.addEventListener("error", () => { if (player === frame)
                unavailable(); });
            player = frame;
            stage.replaceChildren(frame);
        });
        window.addEventListener("message", (event) => {
            if (event.origin !== youtube || !player || event.source !== player.contentWindow || typeof event.data !== "string")
                return;
            try {
                if (JSON.parse(event.data)?.event === "onError")
                    unavailable();
            }
            catch { }
        });
        dialog.querySelector("[data-scene-close]").addEventListener("click", close);
        dialog.addEventListener("click", (event) => {
            if (event.target !== dialog)
                return;
            const r = dialog.getBoundingClientRect();
            if (event.clientX < r.left || event.clientX > r.right || event.clientY < r.top || event.clientY > r.bottom)
                close();
        });
        dialog.addEventListener("close", () => {
            if (dialog.open)
                return;
            stop();
            if (trigger?.isConnected)
                trigger.focus({ preventScroll: true });
            trigger = undefined;
        });
        article.addEventListener("click", (event) => {
            if (!event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey)
                close();
        });
        window.addEventListener("pagehide", close);
    }
}
})();
