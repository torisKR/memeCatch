// What the scripts of the native pages share. scripts/build-ui.mjs puts the
// files of this directory into one function scope, this one first, so the
// names below are visible to the others. A page is complete without any of
// it: the scripts add what a server cannot do, and read their inputs from
// `data-*` attributes of the markup the server rendered (src/pages/chrome).
const root = document.documentElement;
const main = document.querySelector("main");

/** Storage can be missing or throw (private browsing): never fatal. */
const storage = {
  get(area, key) {
    try {
      return window[area].getItem(key);
    } catch {
      return null;
    }
  },
  set(area, key, value) {
    try {
      window[area].setItem(key, value);
    } catch {
      /* the feature works without it */
    }
  },
  remove(area, key) {
    try {
      window[area].removeItem(key);
    } catch {
      /* the feature works without it */
    }
  },
};

// A value kept for a day across a sign-in or a payment that leaves the site
// (the verification mail, the payment window), in this browser only.
const KEPT_MS = 24 * 60 * 60 * 1000;
const kept = {
  put(key, value) {
    storage.set("localStorage", key, JSON.stringify({ value, at: Date.now() }));
  },
  get(key) {
    try {
      const { value, at } = JSON.parse(storage.get("localStorage", key)) ?? {};
      return typeof value === "string" && Date.now() - at < KEPT_MS ? value : null;
    } catch {
      return null;
    }
  },
};
// Where an email sign-up was heading (auth-forms.js keeps it, login.js reads
// it back after the verification mail's link).
const SIGNUP_NEXT_KEY = "memecatch:signup-next";
// A local, reversible opt-out for optional first-party events, GA and PostHog.
const MEASUREMENT_OFF = "mc:measurement:off";
let measureVisits = storage.get("localStorage", MEASUREMENT_OFF) !== "1";
const preferences = document.querySelector("[data-measurement-prefs]");
function stopMeasurement() {
  measureVisits = false;
  if (root.dataset.ga) window[`ga-disable-${root.dataset.ga}`] = true;
  if (root.dataset.posthogKey) forgetPostHog(root.dataset.posthogKey);
  storage.remove("localStorage", "mc:attr:first");
  storage.remove("sessionStorage", "mc:attr:session");
}
// PostHog's own switch deletes what it holds and stops further writes. Its
// other stored keys (window ids) carry the project token too.
function forgetPostHog(token) {
  window.posthog?.set_config?.({ disable_persistence: true });
  for (const area of ["localStorage", "sessionStorage"]) {
    try {
      for (const key of Object.keys(window[area])) if (key.includes(token)) window[area].removeItem(key);
    } catch {
      /* blocked storage holds nothing */
    }
  }
}
if (!measureVisits) stopMeasurement();
window.addEventListener("storage", (event) => {
  if (event.key !== MEASUREMENT_OFF || event.newValue !== "1") return;
  stopMeasurement();
  if (preferences) location.reload();
});
if (preferences) {
  const button = preferences.querySelector("[data-measurement-toggle]");
  const status = preferences.querySelector('[role="status"]');
  // Read once: the header's language switch relabels <html>, not this page.
  const [turnOff, turnOn, isOn, isOff, offHereOnly, cannotResume] =
    preferences.closest("[lang]")?.lang === "en"
      ? ["Turn usage statistics off", "Turn usage statistics on",
        "Usage statistics are on in this browser.", "Usage statistics are off in this browser.",
        "Statistics are off on this page. Browser storage is blocked, so this does not apply to other pages.",
        "This browser cannot save the setting, so statistics stay off."]
      : ["이용 통계 끄기", "이용 통계 켜기",
        "현재 이 브라우저에서 이용 통계가 켜져 있습니다.", "현재 이 브라우저에서 이용 통계가 꺼져 있습니다.",
        "이 페이지에서 통계를 껐습니다. 브라우저 저장소가 차단되어 다른 페이지에는 적용되지 않습니다.",
        "브라우저 설정을 저장할 수 없어 통계를 끈 상태로 유지합니다."];
  const renderChoice = () => {
    button.textContent = measureVisits ? turnOff : turnOn;
    status.textContent = measureVisits ? isOn : isOff;
  };
  preferences.hidden = false;
  renderChoice();
  button.addEventListener("click", () => {
    if (measureVisits) {
      storage.set("localStorage", MEASUREMENT_OFF, "1");
      stopMeasurement();
      renderChoice();
      if (storage.get("localStorage", MEASUREMENT_OFF) !== "1") {
        status.textContent = offHereOnly;
      }
    } else {
      storage.remove("localStorage", MEASUREMENT_OFF);
      if (storage.get("localStorage", MEASUREMENT_OFF) === "1") {
        status.textContent = cannotResume;
      } else location.reload();
    }
  });
}

