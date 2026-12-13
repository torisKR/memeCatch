(() => {
"use strict";
const tv = document.querySelector("[data-tv]");
if (tv) {
    const receiver = tv.querySelector("[data-tv-receiver]");
    const tuner = tv.querySelector("[data-tv-tune]");
    const link = tv.querySelector("[data-tv-link]");
    const label = link.querySelector("[data-tv-title]");
    const number = link.querySelector("[data-tv-number]");
    const motion = matchMedia("(prefers-reduced-motion: reduce)");
    const channels = new Map([[link.href, label.textContent]]);
    for (const anchor of document.querySelectorAll('[aria-labelledby="home-entry"] a')) {
        if (!channels.has(anchor.href))
            channels.set(anchor.href, anchor.textContent.trim());
    }
    const choices = Array.from(channels);
    const steps = tv.querySelectorAll("[data-tv-step]");
    let index = 0;
    let scene = null;
    let drag = null;
    let suppressClick = false;
    function tune(next, instant = false) {
        index = (next + choices.length) % choices.length;
        const [href, title] = choices[index];
        link.href = href;
        label.textContent = title;
        number.textContent = "CH. " + String(index + 1).padStart(2, "0");
        tv.dataset.channel = String(index + 1);
        scene?.tune(index, instant);
    }
    if (choices.length > 1) {
        tuner.hidden = false;
        steps.forEach((button) => {
            button.hidden = false;
            button.addEventListener("click", (event) => tune(index + Number(button.dataset.tvStep), event.detail === 0));
        });
        tv.addEventListener("keydown", (event) => {
            if (event.ctrlKey || event.metaKey || event.altKey)
                return;
            const next = { ArrowRight: index + 1, ArrowLeft: index - 1, Home: 0, End: choices.length - 1 }[event.key];
            if (typeof next !== "number")
                return;
            event.preventDefault();
            tune(next, true);
        });
        tuner.addEventListener("click", (event) => {
            if (event.detail === 0 || !suppressClick)
                tune(index + 1, event.detail === 0);
            suppressClick = false;
        });
        tuner.addEventListener("pointerdown", (event) => {
            if (event.button !== 0 || !event.isPrimary)
                return;
            suppressClick = false;
            drag = { id: event.pointerId, x: event.clientX, y: event.clientY };
            tuner.setPointerCapture(event.pointerId);
        });
        tuner.addEventListener("pointermove", (event) => {
            if (!event.isPrimary || (event.pointerType !== "mouse" && !drag))
                return;
            if (drag) {
                const dx = event.clientX - drag.x;
                if (Math.max(Math.abs(dx), Math.abs(event.clientY - drag.y)) > 8)
                    suppressClick = true;
                scene?.look(dx / 95, (event.clientY - drag.y) / 110);
            }
            else if (scene) {
                const bounds = tuner.getBoundingClientRect();
                scene.look(2 * (event.clientX - bounds.left) / bounds.width - 1, 2 * (event.clientY - bounds.top) / bounds.height - 1);
            }
        });
        const release = (event) => {
            if (drag?.id !== event.pointerId)
                return;
            const dx = event.clientX - drag.x;
            const dy = event.clientY - drag.y;
            if (event.type !== "pointerup" || Math.max(Math.abs(dx), Math.abs(dy)) > 8)
                suppressClick = true;
            if (event.type === "pointerup" && Math.abs(dx) >= 26 && Math.abs(dx) > Math.abs(dy)) {
                tune(index + (dx < 0 ? 1 : -1));
            }
            drag = null;
            scene?.look(0, 0);
        };
        for (const name of ["pointerup", "pointercancel", "lostpointercapture"])
            tuner.addEventListener(name, release);
        tuner.addEventListener("pointerleave", () => { if (!drag)
            scene?.look(0, 0); });
        tune(0, true);
    }
    let visible = false;
    let canvas = null;
    let disabled = false;
    const limited = () => motion.matches || navigator.connection?.saveData || navigator.deviceMemory <= 2;
    function unmount() {
        scene?.dispose();
        scene = null;
        canvas?.remove();
        canvas = null;
        tv.removeAttribute("data-rendered");
    }
    function fallback() {
        disabled = true;
        unmount();
    }
    async function sync() {
        if (limited())
            return unmount();
        if (disabled || !document.body.dataset.tvModule)
            return;
        const paused = document.hidden || !visible;
        if (scene)
            return scene.pause(paused);
        if (canvas || paused)
            return;
        const surface = document.createElement("canvas");
        canvas = surface;
        surface.setAttribute("aria-hidden", "true");
        surface.addEventListener("webglcontextlost", () => {
            if (canvas === surface)
                fallback();
        }, { once: true });
        try {
            const gl = surface.getContext("webgl2", { alpha: true, antialias: true, powerPreference: "low-power" });
            if (!gl)
                return fallback();
            const { mountTelevision } = await import(document.body.dataset.tvModule);
            if (canvas !== surface)
                return;
            if (document.hidden || !visible || limited())
                return unmount();
            receiver.append(surface);
            scene = mountTelevision(surface, gl, index);
            if (gl.isContextLost())
                return fallback();
            tv.dataset.rendered = "true";
            scene.pause(document.hidden || !visible);
        }
        catch {
            if (canvas === surface)
                fallback();
        }
    }
    const schedule = () => {
        if ("requestIdleCallback" in window)
            window.requestIdleCallback(sync, { timeout: 900 });
        else
            requestAnimationFrame(sync);
    };
    const observer = typeof IntersectionObserver === "function" ? new IntersectionObserver(([entry]) => {
        visible = entry.isIntersecting;
        if (visible && !scene)
            schedule();
        else
            void sync();
    }) : null;
    if (observer)
        observer.observe(receiver);
    else {
        visible = true;
        schedule();
    }
    motion.addEventListener("change", sync);
    navigator.connection?.addEventListener?.("change", sync);
    document.addEventListener("visibilitychange", sync);
    window.addEventListener("pagehide", (event) => {
        if (event.persisted)
            scene?.pause(true);
        else {
            disabled = true;
            observer?.disconnect();
            document.removeEventListener("visibilitychange", sync);
            motion.removeEventListener("change", sync);
            navigator.connection?.removeEventListener?.("change", sync);
            unmount();
        }
    });
    window.addEventListener("pageshow", (event) => { if (event.persisted)
        void sync(); });
}
})();
