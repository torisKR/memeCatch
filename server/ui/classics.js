// /studio/classics (server/src/pages/studio/classics.rs): pick a licensed painting, type captions and a speech bubble,
// see the PNG drawn as you type, save it or share it. The credit under the painting comes from the server
// (`data-credit` of each choice) and the renderer refuses to draw without it. Carried by the studio bundle
// (scripts/build-ui.mjs, PAGE_FILES.studio) and started by ui/studio.js.
import { classicPoint, classicSize, downloadBlob, renderClassicArtifact } from "@/server/ui/lib/meme-artifacts";

const SHARE_TEXT = "밈캐치 고전짤 만들기로 만든 짤";

/** The choice's data: what the server printed on its radio input. */
export function classicWork(input) {
  const [x, y] = input.dataset.bubble.split(",").map(Number);
  return {
    slug: input.value,
    title: input.dataset.title,
    image: input.dataset.image,
    bubble: [x, y],
    credit: input.dataset.credit.split("\n"),
    top: input.dataset.top,
    bottom: input.dataset.bottom,
  };
}

export function classicsMaker(main, { location = window.location, navigator = window.navigator } = {}) {
  const form = main.querySelector("[data-classics-form]");
  const canvas = main.querySelector("[data-classics-canvas]");
  const creditText = main.querySelector("[data-classics-credit]");
  const status = main.querySelector("[data-classics-status]");
  const save = main.querySelector("[data-classics-save]");
  const share = main.querySelector("[data-classics-share]");
  const radios = [...form.querySelectorAll('input[name="work"]')];
  const field = (name) => form.elements.namedItem(name);
  const place = field("place");
  let work = null;
  let image = null;
  let bubble = [0.5, 0.5];
  let frame = 0;
  let loading = 0;

  const say = (text) => {
    status.textContent = text;
  };
  const draw = () => {
    if (!image) return;
    renderClassicArtifact(canvas, image, {
      topText: field("top").value,
      bottomText: field("bottom").value,
      bubbleText: field("bubble").value,
      bubble,
      credit: work.credit,
    });
  };
  const schedule = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(draw);
  };
  const ready = (on) => {
    save.disabled = !on;
    share.disabled = !on;
  };

  function choose(input) {
    work = classicWork(input);
    input.checked = true;
    bubble = place.value === "suggested" || place.value === "custom" ? work.bubble : place.value.split(",").map(Number);
    if (place.value === "custom") place.value = "suggested";
    creditText.textContent = work.credit.join("\n");
    canvas.setAttribute("aria-label", `${work.title} 미리보기`);
    ready(false);
    image = null;
    const ticket = ++loading;
    const next = new Image();
    next.decoding = "async";
    next.onload = () => {
      if (ticket !== loading) return;
      image = next;
      draw();
      ready(true);
      say(`“${work.title}” 그림을 골랐어요. 자막을 넣으면 바로 그려져요.`);
    };
    next.onerror = () => {
      if (ticket === loading) say("그림을 불러오지 못했어요. 잠시 후 다시 골라 주세요.");
    };
    next.src = work.image;
  }

  for (const radio of radios) radio.addEventListener("change", () => radio.checked && choose(radio));
  for (const name of ["top", "bottom", "bubble"]) field(name).addEventListener("input", schedule);
  form.addEventListener("submit", (event) => event.preventDefault());
  place.addEventListener("change", () => {
    if (!work || place.value === "custom") return;
    bubble = place.value === "suggested" ? work.bubble : place.value.split(",").map(Number);
    schedule();
  });
  // A tap on the painting moves the bubble's tail there; the select does it from the keyboard.
  canvas.addEventListener("click", (event) => {
    if (!image) return;
    const box = canvas.getBoundingClientRect();
    const { painting } = classicSize(image.naturalWidth, image.naturalHeight, work.credit.length);
    const point = classicPoint(event.clientX - box.left, event.clientY - box.top, box.width, box.height, canvas.height, painting);
    if (!point) return;
    bubble = [...point];
    place.value = "custom";
    schedule();
  });
  main.querySelector("[data-classics-example]").addEventListener("click", () => {
    if (!work) return;
    field("top").value = work.top;
    field("bottom").value = work.bottom;
    schedule();
  });
  main.querySelector("[data-classics-clear]").addEventListener("click", () => {
    for (const name of ["top", "bottom", "bubble"]) field(name).value = "";
    schedule();
  });

  const pngOf = () => new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
  const filename = () => `memecatch-classic-${work.slug}.png`;
  save.addEventListener("click", async () => {
    cancelAnimationFrame(frame);
    draw();
    const blob = await pngOf();
    if (!blob) return say("PNG를 만들지 못했어요. 다시 눌러 주세요.");
    downloadBlob(blob, filename());
    say("PNG를 저장했어요. 그림 아래 출처 표기는 지우지 말아 주세요.");
  });
  share.addEventListener("click", async () => {
    cancelAnimationFrame(frame);
    draw();
    const link = `${location.origin}${location.pathname}?work=${encodeURIComponent(work.slug)}`;
    const blob = await pngOf();
    const file = blob ? new File([blob], filename(), { type: "image/png" }) : null;
    try {
      if (file && navigator.canShare?.({ files: [file] })) {
        await navigator.share({ files: [file], title: work.title, text: `${SHARE_TEXT} — ${link}` });
        return say("공유 창을 열었어요.");
      }
      await navigator.clipboard.writeText(link);
      say("이 그림으로 바로 만드는 링크를 복사했어요.");
    } catch (error) {
      if (error?.name === "AbortError") return;
      say("공유하지 못했어요. PNG 저장을 이용해 주세요.");
    }
  });
  // "이 그림으로 만들기" under each painting: choose it here instead of reloading the page.
  for (const link of main.querySelectorAll("[data-classics-pick]")) {
    link.addEventListener("click", (event) => {
      const radio = radios.find((input) => input.value === link.dataset.classicsPick);
      if (!radio) return;
      event.preventDefault();
      choose(radio);
      history.replaceState(null, "", link.getAttribute("href"));
      form.closest("section").scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
      radio.focus({ preventScroll: true });
    });
  }

  const wanted = new URLSearchParams(location.search).get("work");
  choose(radios.find((input) => input.value === wanted) ?? radios.find((input) => input.checked) ?? radios[0]);
  return { choose: (slug) => choose(radios.find((input) => input.value === slug)), draw };
}