function analyticsPath(path) {
  return path.startsWith("/quiz/r/") ? "/quiz/r" : path;
}

const measuredPath = analyticsPath(location.pathname);
// Search and quiz-result titles can carry what was looked for or scored.
const measuredTitle =
  measuredPath === "/quiz/r" ? "밈력고사 친구 도전" : /(?:^|\/)search$/.test(measuredPath) ? "밈 검색" : null;

// Every Axum page loads a new document. Set safe defaults before config can
// send page_view or enhanced-measurement events; never pass through the result URL.
// The result response also limits the browser's Referer on outgoing requests.
if (root.dataset.ga && measureVisits) {
  // Only the production host reports: local and test servers carry the same
  // measurement ID and would otherwise count as visitors. gtag's own opt-out
  // flag stops the hits and keeps the dataLayer as it is.
  if (location.hostname !== "catchmeme.com") window[`ga-disable-${root.dataset.ga}`] = true;
  window.dataLayer = window.dataLayer || [];
  window.gtag = function gtag() {
    window.dataLayer.push(arguments);
  };
  // The certified CMP can update these regional defaults. A delay, an
  // unavailable CMP or a hidden advertising slot never grants consent.
  window.gtag("consent", "default", {
    region: ["AT","BE","BG","CH","CY","CZ","DE","DK","EE","ES","FI","FR","GB","GR","HR","HU",
      "IE","IS","IT","LI","LT","LU","LV","MT","NL","NO","PL","PT","RO","SE","SI","SK"],
    ad_storage: "denied", ad_user_data: "denied", ad_personalization: "denied",
    analytics_storage: "denied", wait_for_update: 500,
  });
  window.gtag("js", new Date());
  const referrer = document.referrer && new URL(document.referrer);
  // Query parameters, fragments and individual quiz results do not belong
  // in measurement. Keep the acquisition channel separately.
  const params = {
    page_location: `${location.origin}${measuredPath}`,
    page_referrer: referrer ? `${referrer.origin}${analyticsPath(referrer.pathname)}` : "",
    allow_google_signals: false,
    allow_ad_personalization_signals: false,
  };
  if (measuredTitle) params.page_title = measuredTitle;
  window.gtag("config", root.dataset.ga, params);
  if (location.hostname === "catchmeme.com" && location.protocol === "https:") {
    const tag = document.createElement("script");
    tag.async = true;
    tag.referrerPolicy = "origin";
    tag.src = "https://www.googletagmanager.com/gtag/js?id=" + encodeURIComponent(root.dataset.ga);
    document.head.append(tag);
  }
}

// lib/analytics.ts: GA4, and the events the server keeps for itself.
const DURABLE_EVENTS = new Set([
  "meme_view", "follow_click", "copy", "paywall_view", "share_click", "quiz_start",
  "quiz_complete", "traffic_source", "plus_weekly_brief_opened", "plus_weekly_brief_clicked",
]);

function sendDurable(event, params) {
  if (!measureVisits || !DURABLE_EVENTS.has(event)) return;
  try {
    const payload = JSON.stringify({ eventName: event, path: measuredPath, params });
    if (navigator.sendBeacon?.("/api/analytics/events", new Blob([payload], { type: "application/json" }))) return;
    fetch("/api/analytics/events", {
      method: "POST",
      body: payload,
      keepalive: true,
      headers: { "content-type": "application/json" },
    }).catch(() => undefined);
  } catch {
    /* analytics must not break the page */
  }
}

// PostHog Cloud (US), on the production host only: a pageview, a pageleave and
// the events track() gives GA. Nothing else is captured.
// EEA (with the EU's outermost regions), UK and Swiss time zones: PostHog
// stores nothing on those devices.
const EUROPEAN_ZONE =
  /^(Europe\/(Amsterdam|Athens|Belfast|Berlin|Bratislava|Brussels|Bucharest|Budapest|Busingen|Copenhagen|Dublin|Gibraltar|Guernsey|Helsinki|Isle_of_Man|Jersey|Lisbon|Ljubljana|London|Luxembourg|Madrid|Malta|Mariehamn|Nicosia|Oslo|Paris|Prague|Riga|Rome|Sofia|Stockholm|Tallinn|Vaduz|Vienna|Vilnius|Warsaw|Zagreb|Zurich)|Asia\/(Famagusta|Nicosia)|Atlantic\/(Azores|Canary|Madeira|Reykjavik)|Africa\/Ceuta|America\/(Cayenne|Guadeloupe|Marigot|Martinique)|Indian\/(Mayotte|Reunion)|Arctic\/Longyearbyen)$/;
let posthogWaiting = null; // what was tracked while the SDK is on its way
if (root.dataset.posthogKey && measureVisits && location.hostname === "catchmeme.com" && location.protocol === "https:") {
  posthogWaiting = [];
  const tag = document.createElement("script");
  tag.async = true;
  tag.crossOrigin = "anonymous";
  tag.referrerPolicy = "origin";
  tag.src = "https://us-assets.i.posthog.com/static/array.js";
  tag.onload = startPostHog;
  document.head.append(tag);
}

function startPostHog() {
  const waiting = posthogWaiting;
  posthogWaiting = null;
  if (!measureVisits) return;
  window.posthog.init(root.dataset.posthogKey, {
    api_host: root.dataset.posthogHost,
    persistence: EUROPEAN_ZONE.test(Intl.DateTimeFormat().resolvedOptions().timeZone) ? "memory" : "localStorage",
    person_profiles: "identified_only",
    autocapture: false,
    capture_pageview: false,
    capture_pageleave: true,
    capture_heatmaps: false,
    capture_dead_clicks: false,
    capture_exceptions: false,
    capture_performance: false,
    disable_session_recording: true,
    disable_surveys: true,
    disable_external_dependency_loading: true,
    advanced_disable_flags: true,
    save_campaign_params: false,
    before_send: cleanPostHogEvent,
  });
  for (const [event, params] of [["$pageview"], ...waiting]) capturePostHog(event, params);
}

function capturePostHog(event, params) {
  if (posthogWaiting) posthogWaiting.push([event, params]);
  // Sent at once: a followed link leaves the page before a batch would go.
  else window.posthog?.capture(event, params, { send_instantly: true });
}

// The last stop before an event leaves. The SDK holds URLs, and parts of their
// query strings, under many names: page, referrer, session entry, keyword.
function cleanPostHogEvent(event) {
  if (!measureVisits) return null;
  const { properties } = event;
  for (const key of Object.keys(properties)) {
    if (/keyword$|^\$session_entry_(?!url|host|pathname|referr)/.test(key)) delete properties[key];
    else if (/(url|referrer|pathname)$|^to$/.test(key)) {
      properties[key] = properties[key].split(/[?#]/, 1)[0].replace(/\/quiz\/r\/.*/, "/quiz/r");
    }
  }
  if (measuredTitle && properties.title) properties.title = measuredTitle;
  properties.app = "memecatch";
  properties.page_lang = root.lang;
  return event;
}

/** `track()`: `destination` is "both", "ga" (GA4 and PostHog) or "durable". */
function track(event, params, destination = "both") {
  if (!measureVisits) return;
  const eventParams = { ...(params ?? {}) };
  delete eventParams.query;
  try {
    if (destination !== "durable") {
      window.gtag?.("event", event, eventParams);
      capturePostHog(event, eventParams);
    }
  } catch {
    /* analytics must not break the page */
  }
  if (destination !== "ga") sendDurable(event, eventParams);
}

/** `whenGtagReady()`: runs `callback` once `gtag` exists, for about 6 s. */
function whenGtagReady(callback) {
  if (window.gtag) {
    callback();
    return;
  }
  let attempts = 0;
  const timer = setInterval(() => {
    attempts += 1;
    if (window.gtag) {
      clearInterval(timer);
      callback();
    } else if (attempts >= 40) {
      clearInterval(timer);
    }
  }, 150);
}

// lib/db/client.ts: the session is better-auth's, served by whichever server
// owns /api/auth today; one request serves every feature of the page.
let sessionRequest = null;
function currentUser() {
  sessionRequest ??= fetch("/api/auth/get-session", { credentials: "same-origin", cache: "no-store" })
    .then((response) => {
      if (!response.ok) return null;
      const plan = response.headers.get("x-memecatch-plan");
      if (plan === "free" || plan === "plus") root.dataset.plan = plan;
      return response.json();
    })
    .then((body) => body?.user ?? null)
    .catch(() => null);
  return sessionRequest;
}

/** lib/db/plan.ts: a query plan as the planner client posts it. */
function queryPlan(op, name, { fields = [{ kind: "star" }], filters = [], single = false, maybeSingle = false, args } = {}) {
  return {
    op,
    ...(op === "rpc" ? { fn: name } : { table: name }),
    fields,
    filters,
    orGroups: [],
    orders: [],
    limit: null,
    offset: null,
    single,
    maybeSingle,
    count: null,
    head: false,
    onConflict: null,
    ignoreDuplicates: false,
    returning: op === "select" || op === "rpc",
    ...(op === "rpc" ? { args } : {}),
  };
}

// app/api/db/query/route.ts answers `503 "database busy"` with Retry-After
// when six queries are already running in the process, before it runs this
// one. Sent again once after that wait: read as an error, a saved meme shows
// as not saved and a signed-in user has no nickname.
const BUSY_RETRY_MAX_SECONDS = 5;

/** POST /api/db/query: `{ data, error }`, or a network error in that shape. */
async function runPlan(plan, retried = false) {
  try {
    const response = await fetch("/api/db/query", {
      method: "POST",
      headers: { "content-type": "application/json" },
      credentials: "same-origin",
      body: JSON.stringify({ plan }),
    });
    const body = await response.json();
    if (response.status === 503 && body?.error?.message === "database busy" && !retried) {
      const wait = Math.min(Number(response.headers.get("retry-after")) || 1, BUSY_RETRY_MAX_SECONDS);
      await new Promise((resolve) => setTimeout(resolve, wait * 1000));
      return runPlan(plan, true);
    }
    return body;
  } catch {
    return { data: null, error: { message: "network" } };
  }
}

/** `db.from(table).select(columns).eq(column, value)`, `.single()` or `.maybeSingle()`. */
const selectOne = (table, columns, column, value, single) =>
  runPlan(queryPlan("select", table, {
    fields: columns.map((name) => ({ kind: "column", name })),
    filters: [{ column, op: "eq", value }],
    single,
    maybeSingle: !single,
  }));

/** `db.rpc(fn, args)`. */
const rpc = (fn, args) => runPlan(queryPlan("rpc", fn, { args }));

const FOCUSABLE = 'button:not([disabled]), a[href], input:not([disabled]), [tabindex]:not([tabindex="-1"])';

/**
 * A modal from a `<template>` of the frame, as login-gate.tsx and
 * pwa-install.tsx run theirs: focus moves into the panel, Tab stays inside,
 * Escape and every `[data-close]` close it, and focus returns to where it
 * was. Returns the dialog element and its `close`.
 */
function openModal(template, { lockScroll = false, onClose } = {}) {
  const dialog = template.content.firstElementChild.cloneNode(true);
  const panel = dialog.querySelector("[data-panel]");
  const returnTo = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const bodyStyle = { overflow: document.body.style.overflow, paddingRight: document.body.style.paddingRight };
  const onKey = (event) => {
    if (event.key === "Escape") {
      close();
      return;
    }
    if (event.key !== "Tab") return;
    const focusable = panel.querySelectorAll(FOCUSABLE);
    if (!focusable.length) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (event.shiftKey && (document.activeElement === first || document.activeElement === panel)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };
  function close() {
    if (!dialog.isConnected) return;
    document.removeEventListener("keydown", onKey);
    dialog.remove();
    if (lockScroll) Object.assign(document.body.style, bodyStyle);
    returnTo?.focus({ preventScroll: true });
    onClose?.();
  }
  dialog.addEventListener("click", (event) => {
    if (event.target.closest?.("[data-close]")) close();
  });
  document.addEventListener("keydown", onKey);
  if (lockScroll) {
    const scrollbar = innerWidth - root.clientWidth;
    if (scrollbar > 0) document.body.style.paddingRight = `${scrollbar}px`;
    document.body.style.overflow = "hidden";
  }
  document.body.append(dialog);
  panel.focus();
  return { dialog, close };
}

/**
 * One open disclosure at a time (the header menu, the account menu): its
 * panel is the `template[data-panel]` next to its button, in the document
 * only while open, as in the React components. A press outside its container
 * or Escape closes it, and Escape returns focus to its button.
 */
let openDisclosure = null;
const disclosurePanels = new WeakMap();
function disclosurePanel(button) {
  if (!disclosurePanels.has(button)) {
    const template = button.parentElement.querySelector(":scope > template[data-panel]");
    disclosurePanels.set(button, template.content.firstElementChild.cloneNode(true));
  }
  return disclosurePanels.get(button);
}
function setDisclosure(button, panel, open) {
  button.setAttribute("aria-expanded", String(open));
  if (open) button.after(panel);
  else panel.remove();
  if (open) {
    if (openDisclosure && openDisclosure.button !== button) {
      setDisclosure(openDisclosure.button, openDisclosure.panel, false);
    }
    openDisclosure = { button, panel };
  } else if (openDisclosure?.button === button) {
    openDisclosure = null;
  }
  button.dispatchEvent(new CustomEvent("disclosure", { detail: open }));
}
document.addEventListener("pointerdown", (event) => {
  if (openDisclosure && !openDisclosure.button.parentElement.contains(event.target)) {
    setDisclosure(openDisclosure.button, openDisclosure.panel, false);
  }
});
document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || !openDisclosure) return;
  const { button, panel } = openDisclosure;
  setDisclosure(button, panel, false);
  button.focus();
});

/**
 * `signInWithOAuth` of lib/db/client.ts: better-auth's social sign-in, which
 * answers the provider's URL to go to. Resolves false when there is none
 * (the provider is not set up, or the request failed).
 */
async function startSocialSignIn(provider, next) {
  try {
    const response = await fetch("/api/auth/sign-in/social", {
      method: "POST",
      headers: { "content-type": "application/json" },
      credentials: "same-origin",
      body: JSON.stringify({
        provider,
        callbackURL: `${location.origin}/auth/callback?next=${encodeURIComponent(next)}`,
        disableRedirect: true,
      }),
    });
    const body = await response.json().catch(() => null);
    if (!response.ok || !body?.url) return false;
    location.assign(body.url);
    return true;
  } catch {
    return false;
  }
}

/**
 * `LoginGate` (components/login-gate.tsx), the frame's `template[data-login-gate]`,
 * titled with the message of whatever opened it.
 */
function openLoginGate(title) {
  const template = document.querySelector("template[data-login-gate]");
  if (!template) return;
  const { dialog } = openModal(template, { lockScroll: true });
  dialog.querySelector("[data-title]").textContent = title;
  dialog.addEventListener("click", async (event) => {
    const provider = event.target.closest?.("[data-oauth]");
    if (!provider) return;
    // `signInWithOAuth` of lib/db/client.ts.
    const buttons = dialog.querySelectorAll("[data-oauth]");
    buttons.forEach((item) => (item.disabled = true));
    const fail = () => {
      buttons.forEach((item) => (item.disabled = false));
      dialog.querySelector("[data-notice]").textContent = `${provider.dataset.label} 로그인은 곧 열려요. 이메일로 시작해 주세요.`;
    };
    const next = new URL(dialog.querySelector('a[href^="/login"]').href).searchParams.get("next") ?? "/";
    if (!(await startSocialSignIn(provider.dataset.oauth, next))) fail();
  });
}

/**
 * A page's copy that follows the language switch (src/pages/account/copy.rs):
 * the frame fragment brings it as `page`, and each element marked with a dot
 * path takes its text from it, in the document and in its templates.
 * `document.pageCopy` keeps it for scripts that build text themselves; they
 * listen for `memecatch:page-copy`.
 */
function applyPageCopy(copy) {
  const at = (path) => path.split(".").reduce((node, key) => node?.[key], copy);
  const roots = [document, ...[...document.querySelectorAll("template")].map((template) => template.content)];
  for (const root of roots) {
    for (const element of root.querySelectorAll("[data-i18n]")) {
      const value = at(element.dataset.i18n);
      if (typeof value !== "string") continue;
      // The text after an icon: the last text node that is not blank.
      const last = [...element.childNodes].reverse().find((node) => node.nodeType === 3 && node.data.trim());
      if (last) last.data = value;
      else element.textContent = value;
    }
    for (const element of root.querySelectorAll("[data-i18n-lead]")) {
      const value = at(element.dataset.i18nLead);
      const first = [...element.childNodes].find((node) => node.nodeType === 3);
      if (typeof value === "string" && first) first.data = `${value} `;
    }
    for (const element of root.querySelectorAll("[data-i18n-placeholder]")) {
      const value = at(element.dataset.i18nPlaceholder);
      if (typeof value === "string") element.placeholder = value;
    }
    for (const element of root.querySelectorAll("[data-i18n-label]")) {
      const value = at(element.dataset.i18nLabel);
      if (typeof value === "string") element.setAttribute("aria-label", value);
    }
  }
}
document.addEventListener("memecatch:frame", (event) => {
  const copy = event.detail?.page;
  if (!copy) return;
  document.pageCopy = copy;
  applyPageCopy(copy);
  document.dispatchEvent(new CustomEvent("memecatch:page-copy", { detail: copy }));
});

/**
 * Work that reads the frame: run now, and again after the language switch
 * replaces the frame's parts (locale.js).
 */
const frameTasks = [];
function onFrame(task) {
  frameTasks.push(task);
  task();
}
function frameChanged() {
  openDisclosure = null;
  for (const task of frameTasks) task();
}
// What page bundles (assets/pages/*.js) use of the frame.
window.memecatch = Object.freeze({ track });
