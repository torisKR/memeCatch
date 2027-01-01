(() => {
"use strict";
const lib = {};
lib.attribution = (() => {
const DIRECT_SOURCE = "(direct)";
const NONE_MEDIUM = "(none)";
const MAX_PARAM_LENGTH = 100;
const IN_APP_SIGNATURES = [
    { token: "barcelona", app: "threads", source: "threads" },
    { token: "instagram", app: "instagram", source: "instagram" },
    { token: "kakaotalk", app: "kakaotalk", source: "kakaotalk" },
    { token: "kakaostory", app: "kakaostory", source: "kakaostory" },
    { token: "naver(inapp", app: "naver_app", source: "naver" },
    { token: "naversearchapp", app: "naver_app", source: "naver" },
    { token: "daumapps", app: "daum_app", source: "daum" },
    { token: "band/", app: "band", source: "band" },
    { token: "line/", app: "line", source: "line" },
    { token: "everytimeapp", app: "everytime", source: "everytime" },
    { token: "bytedancewebview", app: "tiktok", source: "tiktok" },
    { token: "musical_ly", app: "tiktok", source: "tiktok" },
    { token: "twitter for", app: "twitter", source: "x" },
    { token: "twitterandroid", app: "twitter", source: "x" },
    { token: "fban", app: "facebook", source: "facebook" },
    { token: "fb_iab", app: "facebook", source: "facebook" },
    { token: "fbav", app: "facebook", source: "facebook" },
];
function detectInAppBrowser(userAgent) {
    if (!userAgent)
        return null;
    const ua = userAgent.toLowerCase();
    for (const sig of IN_APP_SIGNATURES) {
        if (ua.includes(sig.token))
            return { app: sig.app, source: sig.source };
    }
    return null;
}
const SEARCH_ENGINES = [
    ["google.", "google"],
    ["naver.", "naver"],
    ["daum.", "daum"],
    ["bing.", "bing"],
    ["yahoo.", "yahoo"],
    ["duckduckgo.", "duckduckgo"],
    ["yandex.", "yandex"],
    ["baidu.", "baidu"],
    ["ecosia.", "ecosia"],
    ["kagi.", "kagi"],
    ["zum.com", "zum"],
    ["nate.com", "nate"],
    ["search.brave.com", "brave"],
    ["chatgpt.com", "chatgpt"],
    ["chat.openai.com", "chatgpt"],
    ["perplexity.ai", "perplexity"],
    ["claude.ai", "claude"],
    ["gemini.google.com", "gemini"],
    ["copilot.microsoft.com", "copilot"],
];
const SOCIAL_DOMAINS = [
    ["threads.com", "threads"],
    ["threads.net", "threads"],
    ["instagram.com", "instagram"],
    ["facebook.com", "facebook"],
    ["fb.com", "facebook"],
    ["twitter.com", "x"],
    ["x.com", "x"],
    ["t.co", "x"],
    ["tiktok.com", "tiktok"],
    ["youtube.com", "youtube"],
    ["youtu.be", "youtube"],
    ["reddit.com", "reddit"],
    ["linkedin.com", "linkedin"],
    ["pinterest.", "pinterest"],
    ["kakao.com", "kakaotalk"],
    ["kakaocdn.net", "kakaotalk"],
    ["band.us", "band"],
    ["line.me", "line"],
    ["discord.com", "discord"],
    ["t.me", "telegram"],
    ["telegram.org", "telegram"],
    ["dcinside.com", "dcinside"],
    ["fmkorea.com", "fmkorea"],
    ["theqoo.net", "theqoo"],
    ["ppomppu.co.kr", "ppomppu"],
    ["ruliweb.com", "ruliweb"],
    ["everytime.kr", "everytime"],
    ["clien.net", "clien"],
    ["inven.co.kr", "inven"],
];
function hostOf(url) {
    if (!url)
        return null;
    try {
        const host = new URL(url).hostname.toLowerCase();
        return host.replace(/^www\./, "") || null;
    }
    catch {
        return null;
    }
}
function classifyReferrerHost(referrerHost, selfHost) {
    if (!referrerHost)
        return null;
    if (selfHost &&
        (referrerHost === selfHost || referrerHost.endsWith(`.${selfHost}`))) {
        return null;
    }
    for (const [fragment, source] of SEARCH_ENGINES) {
        if (referrerHost.includes(fragment))
            return { source, medium: "organic" };
    }
    for (const [fragment, source] of SOCIAL_DOMAINS) {
        if (referrerHost.includes(fragment))
            return { source, medium: "social" };
    }
    return { source: referrerHost, medium: "referral" };
}
const CLICK_IDS = [
    ["gclid", "google", "cpc"],
    ["gbraid", "google", "cpc"],
    ["wbraid", "google", "cpc"],
    ["fbclid", "facebook", "social"],
    ["igshid", "instagram", "social"],
    ["ttclid", "tiktok", "cpc"],
    ["msclkid", "bing", "cpc"],
    ["twclid", "x", "social"],
];
function clean(value) {
    if (!value)
        return undefined;
    const trimmed = value.trim().slice(0, MAX_PARAM_LENGTH);
    if (!trimmed || /@|:\/\/|(?:\d[ .()+-]*){9}/.test(trimmed))
        return undefined;
    return trimmed.toLowerCase();
}
function parseUtm(search) {
    const params = typeof search === "string" ? new URLSearchParams(search) : search;
    const source = clean(params.get("utm_source")) ??
        clean(params.get("ref")) ??
        clean(params.get("source"));
    return {
        source,
        medium: clean(params.get("utm_medium")),
        campaign: clean(params.get("utm_campaign")),
        content: clean(params.get("utm_content")),
        term: clean(params.get("utm_term")),
    };
}
function parseClickId(search) {
    const params = typeof search === "string" ? new URLSearchParams(search) : search;
    for (const [param, source, medium] of CLICK_IDS) {
        if (params.get(param))
            return { source, medium };
    }
    return null;
}
function resolveAttribution(input) {
    const { search, referrer, userAgent, selfHost } = input;
    const inApp = detectInAppBrowser(userAgent);
    const referrerHost = hostOf(referrer);
    const utm = parseUtm(search);
    const base = {
        campaign: utm.campaign,
        content: utm.content,
        term: utm.term,
        referrerHost: referrerHost ?? undefined,
        inAppBrowser: inApp?.app,
    };
    if (utm.source) {
        return {
            ...base,
            source: utm.source,
            medium: utm.medium ?? (inApp ? "social" : "referral"),
            resolvedBy: "utm",
        };
    }
    const clickId = parseClickId(search);
    if (clickId) {
        return {
            ...base,
            source: clickId.source,
            medium: utm.medium ?? clickId.medium,
            resolvedBy: "click_id",
        };
    }
    if (inApp) {
        return {
            ...base,
            source: inApp.source,
            medium: utm.medium ?? "social",
            resolvedBy: "inapp",
        };
    }
    const normalizedSelf = selfHost
        ? selfHost.toLowerCase().replace(/^www\./, "")
        : null;
    const classified = classifyReferrerHost(referrerHost, normalizedSelf);
    if (classified) {
        return {
            ...base,
            source: classified.source,
            medium: utm.medium ?? classified.medium,
            resolvedBy: "referrer",
        };
    }
    return {
        ...base,
        source: DIRECT_SOURCE,
        medium: utm.medium ?? NONE_MEDIUM,
        resolvedBy: "direct",
    };
}
const SESSION_TIMEOUT_MS = 30 * 60 * 1000;
function decideTouches(input) {
    const { current, storedFirst, storedSession, now } = input;
    const isNewUser = !storedFirst;
    const firstTouch = storedFirst ?? { ...current, ts: now };
    const sessionExpired = !storedSession || now - storedSession.ts > SESSION_TIMEOUT_MS;
    const hasFreshSignal = current.resolvedBy !== "direct";
    const sessionTouch = sessionExpired || hasFreshSignal
        ? { ...current, ts: now }
        : { ...storedSession, ts: now };
    return { firstTouch, sessionTouch, sessionExpired, isNewUser };
}
function toEventParams(attribution, prefix = "") {
    const raw = {
        [`${prefix}source`]: attribution.source,
        [`${prefix}medium`]: attribution.medium,
        [`${prefix}campaign`]: attribution.campaign,
        [`${prefix}content`]: attribution.content,
        [`${prefix}term`]: attribution.term,
        [`${prefix}referrer_host`]: attribution.referrerHost,
        [`${prefix}in_app_browser`]: attribution.inAppBrowser,
        [`${prefix}resolved_by`]: attribution.resolvedBy,
    };
    const out = {};
    for (const [key, value] of Object.entries(raw)) {
        if (value)
            out[key] = value.slice(0, MAX_PARAM_LENGTH);
    }
    return out;
}
return { DIRECT_SOURCE, NONE_MEDIUM, detectInAppBrowser, hostOf, classifyReferrerHost, parseUtm, resolveAttribution, SESSION_TIMEOUT_MS, decideTouches, toEventParams };
})();
lib.scrollChrome = (() => {
const TOP_ALWAYS_SHOWN = 8;
const DELTA = 6;
function reduceScrollChrome(previousY, previous, nextY) {
    if (nextY <= TOP_ALWAYS_SHOWN)
        return "shown";
    const delta = nextY - previousY;
    if (delta > DELTA)
        return "hidden";
    if (delta < -DELTA)
        return "shown";
    return previous;
}
function attachScrollChrome(target, root, enabled = () => true) {
    let y = target.scrollY;
    let visibility = "shown";
    let settled;
    const publish = (next) => {
        visibility = next;
        root.dataset.chrome = next;
        if (typeof document === "undefined")
            return;
        const inert = next === "hidden";
        for (const element of document.querySelectorAll("[data-site-header], [data-site-bottom-nav]")) {
            element.toggleAttribute("inert", inert);
        }
    };
    const show = () => {
        clearTimeout(settled);
        y = target.scrollY;
        publish("shown");
    };
    const apply = () => {
        if (!enabled())
            return;
        const next = reduceScrollChrome(y, visibility, target.scrollY);
        y = next === "hidden" ? Math.max(y, target.scrollY) : Math.min(y, target.scrollY);
        if (next !== visibility) {
            y = target.scrollY;
            publish(next);
        }
        clearTimeout(settled);
        if (next === "hidden")
            settled = setTimeout(show, 1100);
    };
    target.addEventListener("scroll", apply, { passive: true });
    target.addEventListener("resize", show);
    if (typeof window !== "undefined")
        window.addEventListener("pageshow", show);
    show();
    return () => {
        target.removeEventListener("scroll", apply);
        target.removeEventListener("resize", show);
        if (typeof window !== "undefined")
            window.removeEventListener("pageshow", show);
        clearTimeout(settled);
    };
}
return { reduceScrollChrome, attachScrollChrome };
})();
lib.chatStream = (() => {
const MAX_RESPONSE_BYTES = 64 * 1024;
class MemeChatStreamError extends Error {
    constructor(error) {
        super("Meme chat response unavailable.");
        this.error = error;
        this.name = "MemeChatStreamError";
    }
}
function isRecord(value) {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}
function hasKeys(value, keys) {
    return Object.keys(value).length === keys.length
        && keys.every((key) => Object.prototype.hasOwnProperty.call(value, key));
}
function isProgress(value) {
    if (!isRecord(value))
        return false;
    if (value.stage === "found") {
        return hasKeys(value, ["stage", "count"])
            && typeof value.count === "number"
            && Number.isInteger(value.count)
            && value.count >= 0
            && value.count <= 4;
    }
    return hasKeys(value, ["stage"])
        && (value.stage === "reading" || value.stage === "searching" || value.stage === "answering");
}
function isChatError(value) {
    return value === "request_cancelled" || value === "request_timed_out" || value === "search_unavailable";
}
function checkCancellation(signal) {
    if (signal.aborted)
        throw new MemeChatStreamError("request_cancelled");
}
async function readBody(response, signal, onText) {
    if (!response.body)
        throw new MemeChatStreamError("search_unavailable");
    const reader = response.body.getReader();
    const decoder = new TextDecoder("utf-8", { fatal: true });
    let completed = false;
    let cancellationRequested = false;
    const cancel = () => {
        if (cancellationRequested)
            return;
        cancellationRequested = true;
        void reader.cancel().catch(() => { });
    };
    let rejectAbort;
    const aborted = new Promise((_, reject) => { rejectAbort = reject; });
    const onAbort = () => {
        cancel();
        rejectAbort(new MemeChatStreamError("request_cancelled"));
    };
    signal.addEventListener("abort", onAbort, { once: true });
    const consume = async () => {
        let bytes = 0;
        for (;;) {
            checkCancellation(signal);
            const chunk = await reader.read();
            checkCancellation(signal);
            if (chunk.done) {
                onText(decoder.decode());
                completed = true;
                return;
            }
            bytes += chunk.value.byteLength;
            if (bytes > MAX_RESPONSE_BYTES)
                throw new MemeChatStreamError("search_unavailable");
            onText(decoder.decode(chunk.value, { stream: true }));
        }
    };
    try {
        checkCancellation(signal);
        await Promise.race([consume(), aborted]);
    }
    finally {
        signal.removeEventListener("abort", onAbort);
        if (!completed)
            cancel();
        reader.releaseLock();
    }
}
async function readMemeChatResponse(response, { signal, onProgress }) {
    try {
        const contentType = response.headers.get("content-type")?.split(";", 1)[0].trim().toLowerCase();
        if (contentType !== "application/x-ndjson") {
            let json = "";
            await readBody(response, signal, (text) => { json += text; });
            checkCancellation(signal);
            return JSON.parse(json);
        }
        let pending = "";
        let terminal;
        const readLine = (line) => {
            checkCancellation(signal);
            if (terminal)
                throw new MemeChatStreamError("search_unavailable");
            const event = JSON.parse(line);
            if (!isRecord(event))
                throw new MemeChatStreamError("search_unavailable");
            if (event.type === "progress" && hasKeys(event, ["type", "progress"]) && isProgress(event.progress)) {
                try {
                    void Promise.resolve(onProgress(event.progress)).catch(() => { });
                }
                catch { }
            }
            else if (event.type === "result" && hasKeys(event, ["type", "result"])) {
                terminal = { type: "result", result: event.result };
            }
            else if (event.type === "error" && hasKeys(event, ["type", "error"]) && isChatError(event.error)) {
                terminal = { type: "error", error: event.error };
            }
            else {
                throw new MemeChatStreamError("search_unavailable");
            }
        };
        await readBody(response, signal, (text) => {
            pending += text;
            let newline = pending.indexOf("\n");
            while (newline >= 0) {
                readLine(pending.slice(0, newline));
                pending = pending.slice(newline + 1);
                newline = pending.indexOf("\n");
            }
        });
        if (pending.length)
            readLine(pending);
        checkCancellation(signal);
        if (!terminal)
            throw new MemeChatStreamError("search_unavailable");
        if (terminal.type === "error")
            throw new MemeChatStreamError(terminal.error);
        return terminal.result;
    }
    catch (error) {
        checkCancellation(signal);
        if (error instanceof MemeChatStreamError)
            throw error;
        throw new MemeChatStreamError("search_unavailable");
    }
}
return { MemeChatStreamError, readMemeChatResponse };
})();
lib.sourceLinks = (() => {
function cleanText(value) {
    return typeof value === "string" ? value.trim() : "";
}
function isPublicDisplaySource(source) {
    return source.hidden_from_public !== true;
}
function publicDisplaySources(sources) {
    return Array.isArray(sources) ? sources.filter(isPublicDisplaySource) : [];
}
function publicSourceUrl(value) {
    if (typeof value !== "string" || value.length > 2048 || /[\u0000-\u001f\u007f\\]/.test(value))
        return null;
    try {
        const url = new URL(value.trim());
        const host = url.hostname.toLowerCase().replace(/\.$/, "");
        if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password || url.port)
            return null;
        if (!host.includes('.') || /^[\d.]+$/.test(host) || host.includes(':') || host.startsWith('['))
            return null;
        if (['localhost', 'local', 'internal', 'invalid', 'test', 'example', 'onion', 'home.arpa'].some((suffix) => host === suffix || host.endsWith(`.${suffix}`)))
            return null;
        if (!host.split('.').every((label) => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(label)))
            return null;
        url.hostname = host;
        return url.href;
    }
    catch {
        return null;
    }
}
function sourceDocumentKey(url) {
    return url.split('#')[0];
}
function evidenceTimestamp(value, now = Date.now()) {
    const text = cleanText(value);
    const match = /^(\d{4})-(\d{2})-(\d{2})(?:T(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d{1,6})?(?:Z|[+-](?:0\d|1[0-4]):[0-5]\d))?$/.exec(text);
    if (!match)
        return null;
    const [year, month, day] = match.slice(1).map(Number);
    const calendar = new Date(Date.UTC(year, month - 1, day));
    if (calendar.getUTCFullYear() !== year || calendar.getUTCMonth() !== month - 1 || calendar.getUTCDate() !== day)
        return null;
    const time = Date.parse(text);
    return Number.isFinite(time) && time <= now ? text : null;
}
function citableSources(sources) {
    const seen = new Set();
    const out = [];
    for (const source of sources) {
        if (!isPublicDisplaySource(source))
            continue;
        const url = publicSourceUrl(source.source_url);
        const title = cleanText(source.title);
        if (!url || !title)
            continue;
        const key = sourceDocumentKey(url);
        if (seen.has(key))
            continue;
        seen.add(key);
        out.push({
            url,
            title,
            publisher: cleanText(source.creator_name) || cleanText(source.platform) || null,
            capturedAt: evidenceTimestamp(source.captured_at),
            isContext: isContextSourceUrl(url),
        });
    }
    return out;
}
function isContextSourceUrl(rawUrl) {
    try {
        const host = new URL(rawUrl ?? "").hostname.toLowerCase();
        return host === "namu.wiki" || host.endsWith(".wikipedia.org");
    }
    catch {
        return false;
    }
}
function summarizeEvidence(sources) {
    const seen = new Set();
    let primary = 0;
    let context = 0;
    let identifiedPrimary = 0;
    for (const source of sources) {
        if (!isPublicDisplaySource(source))
            continue;
        const url = publicSourceUrl(source.source_url);
        if (!url)
            continue;
        const key = sourceDocumentKey(url);
        if (seen.has(key))
            continue;
        seen.add(key);
        if (isContextSourceUrl(url)) {
            context += 1;
        }
        else {
            primary += 1;
            if (cleanText(source.title) || cleanText(source.creator_name)) {
                identifiedPrimary += 1;
            }
        }
    }
    return { total: seen.size, primary, context, identifiedPrimary };
}
function preferredSourceUrl(sources) {
    const urls = sources
        .filter(isPublicDisplaySource)
        .map((source) => publicSourceUrl(source.source_url))
        .filter((url) => Boolean(url));
    return urls.find((url) => !isContextSourceUrl(url)) ?? urls[0] ?? null;
}
function sourceLinksWithContent(sources, contents) {
    const seen = new Set();
    return [...contents.map((content) => ({ source_url: content.url, platform: content.platform })), ...sources]
        .flatMap((source) => {
        if (!isPublicDisplaySource(source))
            return [];
        const url = publicSourceUrl(source.source_url);
        if (!url)
            return [];
        const key = sourceDocumentKey(url);
        if (seen.has(key))
            return [];
        seen.add(key);
        return [{ ...source, source_url: url }];
    });
}
return { isPublicDisplaySource, publicDisplaySources, publicSourceUrl, evidenceTimestamp, citableSources, isContextSourceUrl, summarizeEvidence, preferredSourceUrl, sourceLinksWithContent };
})();
const root = document.documentElement;
const main = document.querySelector("main");
const storage = {
    get(area, key) {
        try {
            return window[area].getItem(key);
        }
        catch {
            return null;
        }
    },
    set(area, key, value) {
        try {
            window[area].setItem(key, value);
        }
        catch {
        }
    },
    remove(area, key) {
        try {
            window[area].removeItem(key);
        }
        catch {
        }
    },
};
const KEPT_MS = 24 * 60 * 60 * 1000;
const kept = {
    put(key, value) {
        storage.set("localStorage", key, JSON.stringify({ value, at: Date.now() }));
    },
    get(key) {
        try {
            const { value, at } = JSON.parse(storage.get("localStorage", key)) ?? {};
            return typeof value === "string" && Date.now() - at < KEPT_MS ? value : null;
        }
        catch {
            return null;
        }
    },
};
const SIGNUP_NEXT_KEY = "memecatch:signup-next";
const MEASUREMENT_OFF = "mc:measurement:off";
let measureVisits = storage.get("localStorage", MEASUREMENT_OFF) !== "1";
const preferences = document.querySelector("[data-measurement-prefs]");
function stopMeasurement() {
    measureVisits = false;
    if (root.dataset.posthogKey)
        forgetPostHog(root.dataset.posthogKey);
    storage.remove("localStorage", "mc:attr:first");
    storage.remove("sessionStorage", "mc:attr:session");
}
function forgetPostHog(token) {
    window.posthog?.stopSessionRecording?.();
    window.posthog?.opt_out_capturing?.();
    window.posthog?.set_config?.({ disable_persistence: true });
    for (const area of ["localStorage", "sessionStorage"]) {
        try {
            for (const key of Object.keys(window[area])) {
                if (key.includes(token) || /^(seenSurvey_|inProgressSurvey_|lastSeenSurveyDate$|ph_product_tour)/.test(key)) {
                    window[area].removeItem(key);
                }
            }
        }
        catch {
        }
    }
}
if (!measureVisits)
    stopMeasurement();
window.addEventListener("storage", (event) => {
    if (event.key !== MEASUREMENT_OFF || event.newValue !== "1")
        return;
    stopMeasurement();
    if (preferences)
        location.reload();
});
if (preferences) {
    const button = preferences.querySelector("[data-measurement-toggle]");
    const status = preferences.querySelector('[role="status"]');
    const [turnOff, turnOn, isOn, isOff, offHereOnly, cannotResume] = preferences.closest("[lang]")?.lang === "en"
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
        }
        else {
            storage.remove("localStorage", MEASUREMENT_OFF);
            if (storage.get("localStorage", MEASUREMENT_OFF) === "1") {
                status.textContent = cannotResume;
            }
            else
                location.reload();
        }
    });
}
function analyticsPath(path) {
    return path.startsWith("/quiz/r/") ? "/quiz/r" : path;
}
const measuredPath = analyticsPath(location.pathname);
const measuredTitle = measuredPath === "/quiz/r" ? "밈력고사 친구 도전" : /(?:^|\/)search$/.test(measuredPath) ? "밈 검색" : null;
const DURABLE_EVENTS = new Set([
    "meme_view", "follow_click", "copy", "paywall_view", "share_click", "quiz_start",
    "quiz_complete", "traffic_source", "plus_weekly_brief_opened", "plus_weekly_brief_clicked",
]);
function sendDurable(event, params) {
    if (!measureVisits || !DURABLE_EVENTS.has(event))
        return;
    try {
        const payload = JSON.stringify({ eventName: event, path: measuredPath, params });
        if (navigator.sendBeacon?.("/api/analytics/events", new Blob([payload], { type: "application/json" })))
            return;
        fetch("/api/analytics/events", {
            method: "POST",
            body: payload,
            keepalive: true,
            headers: { "content-type": "application/json" },
        }).catch(() => undefined);
    }
    catch {
    }
}
const EUROPEAN_ZONE = /^(Europe\/(Amsterdam|Athens|Belfast|Berlin|Bratislava|Brussels|Bucharest|Budapest|Busingen|Copenhagen|Dublin|Gibraltar|Guernsey|Helsinki|Isle_of_Man|Jersey|Lisbon|Ljubljana|London|Luxembourg|Madrid|Malta|Mariehamn|Nicosia|Oslo|Paris|Prague|Riga|Rome|Sofia|Stockholm|Tallinn|Vaduz|Vienna|Vilnius|Warsaw|Zagreb|Zurich)|Asia\/(Famagusta|Nicosia)|Atlantic\/(Azores|Canary|Madeira|Reykjavik)|Africa\/Ceuta|America\/(Cayenne|Guadeloupe|Marigot|Martinique)|Indian\/(Mayotte|Reunion)|Arctic\/Longyearbyen)$/;
const PRIVATE_ATTRIBUTES = ["data-search-page", "data-search-box", "data-explore-grid", "data-quiz", "data-copy", "data-plan"];
const cleanUrls = (text) => text
    .replace(/(https?:\/\/[^\s"'?#]*)[?#][^\s"']*/g, "$1")
    .replace(/(^|[\s"'=(])(\/[^\s"'?#]*)[?#][^\s"']*/g, "$1$2")
    .replace(/(^|=")\?[^\s"']*/g, "$1")
    .replace(/\/(quiz\/r|og\/quiz)\/[^\s"'?#]*/g, "/$1");
function cleanValue(value) {
    if (typeof value === "string")
        return cleanUrls(value);
    if (Array.isArray(value))
        return value.map(cleanValue);
    if (value === null || typeof value !== "object" || value instanceof Date)
        return value;
    const cleaned = {};
    for (const [key, item] of Object.entries(value)) {
        if (/keyword$|^\$session_entry_(?!url|host|pathname|referr)/.test(key))
            continue;
        const name = cleanUrls(key);
        cleaned[name] = Array.isArray(cleaned[name]) ? cleaned[name].concat(cleanValue(item)) : cleanValue(item);
    }
    return cleaned;
}
let posthogWaiting = null;
let posthogClient = null;
const posthogSetup = [];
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
function withPostHog(setup) {
    posthogSetup.push(setup);
    if (posthogClient)
        setup(posthogClient);
}
let accountId;
function identifyAccount() {
    if (!measureVisits || !posthogClient || accountId === undefined)
        return;
    if (accountId)
        posthogClient.identify(accountId);
    else if (posthogClient.get_property("$user_id")) {
        posthogClient.reset();
        for (const setup of posthogSetup)
            setup(posthogClient);
    }
}
function startPostHog() {
    const waiting = posthogWaiting;
    posthogWaiting = null;
    if (!measureVisits)
        return;
    const european = EUROPEAN_ZONE.test(Intl.DateTimeFormat().resolvedOptions().timeZone);
    const typedInAddress = location.search !== "" || /^\/(auth|explore|my|onboarding|quiz|reset-password)(\/|$)|\/search$/.test(location.pathname);
    window.posthog.init(root.dataset.posthogKey, {
        api_host: root.dataset.posthogHost,
        persistence: european ? "memory" : "localStorage",
        person_profiles: "identified_only",
        capture_pageview: false,
        capture_pageleave: true,
        autocapture: { element_attribute_ignorelist: PRIVATE_ATTRIBUTES },
        capture_heatmaps: true,
        capture_dead_clicks: { element_attribute_ignorelist: PRIVATE_ATTRIBUTES },
        capture_exceptions: true,
        capture_performance: { web_vitals: true, network_timing: true },
        disable_web_experiments: false,
        disable_session_recording: european,
        disable_surveys: european,
        disable_product_tours: european,
        disable_conversations: european || typedInAddress,
        session_recording: {
            maskAllInputs: true,
            captureCanvas: { recordCanvas: false },
            recordHeaders: false,
            recordBody: false,
            maskAttributeFn: (name, value) => {
                if (PRIVATE_ATTRIBUTES.includes(name))
                    return "";
                return /^(src|srcset|poster|style)$/.test(name) ? value : cleanUrls(value);
            },
            maskCapturedNetworkRequestFn: (request) => ({
                ...request,
                name: request.name && cleanUrls(request.name),
                requestHeaders: undefined,
                requestBody: undefined,
                responseHeaders: undefined,
                responseBody: undefined,
            }),
        },
        save_campaign_params: false,
        mask_personal_data_properties: true,
        custom_personal_data_properties: ["q", "name", "next", "token", "code", "state", "email"],
        save_referrer: false,
        disable_capture_url_hashes: true,
        before_send: cleanPostHogEvent,
    });
    window.posthog.unregister("$initial_person_info");
    posthogClient = window.posthog;
    identifyAccount();
    for (const setup of posthogSetup)
        setup(posthogClient);
    for (const [event, params] of [["$pageview"], ...waiting])
        capturePostHog(event, params);
}
function capturePostHog(event, params) {
    if (posthogWaiting)
        posthogWaiting.push([event, params]);
    else
        window.posthog?.capture(event, params, { send_instantly: true });
}
function cleanPostHogEvent(event) {
    if (!measureVisits)
        return null;
    const { $snapshot_data: snapshot, ...rest } = event.properties;
    const properties = cleanValue(rest);
    if (snapshot === undefined) {
        const referrer = document.referrer && new URL(document.referrer);
        properties.$referrer ?? (properties.$referrer = referrer ? cleanUrls(referrer.href) : "$direct");
        properties.$referring_domain ?? (properties.$referring_domain = referrer ? referrer.host : "$direct");
    }
    else
        properties.$snapshot_data = snapshot;
    if (measuredTitle && properties.title)
        properties.title = measuredTitle;
    properties.app = "memecatch";
    properties.page_lang = root.lang;
    event.properties = properties;
    if (event.$set)
        event.$set = cleanValue(event.$set);
    if (event.$set_once)
        event.$set_once = cleanValue(event.$set_once);
    return event;
}
function track(event, params) {
    if (!measureVisits)
        return;
    const eventParams = { ...(params ?? {}) };
    delete eventParams.query;
    try {
        capturePostHog(event, eventParams);
    }
    catch {
    }
    sendDurable(event, eventParams);
}
let sessionRequest = null;
function currentUser() {
    let answered = false;
    sessionRequest ?? (sessionRequest = fetch("/api/auth/get-session", { credentials: "same-origin", cache: "no-store" })
        .then((response) => {
        if (!response.ok)
            return null;
        answered = true;
        const plan = response.headers.get("x-memecatch-plan");
        if (plan === "free" || plan === "plus")
            root.dataset.plan = plan;
        return response.json();
    })
        .then((body) => {
        const user = body?.user ?? null;
        if (answered) {
            accountId = user?.id ?? null;
            try {
                identifyAccount();
            }
            catch {
            }
        }
        return user;
    })
        .catch(() => null));
    return sessionRequest;
}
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
const BUSY_RETRY_MAX_SECONDS = 5;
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
    }
    catch {
        return { data: null, error: { message: "network" } };
    }
}
const selectOne = (table, columns, column, value, single) => runPlan(queryPlan("select", table, {
    fields: columns.map((name) => ({ kind: "column", name })),
    filters: [{ column, op: "eq", value }],
    single,
    maybeSingle: !single,
}));
const rpc = (fn, args) => runPlan(queryPlan("rpc", fn, { args }));
const FOCUSABLE = 'button:not([disabled]), a[href], input:not([disabled]), [tabindex]:not([tabindex="-1"])';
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
        if (event.key !== "Tab")
            return;
        const focusable = panel.querySelectorAll(FOCUSABLE);
        if (!focusable.length)
            return;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (event.shiftKey && (document.activeElement === first || document.activeElement === panel)) {
            event.preventDefault();
            last.focus();
        }
        else if (!event.shiftKey && document.activeElement === last) {
            event.preventDefault();
            first.focus();
        }
    };
    function close() {
        if (!dialog.isConnected)
            return;
        document.removeEventListener("keydown", onKey);
        dialog.remove();
        if (lockScroll)
            Object.assign(document.body.style, bodyStyle);
        returnTo?.focus({ preventScroll: true });
        onClose?.();
    }
    dialog.addEventListener("click", (event) => {
        if (event.target.closest?.("[data-close]"))
            close();
    });
    document.addEventListener("keydown", onKey);
    if (lockScroll) {
        const scrollbar = innerWidth - root.clientWidth;
        if (scrollbar > 0)
            document.body.style.paddingRight = `${scrollbar}px`;
        document.body.style.overflow = "hidden";
    }
    document.body.append(dialog);
    panel.focus();
    return { dialog, close };
}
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
    if (open)
        button.after(panel);
    else
        panel.remove();
    if (open) {
        if (openDisclosure && openDisclosure.button !== button) {
            setDisclosure(openDisclosure.button, openDisclosure.panel, false);
        }
        openDisclosure = { button, panel };
    }
    else if (openDisclosure?.button === button) {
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
    if (event.key !== "Escape" || !openDisclosure)
        return;
    const { button, panel } = openDisclosure;
    setDisclosure(button, panel, false);
    button.focus();
});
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
        if (!response.ok || !body?.url)
            return false;
        location.assign(body.url);
        return true;
    }
    catch {
        return false;
    }
}
function openLoginGate(title) {
    const template = document.querySelector("template[data-login-gate]");
    if (!template)
        return;
    const { dialog } = openModal(template, { lockScroll: true });
    dialog.querySelector("[data-title]").textContent = title;
    dialog.addEventListener("click", async (event) => {
        const provider = event.target.closest?.("[data-oauth]");
        if (!provider)
            return;
        const buttons = dialog.querySelectorAll("[data-oauth]");
        buttons.forEach((item) => (item.disabled = true));
        const fail = () => {
            buttons.forEach((item) => (item.disabled = false));
            dialog.querySelector("[data-notice]").textContent = `${provider.dataset.label} 로그인은 곧 열려요. 이메일로 시작해 주세요.`;
        };
        const next = new URL(dialog.querySelector('a[href^="/login"]').href).searchParams.get("next") ?? "/";
        if (!(await startSocialSignIn(provider.dataset.oauth, next)))
            fail();
    });
}
function applyPageCopy(copy) {
    const at = (path) => path.split(".").reduce((node, key) => node?.[key], copy);
    const roots = [document, ...[...document.querySelectorAll("template")].map((template) => template.content)];
    for (const root of roots) {
        for (const element of root.querySelectorAll("[data-i18n]")) {
            const value = at(element.dataset.i18n);
            if (typeof value !== "string")
                continue;
            const last = [...element.childNodes].reverse().find((node) => node.nodeType === 3 && node.data.trim());
            if (last)
                last.data = value;
            else
                element.textContent = value;
        }
        for (const element of root.querySelectorAll("[data-i18n-lead]")) {
            const value = at(element.dataset.i18nLead);
            const first = [...element.childNodes].find((node) => node.nodeType === 3);
            if (typeof value === "string" && first)
                first.data = `${value} `;
        }
        for (const element of root.querySelectorAll("[data-i18n-placeholder]")) {
            const value = at(element.dataset.i18nPlaceholder);
            if (typeof value === "string")
                element.placeholder = value;
        }
        for (const element of root.querySelectorAll("[data-i18n-label]")) {
            const value = at(element.dataset.i18nLabel);
            if (typeof value === "string")
                element.setAttribute("aria-label", value);
        }
    }
}
document.addEventListener("memecatch:frame", (event) => {
    const copy = event.detail?.page;
    if (!copy)
        return;
    document.pageCopy = copy;
    applyPageCopy(copy);
    document.dispatchEvent(new CustomEvent("memecatch:page-copy", { detail: copy }));
});
const frameTasks = [];
function onFrame(task) {
    frameTasks.push(task);
    task();
}
function frameChanged() {
    openDisclosure = null;
    for (const task of frameTasks)
        task();
}
window.memecatch = Object.freeze({ track });
function observeAdSlots() {
    const slots = [...document.querySelectorAll("main .ad-slot > ins.adsbygoogle")];
    if (!slots.length || !("IntersectionObserver" in window))
        return;
    const observer = new IntersectionObserver((entries) => {
        for (const entry of entries) {
            if (!entry.isIntersecting || document.visibilityState !== "visible")
                continue;
            const ins = entry.target;
            const slot = ins.parentElement;
            observer.unobserve(ins);
            ins.dataset.adRequested = "";
            const status = new MutationObserver(() => {
                if (ins.dataset.adStatus === "unfilled" && slot.getBoundingClientRect().top >= window.innerHeight) {
                    slot.dataset.adCollapsed = "";
                }
                if (ins.dataset.adStatus === "filled")
                    delete slot.dataset.adCollapsed;
            });
            status.observe(ins, { attributes: true, attributeFilter: ["data-ad-status"] });
            (window.adsbygoogle || (window.adsbygoogle = [])).push({});
        }
    }, { rootMargin: "0px" });
    for (const ins of slots)
        observer.observe(ins);
    document.addEventListener("visibilitychange", () => {
        if (document.visibilityState !== "visible")
            return;
        for (const ins of slots) {
            if (ins.dataset.adRequested !== undefined)
                continue;
            observer.unobserve(ins);
            observer.observe(ins);
        }
    });
}
function connectConsentSettings() {
    const item = document.querySelector("[data-consent-link]");
    const button = item?.querySelector("button");
    if (!button)
        return;
    const fc = (window.googlefc || (window.googlefc = {}));
    (fc.callbackQueue || (fc.callbackQueue = [])).push({
        CONSENT_API_READY: () => {
            if (typeof window.__tcfapi !== "function")
                return;
            window.__tcfapi("addEventListener", 0, (tc, ok) => {
                item.hidden = !(ok && tc?.gdprApplies === true &&
                    typeof window.googlefc?.showRevocationMessage === "function");
            });
        },
    });
    button.addEventListener("click", () => {
        if (!item.hidden)
            window.googlefc?.showRevocationMessage?.();
    });
}
const adsClient = root.dataset.ads;
const liveHost = location.protocol === "https:" && !location.port &&
    (location.hostname === "catchmeme.com" || location.hostname === "www.catchmeme.com");
function adContextAllowed() {
    if (!adsClient || !liveHost || root.dataset.plan !== "free" || window.top !== window.self)
        return false;
    if (location.search || (location.hash && !/^#(?:guide-part-\d+|guide-references|item-\d+|weekly-sources|work-(?:question|intro|memes)|meme-[a-z-]+)$/.test(location.hash)))
        return false;
    if (document.referrer) {
        try {
            const ref = new URL(document.referrer);
            if (ref.search || ref.hash || ref.pathname.startsWith("/quiz/r/"))
                return false;
        }
        catch {
            return false;
        }
    }
    return true;
}
currentUser().then(() => {
    const skip = () => {
        for (const slot of document.querySelectorAll("main .ad-slot"))
            slot.remove();
    };
    if (!adContextAllowed())
        return skip();
    const startAds = () => {
        if (!adContextAllowed())
            return skip();
        if (document.visibilityState !== "visible") {
            document.addEventListener("visibilitychange", startAds, { once: true });
            return;
        }
        if (document.getElementById("adsense"))
            return;
        connectConsentSettings();
        const loader = document.createElement("script");
        loader.id = "adsense";
        loader.async = true;
        loader.crossOrigin = "anonymous";
        loader.src = `https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=${encodeURIComponent(adsClient)}`;
        loader.addEventListener("load", observeAdSlots, { once: true });
        document.head.append(loader);
    };
    if (document.readyState === "complete")
        startAds();
    else
        window.addEventListener("load", startAds, { once: true });
});
const COPIED_MS = 2000;
if (document.querySelector("[data-plus-waiting]")) {
    const PLUS_CHECK_MS = 3000;
    const PLUS_CHECKS = 40;
    let checks = 0;
    const checkPlus = async () => {
        const answer = await fetch("/api/plus/status", { cache: "no-store" })
            .then((response) => (response.ok ? response.json() : null))
            .catch(() => null);
        if (answer?.plus)
            location.replace("/plus?paid=1");
        else if ((checks += 1) < PLUS_CHECKS)
            setTimeout(checkPlus, PLUS_CHECK_MS);
        else {
            document.querySelector("[data-plus-checking]").hidden = true;
            for (const late of document.querySelectorAll("[data-plus-late]"))
                late.hidden = false;
        }
    };
    setTimeout(checkPlus, PLUS_CHECK_MS);
}
const PLUS_FROM_KEY = "memecatch:plus-from";
document.addEventListener("click", (event) => {
    if (event.target instanceof Element && event.target.closest("[data-plus-from]"))
        kept.put(PLUS_FROM_KEY, location.pathname);
});
const plusBack = document.querySelector("[data-plus-back]");
const plusFrom = plusBack ? kept.get(PLUS_FROM_KEY) : null;
if (plusFrom && /^\/memes\/[^/?#\\]+$/.test(plusFrom)) {
    plusBack.href = plusFrom;
    plusBack.textContent = "보던 밈으로 돌아가 저장하기";
    plusBack.addEventListener("click", () => storage.remove("localStorage", PLUS_FROM_KEY));
}
document.querySelector("[data-plus-compare]")?.addEventListener("change", (event) => {
    event.currentTarget.dataset.plusCompare = "used";
}, { once: true });
const viewedMemeId = main?.dataset.memeId;
if (viewedMemeId && measureVisits) {
    track("meme_view", { meme_id: viewedMemeId });
    fetch("/api/memes/view", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ memeId: viewedMemeId }),
        keepalive: true,
    }).catch(() => { });
}
if (viewedMemeId) {
    try {
        const recent = JSON.parse(storage.get("localStorage", "mc_recent_memes") || "[]");
        storage.set("localStorage", "mc_recent_memes", JSON.stringify([viewedMemeId, ...recent.filter((id) => id !== viewedMemeId)].slice(0, 6)));
    }
    catch {
    }
}
const flash = (element, attribute) => {
    element.setAttribute(attribute, "");
    setTimeout(() => element.removeAttribute(attribute), COPIED_MS);
};
document.addEventListener("click", async (event) => {
    const target = event.target instanceof Element ? event.target : null;
    const copy = target?.closest("[data-copy]");
    if (copy) {
        event.preventDefault();
        try {
            await navigator.clipboard.writeText(copy.dataset.copy);
            const feedback = copy.closest("[data-reply-id]")?.querySelector("[data-reply-status]");
            if (feedback) {
                feedback.classList.add("sr-only");
                feedback.textContent = copy.dataset.replyFormat === "plain" ? "평소 말투를 복사했어요." : "밈 답장을 복사했어요.";
            }
            const reply = copy.closest("[data-reply-id]");
            track("copy", reply ? {
                meme_id: reply.dataset.replyId,
                method: "clipboard",
                surface: reply.closest("[data-reply-picker]") ? "reply_picker" : "reply_article",
                format: copy.dataset.replyFormat,
            } : { meme_id: viewedMemeId, method: "clipboard" });
            navigator.vibrate?.(15);
            flash(copy, "data-copied");
        }
        catch {
            const feedback = copy.closest("[data-reply-id]")?.querySelector("[data-reply-status]");
            if (feedback) {
                feedback.classList.remove("sr-only");
                feedback.textContent = "복사할 수 없어요. 문장을 직접 선택해 주세요.";
            }
        }
        return;
    }
    const share = target?.closest("[data-share]");
    if (share) {
        const path = share.dataset.share;
        const method = navigator.share ? "native" : "link";
        const url = `${location.origin}${path}?utm_source=share&utm_medium=${method}`;
        track("share_click", { method, to: path });
        try {
            if (navigator.share) {
                await navigator.share({ title: `${share.dataset.shareTitle} — ${share.dataset.shareSite ?? "밈캐치"}`, url });
                return;
            }
            await navigator.clipboard.writeText(url);
            const status = share.nextElementSibling;
            if (status)
                status.textContent = share.dataset.shareCopied ?? "링크가 복사되었어요.";
            setTimeout(() => status && (status.textContent = ""), COPIED_MS);
        }
        catch {
        }
        return;
    }
    const step = target?.closest("[data-context-nav]");
    if (step)
        track("context_nav", { dir: step.dataset.contextNav, ctx: step.dataset.context });
    const link = target?.closest("a");
    const block = link?.closest("[data-track]");
    if (block) {
        const { trackShortId, trackFrom, trackPlatform } = block.dataset;
        track(block.dataset.track, {
            short_id: trackShortId,
            ...(trackFrom === undefined ? {} : { from: trackFrom }),
            ...(trackPlatform === undefined ? {} : { platform: trackPlatform }),
            to: link.getAttribute("href") ?? "",
        });
    }
});
if (measureVisits) {
    const FIRST_TOUCH_KEY = "mc:attr:first";
    const SESSION_TOUCH_KEY = "mc:attr:session";
    const readTouch = (area, key) => {
        try {
            const parsed = JSON.parse(storage.get(area, key) ?? "null");
            return parsed && typeof parsed.source === "string" ? parsed : null;
        }
        catch {
            return null;
        }
    };
    const { resolveAttribution, decideTouches, toEventParams } = lib.attribution;
    const current = resolveAttribution({
        search: location.search,
        referrer: document.referrer,
        userAgent: navigator.userAgent,
        selfHost: location.hostname,
    });
    const { firstTouch, sessionTouch, sessionExpired, isNewUser } = decideTouches({
        current,
        storedFirst: readTouch("localStorage", FIRST_TOUCH_KEY),
        storedSession: readTouch("sessionStorage", SESSION_TOUCH_KEY),
        now: Date.now(),
    });
    if (isNewUser)
        storage.set("localStorage", FIRST_TOUCH_KEY, JSON.stringify(firstTouch));
    storage.set("sessionStorage", SESSION_TOUCH_KEY, JSON.stringify(sessionTouch));
    const acquisition = {
        ...toEventParams(sessionTouch),
        ...toEventParams(firstTouch, "first_"),
        landing_page: measuredPath.slice(0, 100),
        is_returning: isNewUser ? "false" : "true",
    };
    if (sessionExpired)
        track("traffic_source", acquisition);
    withPostHog((posthog) => posthog.register_for_session({
        ...toEventParams(sessionTouch, "session_"),
        ...toEventParams(firstTouch, "first_"),
    }));
}
document.addEventListener("click", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    const button = target?.closest("[data-menu] > button");
    if (button) {
        setDisclosure(button, disclosurePanel(button), button.getAttribute("aria-expanded") !== "true");
        return;
    }
    if (target?.closest("[data-random-meme]"))
        track("random_meme");
});
document.addEventListener("disclosure", (event) => {
    const button = event.target;
    if (!button.closest?.("[data-menu]"))
        return;
    button.classList.toggle("bg-surface-2", event.detail);
    button.classList.toggle("hover:bg-surface-2", !event.detail);
}, true);
{
    const LOCALE_COOKIE = "memecatch_locale";
    const DESTINATION_KEY = "memecatch:locale-destination";
    const persist = (code, destination) => {
        document.cookie = `${LOCALE_COOKIE}=${code}; Path=/; Max-Age=31536000; SameSite=Lax`;
        storage.set("localStorage", LOCALE_COOKIE, code);
        if (destination && destination !== location.pathname) {
            storage.set("sessionStorage", DESTINATION_KEY, JSON.stringify({ locale: code, path: destination, at: Date.now() }));
        }
    };
    const swapFrame = async (code) => {
        const path = `${location.pathname}${location.search}`;
        const response = await fetch(`/_axum/frame/${encodeURIComponent(code)}?path=${encodeURIComponent(path)}`);
        if (!response.ok)
            throw new Error(`frame ${response.status}`);
        const frame = await response.json();
        root.lang = frame.lang;
        root.dir = frame.dir;
        for (const [name, html] of Object.entries(frame.parts)) {
            const part = document.querySelector(`[data-frame="${name}"]`);
            if (part)
                part.outerHTML = html;
        }
        for (const button of document.querySelectorAll("[data-save-meme]")) {
            button.dataset.saveCopy = JSON.stringify(frame.save);
        }
        for (const button of document.querySelectorAll("[data-export]")) {
            button.dataset.exportCopy = JSON.stringify(frame.export);
            button.dataset.exportLocale = frame.locale;
        }
        frameChanged();
        document.dispatchEvent(new CustomEvent("memecatch:frame", { detail: frame }));
        document.querySelector("[data-locale-select]")?.focus();
    };
    document.addEventListener("click", (event) => {
        if (event.target instanceof Element && event.target.closest('a[hreflang|="en"][href="/"]')) {
            persist("en", "/");
        }
    });
    document.addEventListener("change", (event) => {
        const select = event.target instanceof Element ? event.target.closest("[data-locale-select]") : null;
        if (!select)
            return;
        const code = select.value;
        const destination = select.selectedOptions[0]?.dataset.dest;
        persist(code, destination && new URL(destination, location.href).pathname);
        if (destination) {
            location.assign(destination);
            return;
        }
        swapFrame(code).catch(() => location.reload());
    });
}
{
    const AUTH_HINT_KEY = "mc_auth_nick";
    let nickname = null;
    const render = (nick) => {
        const slot = document.querySelector("[data-account]");
        if (!slot)
            return;
        slot.querySelector("[data-account-root]")?.remove();
        const login = slot.querySelector("[data-account-login]");
        login.hidden = Boolean(nick);
        if (!nick)
            return;
        const template = slot.querySelector("template[data-account-menu]");
        const menu = template.content.firstElementChild.cloneNode(true);
        menu.dataset.accountRoot = "";
        const button = menu.querySelector("button");
        button.setAttribute("aria-label", `${nick} · ${template.dataset.label}`);
        menu.querySelector("[data-initial]").textContent = Array.from(nick.trim())[0]?.toUpperCase() ?? "?";
        const panel = disclosurePanel(button);
        panel.querySelector("[data-nickname]").textContent = nick;
        const plan = root.dataset.plan;
        if (plan === "plus")
            button.setAttribute("aria-label", `${nick} · Plus · ${template.dataset.label}`);
        const link = panel.querySelector('a[href="/plus"]');
        if (link && plan) {
            panel.querySelector("[data-greeting]").textContent = plan === "plus" ? "Plus · 광고와 워터마크 없음" : "일반 · 무료 이용 중";
            link.textContent = plan === "plus" ? "Plus 구독 관리" : "Plus 혜택 보기";
        }
        slot.append(menu);
    };
    const load = async () => {
        const user = await currentUser();
        if (!user) {
            nickname = "";
            storage.remove("localStorage", AUTH_HINT_KEY);
        }
        else {
            const { data } = await selectOne("profiles", ["nickname"], "id", user.id, true);
            nickname = data?.nickname ?? "밈러";
            storage.set("localStorage", AUTH_HINT_KEY, nickname);
        }
        render(nickname);
    };
    onFrame(() => {
        if (nickname !== null) {
            render(nickname);
            return;
        }
        const hint = storage.get("localStorage", AUTH_HINT_KEY);
        if (hint)
            render(hint);
        load();
    });
    document.addEventListener("click", async (event) => {
        const target = event.target instanceof Element ? event.target : null;
        const button = target?.closest("[data-account-root] > button");
        if (button) {
            const panel = disclosurePanel(button);
            const open = button.getAttribute("aria-expanded") !== "true";
            setDisclosure(button, panel, open);
            if (open)
                panel.querySelector('[role="menuitem"]')?.focus();
            return;
        }
        if (!target?.closest("[data-sign-out]"))
            return;
        try {
            await fetch("/api/auth/sign-out", {
                method: "POST",
                headers: { "content-type": "application/json" },
                credentials: "same-origin",
                body: "{}",
            });
        }
        catch {
        }
        storage.remove("localStorage", AUTH_HINT_KEY);
        location.assign("/");
    });
}
{
    const SAVE_INTENT_KEY = "memecatch:save-intents:v1";
    const SAVE_INTENT_TTL_MS = 7 * 24 * 60 * 60 * 1000;
    const SAVE_INTENT_LIMIT = 10;
    const NOTICE_MS = 2500;
    const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
    const readIntents = (now = Date.now()) => {
        try {
            const value = JSON.parse(storage.get("localStorage", SAVE_INTENT_KEY) ?? "[]");
            if (!Array.isArray(value))
                return [];
            const kept = new Map();
            for (const item of value) {
                if (item && typeof item.memeId === "string" && UUID_RE.test(item.memeId)
                    && typeof item.createdAt === "number" && item.createdAt <= now && now - item.createdAt < SAVE_INTENT_TTL_MS) {
                    kept.delete(item.memeId);
                    kept.set(item.memeId, { memeId: item.memeId, createdAt: item.createdAt });
                }
            }
            return [...kept.values()].slice(-SAVE_INTENT_LIMIT);
        }
        catch {
            return [];
        }
    };
    const writeIntents = (intents) => {
        if (intents.length)
            storage.set("localStorage", SAVE_INTENT_KEY, JSON.stringify(intents));
        else
            storage.remove("localStorage", SAVE_INTENT_KEY);
    };
    const isTerminal = (error) => error.code === "22P02" || error.code === "23503" || error.message?.includes("premium_save_limit");
    for (const button of document.querySelectorAll("[data-save-meme]")) {
        const memeId = button.dataset.saveMeme;
        const status = button.parentElement.querySelector('[role="status"]');
        const copy = () => JSON.parse(button.dataset.saveCopy);
        let saved = false;
        let busy = false;
        let signedIn = null;
        let noticeTimer = 0;
        const show = () => {
            button.setAttribute("aria-pressed", String(saved));
            button.classList.remove(...(saved ? button.dataset.unsavedClass : button.dataset.savedClass).split(" "));
            button.classList.add(...(saved ? button.dataset.savedClass : button.dataset.unsavedClass).split(" "));
            button.querySelector("svg").setAttribute("fill", saved ? "currentColor" : "none");
            button.lastChild.textContent = saved ? copy().savedButton : copy().saveButton;
        };
        const notice = (message) => {
            clearTimeout(noticeTimer);
            status.textContent = message;
            noticeTimer = setTimeout(() => (status.textContent = ""), NOTICE_MS);
        };
        const openGate = () => openLoginGate(copy().loginGate);
        const rememberGuestSave = () => {
            const intents = readIntents();
            if (!intents.some((intent) => intent.memeId === memeId) && intents.length >= SAVE_INTENT_LIMIT) {
                openGate();
                return;
            }
            const now = Date.now();
            writeIntents([...intents.filter((intent) => intent.memeId !== memeId), { memeId, createdAt: now }].slice(-SAVE_INTENT_LIMIT));
            saved = true;
            show();
            openGate();
        };
        (async () => {
            const user = await currentUser();
            signedIn = Boolean(user);
            if (!user)
                return;
            const remaining = [];
            for (const intent of readIntents()) {
                const { error } = await rpc("save_meme", { p_meme_id: intent.memeId });
                if (error && !isTerminal(error))
                    remaining.push(intent);
                if (!error && intent.memeId === memeId)
                    saved = true;
            }
            writeIntents(remaining);
            const { data } = await selectOne("saved_memes", ["meme_id"], "meme_id", memeId, false);
            if (data)
                saved = true;
            show();
        })();
        button.addEventListener("click", async () => {
            if (busy)
                return;
            if (!saved)
                track("follow_click", { meme_id: memeId });
            if (signedIn === false) {
                rememberGuestSave();
                return;
            }
            busy = true;
            const wasSaved = saved;
            saved = !wasSaved;
            show();
            const { data, error } = await rpc("toggle_save", { p_meme_id: memeId });
            busy = false;
            if (error) {
                saved = wasSaved;
                show();
                if (String(error.message).includes("login_required")) {
                    signedIn = false;
                    rememberGuestSave();
                }
                else {
                    notice(copy().retry);
                }
                return;
            }
            signedIn = true;
            saved = data === true;
            show();
            if (saved) {
                window.dispatchEvent(new Event("memecatch:save"));
                notice(copy().saved);
            }
            else {
                notice(copy().removed);
            }
        });
        onFrame(show);
    }
}
{
    const MAX_TURNS = 6;
    const ERRORS = { 429: "limited", 504: "timeout", 400: "invalid", 413: "invalid" };
    const isRecord = (value) => typeof value === "object" && value !== null && !Array.isArray(value);
    const isChatItem = (value) => isRecord(value)
        && ["id", "short_id", "slug", "title", "summary", "href"].every((key) => typeof value[key] === "string" && value[key].length <= 12000)
        && Array.isArray(value.sources) && value.sources.length <= 8
        && value.sources.every((source) => isRecord(source) && typeof source.url === "string" && source.url.length <= 2048
            && typeof source.label === "string" && source.label.length <= 300);
    const isChatResult = (value) => isRecord(value)
        && typeof value.answer === "string" && value.answer.length <= 12000
        && ["generated", "retrieved", "empty"].includes(value.mode)
        && ["hybrid", "keyword"].includes(value.retrievalMode)
        && Array.isArray(value.items) && value.items.length <= 12 && value.items.every(isChatItem);
    const safeMemeHref = (value) => {
        if (value.length > 2048 || /[\u0000-\u001f\u007f\\]/u.test(value))
            return null;
        return /^\/(?:ko\/|en\/|ja\/|zh\/|zh-tw\/)?memes\/[^/?#]+$/u.test(value) ? value : null;
    };
    let chat = null;
    const setCharacter = (face, state) => {
        const character = face.querySelector("[data-character-state]");
        if (!character || character.dataset.characterState === state)
            return;
        character.dataset.characterState = state;
        character.querySelector(".meme-chatbot-character-state")?.remove();
        const icon = chat.root.querySelector(`template[data-chat-icon="${state === "found" ? "ready" : state}"]`);
        if (icon)
            character.append(icon.content.firstElementChild.cloneNode(true));
    };
    const fill = (selector) => chat.root.querySelector(`template[${selector}]`).content.firstElementChild.cloneNode(true);
    function render() {
        const { root: box, copy, open, pending, progress, error } = chat;
        const launcher = box.querySelector("[data-chat-launcher]");
        const { panel } = chat;
        if (open && !panel.isConnected)
            launcher.before(panel);
        if (!open)
            panel.remove();
        launcher.dataset.chatOpen = String(open);
        launcher.setAttribute("aria-label", open ? copy.close : copy.open);
        launcher.setAttribute("aria-expanded", String(open));
        if (open)
            launcher.setAttribute("aria-controls", panel.id);
        else
            launcher.removeAttribute("aria-controls");
        launcher.querySelector("[data-chat-prompt]").textContent = open ? copy.close : copy.launcherHint;
        launcher.querySelector("[data-chat-x]").hidden = !open;
        setCharacter(launcher.querySelector("[data-chat-face]"), open ? (pending !== null ? "searching" : "ready") : "idle");
        const waiting = progress?.stage === "found" && progress.count === 0 ? "idle" : progress?.stage ?? "reading";
        setCharacter(panel.querySelector("header [data-chat-face]"), pending !== null ? waiting : chat.turns ? "ready" : "idle");
        const welcome = chat.turns === 0 && pending === null;
        if (welcome && !chat.welcome.isConnected)
            panel.querySelector("[data-chat-log]").prepend(chat.welcome);
        if (!welcome)
            chat.welcome.remove();
        const alert = panel.querySelector("[data-chat-error]");
        alert.hidden = !error;
        alert.textContent = error ? copy[error] : "";
        const input = panel.querySelector("textarea");
        const length = input.value.trim().length;
        input.disabled = pending !== null;
        panel.querySelector("[data-chat-count]").textContent = `${input.value.length}/120`;
        panel.querySelector('button[type="submit"]').disabled = pending !== null || length < 2 || length > 120;
        const slot = panel.querySelector("[data-chat-pending-slot]");
        slot.replaceChildren();
        if (pending !== null)
            slot.append(pendingCard());
        const scroller = panel.querySelector("[data-chat-scroll]");
        scroller.scrollTop = scroller.scrollHeight;
    }
    function pendingCard() {
        const { copy, pending, progress, foundCount } = chat;
        const card = fill("data-chat-pending");
        card.querySelector("[data-question]").textContent = pending;
        const stage = progress?.stage;
        card.querySelector("[data-chat-progress]").dataset.chatProgress = stage ?? "pending";
        setCharacter(card.querySelector("[data-chat-face]"), stage === "found" && progress.count === 0 ? "idle" : stage ?? "idle");
        const references = stage === "found" ? progress.count : foundCount;
        const foundLabel = references === 0 ? copy.noReferences : copy.found.replace("{count}", String(references));
        card.querySelector("[data-status]").textContent = stage === "found" ? foundLabel : stage ? copy[stage] : copy.pending;
        if (foundCount !== null && stage === "answering") {
            const badge = card.querySelector("[data-found]");
            badge.hidden = false;
            badge.className = foundCount > 0 ? "meme-chatbot-found-badge" : "meme-chatbot-empty-badge";
            if (foundCount === 0)
                badge.querySelector("[data-found-check]").remove();
            badge.querySelector("[data-found-label]").textContent = foundLabel;
        }
        card.querySelector("[data-skeleton]").hidden = stage !== "answering";
        return card;
    }
    function appendTurn(question, result) {
        const { copy } = chat;
        const turn = fill("data-chat-turn");
        turn.querySelector("[data-question]").textContent = question;
        turn.querySelector("[data-mode]").textContent = copy[result.mode];
        turn.querySelector("[data-answer]").textContent = result.answer;
        const references = turn.querySelector("[data-references]");
        if (!result.items.length)
            references.remove();
        references.querySelector("[data-references-title]").textContent = copy.references;
        for (const item of result.items) {
            const card = fill("data-chat-reference");
            const title = card.querySelector("[data-title]");
            const href = safeMemeHref(item.href);
            if (href)
                title.href = href;
            else
                title.replaceWith(Object.assign(document.createElement("span"), { className: "font-bold text-foreground", textContent: item.title }));
            title.textContent = item.title;
            card.querySelector("[data-summary]").textContent = item.summary;
            const sources = card.querySelector("[data-sources]");
            sources.querySelector("[data-sources-title]").textContent = copy.sources;
            const links = item.sources.flatMap((source) => {
                const url = lib.sourceLinks.publicSourceUrl(source.url);
                return url ? [{ url, label: source.label }] : [];
            });
            if (!links.length)
                sources.remove();
            for (const link of links) {
                const anchor = fill("data-chat-source");
                anchor.href = link.url;
                anchor.textContent = link.label || new URL(link.url).hostname;
                sources.append(anchor);
            }
            references.querySelector("ul").append(card);
        }
        const log = chat.panel.querySelector("[data-chat-log]");
        log.append(turn);
        const turns = log.querySelectorAll("article");
        if (turns.length > MAX_TURNS)
            turns[0].remove();
        chat.turns = Math.min(turns.length, MAX_TURNS);
    }
    const input = () => chat.panel.querySelector("textarea");
    function cancel() {
        chat.controller?.abort();
        Object.assign(chat, { controller: null, pending: null, progress: null, foundCount: null });
    }
    function setOpen(open) {
        if (!open)
            cancel();
        chat.open = open;
        render();
        if (open)
            input().focus();
        else
            chat.root.querySelector("[data-chat-launcher]").focus();
    }
    async function ask() {
        if (chat.controller)
            return;
        const question = input().value.trim();
        if (question.length < 2 || question.length > 120) {
            chat.error = "invalid";
            render();
            return;
        }
        const controller = new AbortController();
        Object.assign(chat, { controller, pending: question, progress: { stage: "reading" }, foundCount: null, error: null });
        render();
        const current = () => !controller.signal.aborted && chat?.controller === controller;
        try {
            const response = await fetch("/api/memes/chat", {
                method: "POST",
                headers: { "Content-Type": "application/json", Accept: "application/x-ndjson" },
                body: JSON.stringify({ question, locale: chat.locale }),
                cache: "no-store",
                signal: controller.signal,
            });
            if (!current())
                return;
            if (!response.ok) {
                chat.error = ERRORS[response.status] ?? "unavailable";
                return;
            }
            const result = await lib.chatStream.readMemeChatResponse(response, {
                signal: controller.signal,
                onProgress(progress) {
                    if (!current())
                        return;
                    chat.progress = progress;
                    if (progress.stage === "found")
                        chat.foundCount = progress.count;
                    render();
                },
            });
            if (!current())
                return;
            if (!isChatResult(result)) {
                chat.error = "unavailable";
                return;
            }
            appendTurn(question, result);
            input().value = "";
        }
        catch (caught) {
            if (current())
                chat.error = caught?.error === "request_timed_out" ? "timeout" : "unavailable";
        }
        finally {
            if (chat?.controller === controller) {
                cancel();
                render();
                if (chat.open)
                    input().focus();
            }
        }
    }
    onFrame(() => {
        chat?.controller?.abort();
        const box = document.querySelector("[data-chat]");
        const panel = box?.querySelector("template[data-chat-panel]").content.firstElementChild.cloneNode(true);
        chat = box && {
            root: box,
            panel,
            copy: JSON.parse(box.dataset.chatCopy),
            locale: box.dataset.chatLocale,
            welcome: panel.querySelector("[data-chat-welcome]"),
            open: false, turns: 0, pending: null, progress: null, foundCount: null, error: null, controller: null,
        };
    });
    document.addEventListener("click", (event) => {
        const target = event.target instanceof Element ? event.target : null;
        if (!chat || !target || !chat.root.contains(target))
            return;
        if (target.closest("[data-chat-launcher]"))
            setOpen(!chat.open);
        else if (target.closest("[data-chat-close]"))
            setOpen(false);
        else if (target.closest("[data-chat-clear]")) {
            cancel();
            chat.panel.querySelectorAll("[data-chat-log] article").forEach((turn) => turn.remove());
            Object.assign(chat, { turns: 0, error: null });
            input().value = "";
            render();
            input().focus();
        }
        else if (target.closest("[data-chat-suggestion]")) {
            input().value = target.closest("[data-chat-suggestion]").firstChild.textContent;
            chat.error = null;
            render();
            input().focus();
        }
    });
    document.addEventListener("input", (event) => {
        if (!chat || event.target !== input())
            return;
        chat.error = null;
        render();
    });
    document.addEventListener("submit", (event) => {
        if (!chat || !event.target.closest?.("[data-chat-form]"))
            return;
        event.preventDefault();
        ask();
    });
    document.addEventListener("keydown", (event) => {
        if (!chat?.open)
            return;
        if (event.target === input() && event.key === "Enter" && !event.shiftKey && !event.isComposing && event.keyCode !== 229) {
            event.preventDefault();
            if (chat.pending === null)
                input().form.requestSubmit();
            return;
        }
        if (event.key !== "Escape" || event.isComposing || event.defaultPrevented)
            return;
        if (document.querySelector('[role="dialog"][aria-modal="true"], [role="alertdialog"][aria-modal="true"]'))
            return;
        event.preventDefault();
        setOpen(false);
    });
}
{
    const KEY_VISITS = "mc:visits";
    const KEY_SAVES = "mc:saves";
    const KEY_DISMISSED_AT = "mc:install-dismissed-at";
    const KEY_INSTALLED = "mc:installed";
    const SESSION_COUNTED = "mc:visit-counted";
    const DISMISS_MS = 14 * 24 * 60 * 60 * 1000;
    const count = (key) => Number.parseInt(storage.get("localStorage", key) ?? "0", 10) || 0;
    if (!storage.get("sessionStorage", SESSION_COUNTED)) {
        storage.set("sessionStorage", SESSION_COUNTED, "1");
        storage.set("localStorage", KEY_VISITS, String(count(KEY_VISITS) + 1));
    }
    window.addEventListener("memecatch:save", () => storage.set("localStorage", KEY_SAVES, String(count(KEY_SAVES) + 1)));
    const standalone = () => window.matchMedia?.("(display-mode: standalone)").matches || navigator.standalone === true;
    const ios = /iPhone|iPad|iPod/i.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
    const eligible = () => {
        if (standalone())
            return false;
        const dismissedAt = count(KEY_DISMISSED_AT);
        if (dismissedAt && Date.now() - dismissedAt < DISMISS_MS)
            return false;
        if (storage.get("localStorage", KEY_INSTALLED) === "1")
            return false;
        return count(KEY_VISITS) >= 2 || count(KEY_SAVES) >= 2;
    };
    let banner = null;
    let sheet = null;
    let deferredPrompt = null;
    const hide = () => {
        sheet?.close();
        banner?.remove();
        banner = null;
    };
    const dismiss = () => {
        storage.set("localStorage", KEY_DISMISSED_AT, String(Date.now()));
        hide();
    };
    const show = () => {
        const template = document.querySelector("template[data-pwa-banner]");
        if (banner || !template)
            return;
        banner = template.content.firstElementChild.cloneNode(true);
        const install = banner.querySelector("[data-install]");
        if (ios)
            install.textContent = install.dataset.iosLabel;
        install.addEventListener("click", async () => {
            if (ios) {
                const sheetTemplate = document.querySelector("template[data-pwa-sheet]");
                sheet = openModal(sheetTemplate, { onClose: () => (sheet = null) });
                sheet.dialog.querySelector("[data-dismiss]").addEventListener("click", dismiss);
                return;
            }
            if (!deferredPrompt)
                return;
            try {
                await deferredPrompt.prompt();
                const { outcome } = await deferredPrompt.userChoice;
                if (outcome === "accepted")
                    storage.set("localStorage", KEY_INSTALLED, "1");
            }
            catch {
            }
            deferredPrompt = null;
            hide();
        });
        banner.querySelector("[data-dismiss]").addEventListener("click", dismiss);
        if (main)
            main.after(banner);
        else
            document.body.append(banner);
    };
    window.addEventListener("beforeinstallprompt", (event) => {
        event.preventDefault();
        if (!eligible())
            return;
        deferredPrompt = event;
        show();
    });
    window.addEventListener("appinstalled", () => {
        storage.set("localStorage", KEY_INSTALLED, "1");
        deferredPrompt = null;
        hide();
    });
    setTimeout(() => ios && eligible() && show(), 0);
    if ("serviceWorker" in navigator) {
        const register = () => navigator.serviceWorker.register("/sw.js", { scope: "/" }).catch(() => { });
        if (document.readyState === "complete")
            register();
        else
            window.addEventListener("load", register, { once: true });
        window.addEventListener("online", () => location.reload());
    }
}
{
    const APPEAR_DELAY = 120;
    const TRICKLE_INTERVAL = 300;
    let started = false;
    let tickTimer;
    let deadline;
    const bar = () => document.querySelector("[data-nav-progress]");
    const reset = () => {
        started = false;
        clearTimeout(tickTimer);
        clearTimeout(deadline);
        const element = bar();
        if (!element)
            return;
        element.dataset.visible = "false";
        element.firstElementChild.style.width = "0%";
    };
    const start = () => {
        if (started)
            return;
        started = true;
        deadline = setTimeout(reset, 12000);
        tickTimer = setTimeout(() => {
            const element = bar();
            if (!element)
                return;
            let value = 8;
            element.dataset.visible = "true";
            element.firstElementChild.style.width = `${value}%`;
            const tick = () => {
                value = Math.min(value + (90 - value) * 0.12, 89.5);
                element.firstElementChild.style.width = `${value}%`;
                tickTimer = setTimeout(tick, TRICKLE_INTERVAL);
            };
            tickTimer = setTimeout(tick, TRICKLE_INTERVAL);
        }, APPEAR_DELAY);
    };
    document.addEventListener("click", (event) => {
        if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey)
            return;
        const anchor = event.target instanceof Element ? event.target.closest("a") : null;
        const href = anchor?.getAttribute("href");
        if (!href || href.startsWith("#"))
            return;
        if (anchor.target === "_blank" || anchor.hasAttribute("download") || anchor.getAttribute("rel") === "external")
            return;
        try {
            const url = new URL(anchor.href, location.href);
            if (url.origin !== location.origin)
                return;
            if (url.pathname === location.pathname && url.search === location.search)
                return;
            queueMicrotask(() => { if (!event.defaultPrevented)
                start(); });
        }
        catch {
        }
    }, true);
    window.addEventListener("pageshow", (event) => event.persisted && reset());
    window.addEventListener("pagehide", reset);
    window.addEventListener("keydown", (event) => { if (event.key === "Escape" && started)
        reset(); });
}
{
    const phone = window.matchMedia?.("(max-width: 767px)");
    lib.scrollChrome.attachScrollChrome(window, root, () => phone?.matches ?? false);
}
document.addEventListener("keydown", (event) => {
    if (event.key !== "/" || event.metaKey || event.ctrlKey || event.altKey || event.isComposing)
        return;
    const target = event.target instanceof HTMLElement ? event.target : null;
    if (target && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName)))
        return;
    const input = document.getElementById("header-search");
    if (!input || input.offsetParent === null)
        return;
    event.preventDefault();
    input.focus();
    input.select();
});
{
    const MAX_TILT_DEG = 4;
    const fine = window.matchMedia?.("(hover: hover) and (pointer: fine)");
    const still = window.matchMedia?.("(prefers-reduced-motion: reduce)");
    if (fine?.matches && !still?.matches) {
        let frame = 0;
        let active = null;
        const reset = (element) => {
            element.style.removeProperty("--tilt-x");
            element.style.removeProperty("--tilt-y");
        };
        document.addEventListener("pointermove", (event) => {
            if (event.pointerType !== "mouse" || still?.matches)
                return;
            cancelAnimationFrame(frame);
            const element = event.target instanceof Element ? event.target.closest("[data-pointer-light]") : null;
            if (active && active !== element)
                reset(active);
            active = element;
            if (!element)
                return;
            const { clientX, clientY } = event;
            frame = requestAnimationFrame(() => {
                const rect = element.getBoundingClientRect();
                if (rect.width === 0 || rect.height === 0)
                    return;
                const x = (clientX - rect.left) / rect.width;
                const y = (clientY - rect.top) / rect.height;
                element.style.setProperty("--px", `${(x * 100).toFixed(1)}%`);
                element.style.setProperty("--py", `${(y * 100).toFixed(1)}%`);
                element.style.setProperty("--tilt-x", `${((0.5 - y) * MAX_TILT_DEG * 2).toFixed(2)}deg`);
                element.style.setProperty("--tilt-y", `${((x - 0.5) * MAX_TILT_DEG * 2).toFixed(2)}deg`);
            });
        }, { passive: true });
    }
}
{
    const edition = document.querySelector("main[data-edition-slug]");
    if (edition) {
        const status = edition.querySelector("[data-edition-status]");
        const copyButton = edition.querySelector("[data-copy-link]");
        const saveButton = edition.querySelector("[data-save-card]");
        const STATUS = {
            idle: "한국어 원문 캡션과 출처가 포함된 PNG로 저장됩니다.",
            busy: "밈 카드를 만드는 중입니다…",
            success: "밈 카드 PNG를 저장했어요.",
            error: "밈 카드를 만들지 못했어요. 잠시 후 다시 시도해 주세요.",
            copyError: "링크를 복사하지 못했어요. 다시 시도해 주세요.",
        };
        const FONT = 'Pretendard, "Apple SD Gothic Neo", "Noto Sans KR", sans-serif';
        let saveState = "idle";
        let copyState = "idle";
        const render = () => {
            const failed = saveState === "error" || copyState === "error";
            status.textContent = copyState === "error" ? STATUS.copyError : STATUS[saveState];
            status.classList.toggle("original-edition-error", failed);
            saveButton.disabled = saveState === "busy";
            saveButton.lastChild.textContent = saveState === "busy" ? "카드 만드는 중…" : "문구 포함 카드 저장";
            const icon = edition.querySelector(`template[data-icon="${copyState === "success" ? "check" : "copy"}"]`);
            copyButton.replaceChildren(icon.content.firstElementChild.cloneNode(true), copyState === "success" ? "링크 복사됨" : "작품 링크 복사");
        };
        const wrapCaption = (caption, maxWidth, context) => {
            const words = caption.trim().replace(/\s+/g, " ").split(" ").filter(Boolean);
            const lines = [];
            let current = "";
            context.font = `800 42px ${FONT}`;
            for (const word of words) {
                const next = current ? `${current} ${word}` : word;
                if (current && context.measureText(next).width > maxWidth) {
                    lines.push(current);
                    current = word;
                }
                else {
                    current = next;
                }
            }
            if (current)
                lines.push(current);
            return lines.slice(0, 3);
        };
        const renderCaptionCard = async (imagePath, caption) => {
            if (!/^\/images\/originals\/[a-z0-9-]+\.png$/.test(imagePath))
                throw new Error("editorial_image_path_invalid");
            await document.fonts?.ready;
            const image = await new Promise((resolve, reject) => {
                const element = document.createElement("img");
                element.decoding = "async";
                element.onload = () => resolve(element);
                element.onerror = () => reject(new Error("editorial_image_load_failed"));
                element.src = imagePath;
            });
            const canvas = document.createElement("canvas");
            canvas.width = 1080;
            canvas.height = 1350;
            const context = canvas.getContext("2d");
            if (!context)
                throw new Error("editorial_canvas_unavailable");
            context.fillStyle = "#f3f2ed";
            context.fillRect(0, 0, canvas.width, canvas.height);
            context.drawImage(image, 0, 0, 1080, 1080);
            const lines = wrapCaption(caption, 952, context);
            context.fillStyle = "#18181a";
            context.textAlign = "left";
            context.textBaseline = "top";
            context.font = `800 42px ${FONT}`;
            lines.forEach((line, index) => context.fillText(line, 64, 1110 + index * 54));
            context.fillStyle = "#a52b13";
            context.font = `800 24px ${FONT}`;
            context.fillText("MEMECATCH ORIGINAL", 64, 1290);
            const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
            if (!blob)
                throw new Error("editorial_card_encode_failed");
            return blob;
        };
        copyButton.addEventListener("click", async () => {
            try {
                await navigator.clipboard.writeText(edition.dataset.shareUrl);
                copyState = "success";
            }
            catch {
                copyState = "error";
            }
            render();
        });
        saveButton.addEventListener("click", async () => {
            if (saveState === "busy")
                return;
            saveState = "busy";
            render();
            try {
                const blob = await renderCaptionCard(edition.dataset.editionImage, edition.dataset.editionCaption);
                const url = URL.createObjectURL(blob);
                const link = document.createElement("a");
                link.href = url;
                link.download = `memecatch-${edition.dataset.editionSlug}-meme-card.png`;
                link.hidden = true;
                document.body.append(link);
                try {
                    link.click();
                }
                finally {
                    link.remove();
                    URL.revokeObjectURL(url);
                }
                saveState = "success";
            }
            catch {
                saveState = "error";
            }
            render();
        });
    }
}
{
    const recoverArt = (image) => {
        const card = image.closest("[data-card]");
        const alternate = card?.querySelector("template[data-card-alt-image]");
        if (alternate) {
            const replacement = alternate.content.cloneNode(true);
            alternate.remove();
            image.replaceWith(replacement);
            return;
        }
        const fallback = card?.querySelector("template[data-card-fallback]");
        if (!fallback)
            return;
        const [poster, bubble] = fallback.content.cloneNode(true).children;
        image.replaceWith(poster);
        const face = card.querySelector(".meme-card-face");
        face.classList.add("meme-card-fallback");
        face.prepend(bubble);
        fallback.remove();
        card.dispatchEvent(new Event("meme-card:art-unavailable", { bubbles: true }));
    };
    const ART = "[data-card] img[data-meme-card-art]";
    const missingStill = (image) => image.naturalWidth === 120 && image.naturalHeight === 90
        && /^https:\/\/i\.ytimg\.com\/vi\/[\w-]{11}\/hqdefault\.jpg$/.test(image.src);
    for (const image of document.querySelectorAll(ART)) {
        if (image.complete && (!image.naturalWidth || missingStill(image)))
            recoverArt(image);
    }
    document.addEventListener("load", (event) => {
        const image = event.target;
        if (!(image instanceof HTMLImageElement) || !missingStill(image))
            return;
        if (image.matches(ART))
            recoverArt(image);
        else if (image.matches(".deck-image"))
            image.remove();
    }, true);
    document.addEventListener("error", (event) => {
        if (event.target instanceof HTMLImageElement && event.target.matches(ART))
            recoverArt(event.target);
    }, true);
    let previews = 0;
    const openPreview = (button) => {
        const dialog = button.nextElementSibling;
        const template = dialog.nextElementSibling;
        const content = template.content.firstElementChild.cloneNode(true);
        const unavailable = template.content.lastElementChild;
        const heading = content.querySelector("[data-card-dialog-title]");
        heading.id = `card-preview-${(previews += 1)}`;
        dialog.setAttribute("aria-labelledby", heading.id);
        dialog.replaceChildren(content);
        const player = content.querySelector("iframe");
        let onMessage = null;
        if (template.hasAttribute("data-tiktok")) {
            onMessage = (event) => {
                if (event.origin !== "https://www.tiktok.com" || event.source !== player.contentWindow)
                    return;
                const data = event.data;
                if (!data || typeof data !== "object" || Array.isArray(data))
                    return;
                const value = data.value;
                if (data["x-tiktok-player"] !== true || data.type !== "onPlayerError" || !value || typeof value !== "object" || Array.isArray(value))
                    return;
                if (value.errorCode === 1001 && value.errorType === "INVALID_VIDEO") {
                    player.replaceWith(unavailable.cloneNode(true));
                    window.removeEventListener("message", onMessage);
                }
            };
            window.addEventListener("message", onMessage);
            player.src = template.dataset.embed;
        }
        content.querySelector("[data-card-dialog-close]").addEventListener("click", () => dialog.close());
        dialog.addEventListener("close", () => {
            if (onMessage)
                window.removeEventListener("message", onMessage);
            dialog.replaceChildren();
            dialog.removeAttribute("aria-labelledby");
        }, { once: true });
        if (typeof dialog.showModal === "function")
            dialog.showModal();
        else
            dialog.setAttribute("open", "");
    };
    document.addEventListener("click", (event) => {
        const button = event.target instanceof Element && event.target.closest("[data-card-preview]");
        if (button)
            openPreview(button);
    });
    const HOVER_DELAY = 450;
    const YOUTUBE = "https://www.youtube-nocookie.com";
    const hoverPlayback = matchMedia("(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)");
    let hoveredCard = null;
    let hoverTimer = 0;
    let hoverPlayer = null;
    const stopHover = () => {
        clearTimeout(hoverTimer);
        hoveredCard = null;
        hoverPlayer?.stop();
        hoverPlayer = null;
    };
    const startPlayer = (art, id, isShort) => {
        const [width, height] = isShort ? [720, 1280] : [1280, 720];
        const root = document.createElement("div");
        root.className = "meme-card-player";
        root.setAttribute("aria-hidden", "true");
        const frame = document.createElement("iframe");
        frame.title = "음소거 영상 미리보기";
        frame.tabIndex = -1;
        frame.width = width;
        frame.height = height;
        frame.setAttribute("sandbox", "allow-scripts allow-same-origin allow-presentation");
        frame.allow = "autoplay; encrypted-media";
        frame.src = `${YOUTUBE}/embed/${id}?autoplay=1&mute=1&playsinline=1&controls=0&disablekb=1&rel=0&enablejsapi=1&origin=${encodeURIComponent(location.origin)}`;
        root.append(frame);
        const fit = new ResizeObserver(() => {
            if (root.clientWidth && root.clientHeight)
                root.style.setProperty("--player-scale", String(Math.min(root.clientWidth / width, root.clientHeight / height)));
        });
        const player = {
            frame,
            stop() {
                fit.disconnect();
                root.remove();
            },
        };
        frame.addEventListener("load", () => {
            root.dataset.ready = "";
            frame.contentWindow?.postMessage('{"event":"listening","id":1,"channel":"widget"}', YOUTUBE);
        }, { once: true });
        art.append(root);
        fit.observe(root);
        return player;
    };
    window.addEventListener("message", (event) => {
        if (event.origin !== YOUTUBE || !hoverPlayer || event.source !== hoverPlayer.frame.contentWindow || typeof event.data !== "string")
            return;
        let message;
        try {
            message = JSON.parse(event.data);
        }
        catch {
            return;
        }
        if (message?.event === "onError")
            stopHover();
        const quality = message?.info?.playbackQuality;
        if (message?.event === "infoDelivery" && typeof quality === "string")
            hoverPlayer.frame.parentElement.dataset.quality = quality;
    });
    const cardOf = (event) => (event.target instanceof Element ? event.target.closest("[data-meme-card]") : null);
    document.addEventListener("pointerover", (event) => {
        if (event.pointerType !== "mouse" || !hoverPlayback.matches)
            return;
        const card = cardOf(event);
        if (!card || card === hoveredCard || (event.relatedTarget instanceof Node && card.contains(event.relatedTarget)))
            return;
        stopHover();
        hoveredCard = card;
        hoverTimer = setTimeout(() => {
            if (document.hidden || !card.isConnected || !card.matches(":hover"))
                return;
            const art = card.querySelector(".meme-card-art");
            const still = art?.querySelector("img[data-meme-card-art='video'][data-youtube-id]");
            const id = still?.dataset.youtubeId ?? "";
            if (!/^[A-Za-z0-9_-]{11}$/.test(id))
                return;
            const rect = art.getBoundingClientRect();
            if (Math.min(innerHeight, rect.bottom) - Math.max(0, rect.top) <= rect.height / 2)
                return;
            hoverPlayer = startPlayer(art, id, still.hasAttribute("data-youtube-short"));
        }, HOVER_DELAY);
    });
    document.addEventListener("pointerout", (event) => {
        if (hoveredCard && cardOf(event) === hoveredCard
            && !(event.relatedTarget instanceof Node && hoveredCard.contains(event.relatedTarget)))
            stopHover();
    });
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape")
            stopHover();
    });
    document.addEventListener("meme-card:stop-preview", stopHover);
    document.addEventListener("visibilitychange", stopHover);
    addEventListener("blur", stopHover);
    addEventListener("pagehide", stopHover);
    hoverPlayback.addEventListener("change", stopHover);
}
{
    const opener = document.querySelector("[data-export]");
    const template = opener?.nextElementSibling;
    if (opener && template?.matches("template[data-export-panel]")) {
        const SELECTED = ["border-accent", "bg-accent/10", "text-foreground"];
        const IDLE = ["border-border", "bg-surface", "text-text-muted"];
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
            if (!panel)
                return;
            panel.setAttribute("aria-label", text.title);
            panel.querySelector("[data-export-close]").setAttribute("aria-label", text.close);
            for (const element of panel.querySelectorAll("[data-copy-key]")) {
                element.textContent = text[element.dataset.copyKey];
            }
            mark("[data-export-template]", "exportTemplate", state.template);
            mark("[data-export-format]", "exportFormat", state.format);
            mark("[data-export-quality]", "exportQuality", state.quality);
            const download = panel.querySelector("[data-export-download]");
            failure.textContent = text[state.error] ?? text.failed;
            if (state.error)
                download.before(failure);
            else
                failure.remove();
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
                if (quality === "hd")
                    query.set("quality", "hd");
                const locale = opener.dataset.exportLocale;
                if (SEO_LOCALES.has(locale))
                    query.set("locale", locale);
                const response = await fetch(`/memes/${shortId}/export?${query}`, { cache: "no-store" });
                if (!response.ok) {
                    const denied = await response.json().catch(() => null);
                    state.error = response.status === 403 && denied?.error === "plus_required"
                        ? "plusRequired"
                        : response.status === 429 && denied?.error === "rate_limited" ? "quotaReached" : "failed";
                    return;
                }
                const blob = await response.blob();
                if (objectUrl)
                    URL.revokeObjectURL(objectUrl);
                objectUrl = URL.createObjectURL(blob);
                const link = document.createElement("a");
                link.href = objectUrl;
                link.download = `memecatch-${shortId}-${template}-${format}${quality === "hd" ? "-hd" : ""}.png`;
                document.body.append(link);
                link.click();
                link.remove();
            }
            catch {
                state.error = "failed";
            }
            finally {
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
                    if (choice.dataset.exportTemplate)
                        state.template = choice.dataset.exportTemplate;
                    else if (choice.dataset.exportFormat)
                        state.format = choice.dataset.exportFormat;
                    else
                        state.quality = choice.dataset.exportQuality;
                    render();
                }
                else if (target?.closest("[data-export-close]")) {
                    panel.replaceWith(opener);
                    panel = null;
                }
                else if (target?.closest("[data-export-download]") && !state.busy) {
                    download();
                }
            });
            render();
            opener.replaceWith(panel);
        });
        onFrame(render);
    }
}
{
    const details = document.querySelector("details[data-contribute]");
    if (details) {
        const form = details.querySelector("form");
        const submit = form.querySelector('button[type="submit"]');
        const exampleTemplate = form.querySelector("template[data-contribute-example]");
        const fields = {
            source: [...form.querySelectorAll('[data-contribute-field="source"]')],
            example: [...exampleTemplate.content.children].map((field) => field.cloneNode(true)),
        };
        const input = (name) => [...fields.source, ...fields.example].map((field) => field.querySelector(`[data-contribute-input="${name}"]`)).find(Boolean);
        const credit = form.querySelector('[data-contribute-input="creditPublic"]');
        const selected = details.dataset.kindSelected.split(" ");
        const idle = details.dataset.kindIdle.split(" ");
        let kind = "source";
        let pending = false;
        let notice = null;
        const canSubmit = () => !pending && (kind === "source"
            ? input("sourceUrl").value.trim().length > 0
            : Boolean(input("situation").value.trim() && input("text").value.trim()));
        const render = () => {
            for (const radio of form.querySelectorAll('input[type="radio"]')) {
                const on = radio.value === kind;
                radio.checked = on;
                const label = radio.closest("label");
                label.classList.remove(...(on ? idle : selected));
                label.classList.add(...(on ? selected : idle));
            }
            const shown = fields[kind];
            const hidden = fields[kind === "source" ? "example" : "source"];
            if (!shown[0].isConnected) {
                const anchor = hidden[0].isConnected ? hidden[0] : exampleTemplate;
                anchor.before(...shown);
            }
            for (const field of hidden)
                field.remove();
            submit.disabled = !canSubmit();
            submit.toggleAttribute("aria-busy", pending);
            submit.textContent = pending ? "보내는 중…" : "검수 요청 보내기";
        };
        const showNotice = (next) => {
            notice?.remove();
            notice = null;
            if (!next)
                return;
            notice = document.createElement("p");
            notice.setAttribute("role", next.kind === "error" ? "alert" : "status");
            notice.className = "text-base";
            notice.style.color = next.kind === "error" ? "var(--safety-red)" : "var(--safety-green)";
            notice.append(next.message);
            if (next.loginLink) {
                const link = document.createElement("a");
                link.href = `/login?next=${encodeURIComponent(`${location.pathname}#contribute-${kind}`)}`;
                link.className = "font-semibold underline underline-offset-2";
                link.textContent = "로그인하고 이어서 쓰기";
                notice.append(" ", link);
            }
            submit.after(notice);
        };
        const sync = () => {
            const next = { "#contribute-source": "source", "#contribute-example": "example", "#contribute": null }[location.hash];
            if (next === undefined)
                return;
            details.open = true;
            if (next)
                kind = next;
            render();
            details.scrollIntoView?.({ block: "start" });
        };
        form.addEventListener("change", (event) => {
            if (event.target.matches('input[type="radio"]')) {
                kind = event.target.value;
                render();
            }
        });
        form.addEventListener("input", render);
        form.addEventListener("submit", async (event) => {
            event.preventDefault();
            if (!canSubmit())
                return;
            showNotice(null);
            pending = true;
            render();
            const creditPublic = credit.checked;
            const body = kind === "source"
                ? { memeId: details.dataset.contribute, kind, sourceUrl: input("sourceUrl").value, note: input("note").value, creditPublic }
                : { memeId: details.dataset.contribute, kind, situation: input("situation").value, text: input("text").value, creditPublic };
            let result;
            try {
                const response = await fetch("/api/memes/contribution", {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    credentials: "same-origin",
                    body: JSON.stringify(body),
                });
                result = await response.json();
            }
            catch {
                result = { ok: false, error: "failed", message: "제보를 보내지 못했어요. 잠시 뒤 다시 시도해 주세요." };
            }
            pending = false;
            if (result.ok) {
                track("meme_contribution_submitted", { short_id: details.dataset.contributeShortId, kind });
                for (const name of ["sourceUrl", "note", "situation", "text"])
                    input(name).value = "";
                showNotice({
                    kind: "success",
                    message: creditPublic
                        ? "고마워요! 검수를 거쳐 반영되면 「함께 채운 사람」에 닉네임이 올라가요."
                        : "고마워요! 검수를 거쳐 이 문서에 반영할게요.",
                });
            }
            else {
                showNotice({ kind: "error", message: result.message, loginLink: result.error === "login_required" });
            }
            render();
        });
        addEventListener("hashchange", sync);
        sync();
    }
}
{
    const COMMUNITY_ERROR = "일시적인 오류가 발생했어요. 잠시 후 다시 시도해 주세요.";
    const reduceMotion = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
    const element = (tag, attributes = {}, ...children) => {
        const node = document.createElement(tag);
        for (const [name, value] of Object.entries(attributes)) {
            if (value !== undefined && value !== null && value !== false)
                node.setAttribute(name, value === true ? "" : value);
        }
        node.append(...children.filter((child) => child !== null && child !== undefined && child !== false));
        return node;
    };
    const postAction = async (path, body) => {
        try {
            const response = await fetch(path, {
                method: "POST",
                headers: { "content-type": "application/json" },
                credentials: "same-origin",
                body: JSON.stringify(body),
            });
            return await response.json();
        }
        catch {
            return { ok: false, error: "server_error", message: COMMUNITY_ERROR };
        }
    };
    const noticeLine = (notice, className, ...extra) => element("p", {
        role: notice.kind === "error" ? "alert" : "status",
        class: className,
        style: `color:${notice.kind === "error" ? "var(--safety-red)" : "var(--safety-green)"}`,
    }, notice.message, ...extra);
    const REACTION_GATE_MESSAGE = "로그인하면 반응을 남길 수 있어요.";
    const REACTION_NOTICE_MS = 2500;
    const REACTION_BUTTON = "hover-glow-flame inline-flex min-h-11 items-center gap-1.5 rounded-full border px-3.5 text-base font-medium transition-colors";
    const REACTION_ACTIVE = "border-accent bg-accent-soft text-accent";
    const REACTION_IDLE = "border-border bg-surface-2 text-foreground";
    const POP = { duration: 320, easing: "cubic-bezier(0.34, 1.56, 0.64, 1)" };
    const pop = (emoji) => {
        if (!reduceMotion())
            emoji.animate([{ transform: "scale(1.3)" }, { transform: "scale(1)" }], POP);
        emoji.style.transform = "none";
    };
    function startReactionBar(bar) {
        const memeId = bar.dataset.reactionBar;
        const status = bar.querySelector('[role="status"]');
        const mine = new Set();
        let loggedIn = null;
        let noticeTimer = 0;
        const buttons = [...bar.querySelectorAll("[data-reaction]")];
        const showNotice = (message) => {
            status.textContent = message;
            clearTimeout(noticeTimer);
            noticeTimer = setTimeout(() => (status.textContent = ""), REACTION_NOTICE_MS);
        };
        const show = (button, { pulse = false } = {}) => {
            const active = mine.has(button.dataset.reaction);
            const count = Number(button.dataset.count);
            button.className = `${REACTION_BUTTON} ${active ? REACTION_ACTIVE : REACTION_IDLE} `;
            button.setAttribute("aria-pressed", String(active));
            let holder = button.querySelector(".stat-mono");
            if (count <= 0) {
                holder?.remove();
                return;
            }
            if (!holder) {
                holder = element("span", {}, element("span", { class: "inline-flex overflow-hidden" }, element("span", { style: "opacity:1;transform:none" }, String(count))));
                if (!reduceMotion()) {
                    holder.append(element("span", { "aria-hidden": "true", class: "pointer-events-none absolute inset-x-0 -bottom-0.5 h-0.5 rounded-full bg-(--signal-cyan)", style: "opacity:0" }));
                }
                button.append(holder);
            }
            else {
                const value = holder.firstElementChild.firstElementChild;
                if (value.textContent !== String(count)) {
                    value.textContent = String(count);
                    if (!reduceMotion()) {
                        value.animate([{ transform: "translateY(-10px)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 180, easing: "ease-out" });
                    }
                }
            }
            holder.className = `stat-mono relative inline-flex ${active ? "font-bold" : "text-muted"}`;
            const line = holder.children[1];
            if (pulse && line)
                line.animate([{ opacity: 0 }, { opacity: 1 }, { opacity: 0 }], { duration: 600, easing: "ease-out" });
        };
        const flip = (button, wasMine) => {
            const key = button.dataset.reaction;
            if (wasMine)
                mine.delete(key);
            else
                mine.add(key);
            button.dataset.count = String(Math.max(0, Number(button.dataset.count) + (wasMine ? -1 : 1)));
        };
        async function toggle(button) {
            if (loggedIn === false) {
                openLoginGate(REACTION_GATE_MESSAGE);
                return;
            }
            const reaction = button.dataset.reaction;
            const wasMine = mine.has(reaction);
            pop(button.querySelector("span"));
            flip(button, wasMine);
            show(button, { pulse: !wasMine });
            const { error } = await rpc("toggle_reaction", { p_meme_id: memeId, p_reaction: reaction });
            if (error) {
                flip(button, !wasMine);
                show(button);
                if (error.message?.includes("login_required")) {
                    loggedIn = false;
                    openLoginGate(REACTION_GATE_MESSAGE);
                    return;
                }
                showNotice("잠시 후 다시 시도해 주세요.");
                return;
            }
            loggedIn = true;
        }
        const ownReactions = currentUser().then(async (user) => {
            loggedIn = Boolean(user);
            if (!user)
                return;
            const { data } = await runPlan(queryPlan("select", "meme_reactions", {
                fields: [{ kind: "column", name: "reaction" }],
                filters: [{ column: "meme_id", op: "eq", value: memeId }, { column: "user_id", op: "eq", value: user.id }],
            }));
            if (!Array.isArray(data))
                return;
            for (const row of data)
                mine.add(row.reaction);
            for (const button of buttons)
                if (mine.has(button.dataset.reaction))
                    show(button);
        });
        for (const button of buttons) {
            pop(button.querySelector("span"));
            if (reduceMotion())
                button.querySelector(".stat-mono")?.children[1]?.remove();
            button.addEventListener("click", async () => {
                await ownReactions;
                toggle(button);
            });
        }
    }
    const COMMENT_MAX = 2000;
    const draftKey = (memeId, parentId) => `memecatch:comment-draft:${memeId}:${parentId ?? "root"}`;
    function bindDraftForm(form, { key, max, idleLabel, send, onPosted }) {
        const textarea = form.querySelector("textarea");
        const counter = form.querySelector("p");
        const submit = form.querySelector('button[type="submit"]');
        let pending = false;
        let notice = null;
        const render = () => {
            counter.textContent = `${textarea.value.length.toLocaleString("ko-KR")}/${max.toLocaleString("ko-KR")}자 · 10분에 최대 10개까지 쓸 수 있어요`;
            submit.disabled = pending || !textarea.value.trim();
            submit.toggleAttribute("aria-busy", pending);
            submit.textContent = pending ? "남기는 중…" : idleLabel;
            form.querySelector("[data-comment-notice]")?.remove();
            if (!notice)
                return;
            const login = notice.loginLink
                ? [" ", element("a", { href: `/login?next=${encodeURIComponent(location.pathname)}`, class: "font-semibold underline underline-offset-2" }, "로그인하고 이어서 쓰기")]
                : [];
            const line = noticeLine(notice, "text-base", ...login);
            line.dataset.commentNotice = "";
            form.append(line);
        };
        const saved = storage.get("localStorage", key);
        if (saved)
            textarea.value = saved;
        textarea.addEventListener("input", () => {
            if (textarea.value.trim())
                storage.set("localStorage", key, textarea.value);
            else
                storage.remove("localStorage", key);
            render();
        });
        form.addEventListener("submit", async (event) => {
            event.preventDefault();
            if (!textarea.value.trim() || pending)
                return;
            notice = null;
            pending = true;
            render();
            const result = await send(textarea.value);
            pending = false;
            if (result.ok) {
                textarea.value = "";
                storage.remove("localStorage", key);
                notice = { kind: "success", message: "댓글을 남겼어요!" };
                render();
                onPosted?.(result);
            }
            else {
                notice = { kind: "error", message: result.message, loginLink: result.error === "login_required" };
                render();
            }
        });
        render();
    }
    const bindCommentForm = (form, { memeId, parentId = null, onPosted }) => bindDraftForm(form, {
        key: draftKey(memeId, parentId),
        max: COMMENT_MAX,
        idleLabel: parentId ? "답글 남기기" : "댓글 남기기",
        send: (body) => postAction("/api/community/comment", { memeId, parentId, body }),
        onPosted,
    });
    const replyForm = (memeId, parentId) => {
        const field = `comment-body-${parentId}-${memeId}`;
        return element("form", { class: "space-y-2" }, element("label", { class: "sr-only", for: field }, "댓글 내용"), element("textarea", { id: field, placeholder: "답글을 남겨 주세요.", maxlength: String(COMMENT_MAX), rows: "2", class: "w-full resize-y rounded-xl border border-border bg-surface p-3 text-base placeholder:text-muted focus:border-signal-cyan focus:outline-none focus:ring-4 focus:ring-signal-cyan/20" }), element("div", { class: "flex flex-wrap items-center justify-between gap-2" }, element("p", { class: "text-sm text-muted" }), element("button", { type: "submit", class: "hover-glow-flame holo-sheen inline-flex min-h-11 items-center justify-center rounded-full bg-accent-strong px-5 text-base font-semibold text-white disabled:opacity-50" })));
    };
    function reportButton(targetId) {
        const wrapper = element("div", { class: "flex-1" });
        const toggle = element("button", { type: "button", "aria-expanded": "false", class: "hover-glow-flame inline-flex min-h-11 items-center rounded-full px-3 text-sm font-medium text-muted" }, "신고");
        const field = `report-reason-${targetId}`;
        const input = element("input", { id: field, maxlength: "500", placeholder: "어떤 점이 문제인지 알려 주세요", class: "min-h-11 min-w-0 flex-1 rounded-xl border border-border bg-surface px-3 text-base placeholder:text-muted" });
        const submit = element("button", { type: "submit", class: "inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-4 text-base font-semibold disabled:opacity-50" });
        const form = element("form", { class: "mt-1 flex flex-wrap items-center gap-2" }, element("label", { class: "sr-only", for: field }, "신고 사유"), input, submit);
        let open = false;
        let pending = false;
        let notice = null;
        const render = () => {
            toggle.setAttribute("aria-expanded", String(open));
            submit.disabled = pending || !input.value.trim();
            submit.toggleAttribute("aria-busy", pending);
            submit.textContent = pending ? "접수 중…" : "신고하기";
            wrapper.replaceChildren(toggle, open ? form : null, notice ? noticeLine(notice, "mt-1 text-sm") : null);
        };
        toggle.addEventListener("click", () => {
            open = !open;
            render();
        });
        input.addEventListener("input", render);
        form.addEventListener("submit", async (event) => {
            event.preventDefault();
            if (!input.value.trim() || pending)
                return;
            pending = true;
            render();
            const result = await postAction("/api/community/report", { targetType: "discussion", targetId, reason: input.value });
            pending = false;
            if (result.ok) {
                notice = { kind: "success", message: "신고가 접수됐어요. 검토 후 처리할게요." };
                input.value = "";
                open = false;
            }
            else {
                notice = { kind: "error", message: result.message };
            }
            render();
        });
        render();
        return wrapper;
    }
    const COMMENTS_PAGE = 500;
    const commentsPlan = (memeId, offset) => ({
        ...queryPlan("select", "discussions", {
            fields: [
                ...["id", "parent_id", "body", "status", "created_at", "user_id"].map((name) => ({ kind: "column", name })),
                { kind: "embed", embed: { alias: "profiles", table: "profiles", inner: false, hint: "discussions_user_id_fkey", fields: [{ kind: "column", name: "nickname" }], filters: [], orGroups: [], orders: [], limit: null } },
            ],
            filters: [{ column: "meme_id", op: "eq", value: memeId }],
        }),
        orders: [{ column: "created_at", ascending: true }, { column: "id", ascending: true }],
        limit: COMMENTS_PAGE,
        offset,
    });
    function timeAgo(iso) {
        const diffMin = Math.floor((Date.now() - new Date(iso).getTime()) / 60000);
        if (diffMin < 1)
            return "방금 전";
        if (diffMin < 60)
            return `${diffMin}분 전`;
        const diffHour = Math.floor(diffMin / 60);
        if (diffHour < 24)
            return `${diffHour}시간 전`;
        const diffDay = Math.floor(diffHour / 24);
        if (diffDay < 30)
            return `${diffDay}일 전`;
        return new Date(iso).toLocaleDateString("ko-KR");
    }
    function startComments(section) {
        const memeId = section.dataset.comments;
        const heading = section.querySelector("h2");
        const list = section.querySelector("[data-comments-list]");
        const skeleton = section.querySelector("[data-comments-loading]");
        let comments = null;
        let failed = false;
        let replyTo = null;
        const items = new Map();
        async function fetchComments() {
            const rows = [];
            for (let offset = 0;; offset += COMMENTS_PAGE) {
                const { data, error } = await runPlan(commentsPlan(memeId, offset));
                if (error) {
                    failed = true;
                    render();
                    return;
                }
                const page = data ?? [];
                rows.push(...page);
                if (page.length < COMMENTS_PAGE)
                    break;
            }
            failed = false;
            comments = rows;
            render();
        }
        const item = (comment, topLevel) => {
            let entry = items.get(comment.id);
            if (entry) {
                entry.time.textContent = timeAgo(comment.created_at);
                return entry.node;
            }
            const masked = comment.status !== "visible";
            const time = element("time", { datetime: comment.created_at }, timeAgo(comment.created_at));
            const article = element("article", { class: "rounded-xl border border-foreground/10 bg-surface-2/80 p-4" }, element("header", { class: "flex items-center gap-2 text-sm text-muted" }, element("span", { class: "font-semibold text-foreground" }, comment.profiles?.nickname ?? "익명"), time), masked
                ? element("p", { class: "mt-1 text-base italic text-muted" }, comment.status === "deleted" ? "삭제된 댓글이에요" : "가려진 댓글이에요")
                : element("p", { class: "mt-1 whitespace-pre-wrap text-base" }, comment.body));
            entry = { node: article, time, reply: null, form: null };
            if (!masked) {
                const actions = element("div", { class: "mt-2 flex items-center gap-1" });
                if (topLevel) {
                    entry.reply = element("button", { type: "button", class: "inline-flex min-h-11 items-center rounded-full px-3 text-sm font-medium text-muted" }, "답글");
                    entry.reply.addEventListener("click", () => {
                        replyTo = replyTo === comment.id ? null : comment.id;
                        render();
                    });
                    actions.append(entry.reply);
                }
                actions.append(reportButton(comment.id));
                article.append(actions);
            }
            items.set(comment.id, entry);
            return article;
        };
        const showReply = (id) => {
            const entry = items.get(id);
            if (!entry?.reply)
                return;
            const replying = replyTo === id;
            entry.reply.textContent = replying ? "답글 닫기" : "답글";
            if (replying && !entry.form) {
                const form = replyForm(memeId, id);
                entry.form = element("div", { class: "mt-2" }, form);
                entry.node.append(entry.form);
                bindCommentForm(form, {
                    memeId,
                    parentId: id,
                    onPosted: () => {
                        replyTo = null;
                        render();
                        void fetchComments();
                    },
                });
                form.querySelector("textarea").focus();
            }
            else if (!replying && entry.form) {
                entry.form.remove();
                entry.form = null;
            }
        };
        function render() {
            heading.textContent = `댓글${comments ? ` ${comments.length.toLocaleString("ko-KR")}` : ""}`;
            if (comments === null && !failed)
                list.before(skeleton);
            else
                skeleton.remove();
            section.querySelector("[data-comments-error]")?.remove();
            section.querySelector("[data-comments-empty]")?.remove();
            if (failed) {
                const retry = element("button", { type: "button", class: "mt-2 inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-5 text-base font-semibold" }, "다시 시도");
                retry.addEventListener("click", () => {
                    comments = null;
                    failed = false;
                    render();
                    void fetchComments();
                });
                list.before(element("div", { role: "alert", class: "rounded-xl border border-border bg-surface-2 p-4 text-center", "data-comments-error": "" }, element("p", { class: "text-base text-muted" }, "댓글을 불러오지 못했어요."), retry));
            }
            const all = comments ?? [];
            const topLevel = all.filter((c) => c.parent_id === null).sort((a, b) => b.created_at.localeCompare(a.created_at));
            if (comments !== null && !failed && topLevel.length === 0) {
                list.before(element("p", { class: "rounded-xl bg-surface-2 p-6 text-center text-base text-muted", "data-comments-empty": "" }, "아직 댓글이 없어요. 첫 댓글을 남겨보세요!"));
            }
            list.replaceChildren(...topLevel.map((comment) => {
                const replies = all.filter((c) => c.parent_id === comment.id);
                const li = element("li", {}, item(comment, true));
                if (replies.length > 0) {
                    li.append(element("ul", { class: "mt-3 space-y-3 border-l-2 border-border pl-4" }, ...replies.map((reply) => element("li", {}, item(reply, false)))));
                }
                return li;
            }));
            for (const comment of topLevel)
                showReply(comment.id);
        }
        bindCommentForm(section.querySelector("[data-comment-form]"), { memeId, onPosted: () => void fetchComments() });
        void fetchComments();
    }
    const LIKE_GATE_MESSAGE = "로그인하면 좋아요를 남길 수 있어요.";
    const LIKE_BUTTON = "inline-flex min-h-11 items-center gap-1.5 rounded-full border px-4 text-base font-semibold transition-colors active:scale-[0.97]";
    const LIKED = "border-(--flame-500) bg-accent-soft text-accent shadow-[0_0_0_1px_color-mix(in_srgb,var(--flame-500)_22%,transparent),0_8px_24px_-8px_color-mix(in_srgb,var(--flame-500)_45%,transparent)]";
    const NOT_LIKED = "border-border bg-surface text-foreground";
    function startLikeButton(button) {
        const postId = button.dataset.postLike;
        let liked = false;
        let count = Number(button.dataset.count);
        let busy = false;
        let loggedIn = null;
        const show = () => {
            button.setAttribute("aria-pressed", String(liked));
            button.className = `${LIKE_BUTTON} ${liked ? LIKED : NOT_LIKED}`;
            button.querySelector("svg").setAttribute("fill", liked ? "currentColor" : "none");
            button.querySelector(".stat-mono").textContent = count.toLocaleString("ko-KR");
        };
        (async () => {
            const user = await currentUser();
            loggedIn = Boolean(user);
            if (!user)
                return;
            const { data } = await runPlan(queryPlan("select", "community_post_likes", {
                fields: [{ kind: "column", name: "post_id" }],
                filters: [{ column: "post_id", op: "eq", value: postId }, { column: "user_id", op: "eq", value: user.id }],
                maybeSingle: true,
            }));
            if (data) {
                liked = true;
                show();
            }
        })();
        button.addEventListener("click", async () => {
            if (busy)
                return;
            if (loggedIn === false) {
                openLoginGate(LIKE_GATE_MESSAGE);
                return;
            }
            busy = true;
            const wasLiked = liked;
            liked = !wasLiked;
            count = Math.max(0, count + (wasLiked ? -1 : 1));
            show();
            const { data, error } = await rpc("toggle_post_like", { p_post_id: postId });
            busy = false;
            if (error) {
                liked = wasLiked;
                count = Math.max(0, count + (wasLiked ? 1 : -1));
                show();
                if (error.message?.includes("login_required")) {
                    loggedIn = false;
                    openLoginGate(LIKE_GATE_MESSAGE);
                }
                return;
            }
            loggedIn = true;
            liked = data === true;
            show();
        });
    }
    function startPostComments(section) {
        const postId = section.dataset.postComments;
        bindDraftForm(section.querySelector("[data-post-comment-form]"), {
            key: `memecatch:community-comment-draft:${postId}`,
            max: 1000,
            idleLabel: "댓글 남기기",
            send: (body) => postAction("/api/community/post-comment", { postId, body }),
            onPosted: (result) => {
                const list = section.querySelector("[data-post-comment-list]");
                const fresh = document.createRange().createContextualFragment(result.list).firstElementChild;
                if (list && fresh)
                    list.replaceWith(fresh);
                section.querySelector("h2 .stat-mono").textContent = Number(result.count).toLocaleString("ko-KR");
            },
        });
    }
    const like = document.querySelector("[data-post-like]");
    if (like)
        startLikeButton(like);
    const postComments = document.querySelector("[data-post-comments]");
    if (postComments)
        startPostComments(postComments);
    const bar = document.querySelector("[data-reaction-bar]");
    if (bar)
        startReactionBar(bar);
    const comments = document.querySelector("[data-comments]");
    if (comments)
        startComments(comments);
}
const bindAuthForm = (() => {
    const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    const STRONG_PASSWORD_RE = /^(?=.*[A-Za-z])(?=.*\d).{12,}$/;
    const WEAK_PASSWORD = "비밀번호는 영문과 숫자를 포함해 12자 이상이어야 해요";
    const PASSWORD_FAILED = "비밀번호 변경에 실패했어요. 잠시 후 다시 시도해 주세요.";
    const TOO_MANY_TRIES = "시도가 너무 많아요. 잠시 후 다시 시도해 주세요.";
    const NO_PASSWORD_YET = "이 계정에는 아직 비밀번호가 없어요. 로그아웃한 뒤 '비밀번호 찾기'로 재설정 메일을 받아 정해 주세요.";
    const postJson = (path, body) => fetch(path, {
        method: "POST",
        headers: { "content-type": "application/json" },
        credentials: "same-origin",
        body: JSON.stringify(body),
    });
    const paragraph = (attributes, text) => {
        const element = document.createElement("p");
        for (const [name, value] of Object.entries(attributes))
            element.setAttribute(name, value);
        element.append(text);
        return element;
    };
    const FORMS = {
        forgot: {
            async act(data) {
                const email = String(data.get("email") ?? "").trim();
                if (!email)
                    return { fieldErrors: { email: "이메일을 입력해 주세요" } };
                if (!EMAIL_RE.test(email))
                    return { fieldErrors: { email: "이메일 형식이 맞지 않아요" }, values: { email } };
                await postJson("/api/auth/request-password-reset", { email, redirectTo: "/reset-password" }).catch(() => undefined);
                return {
                    notice: "재설정 메일을 보냈어요. 메일함(스팸함도 함께) 을 확인해 주세요. 링크는 1시간 동안 유효해요.",
                    values: { email },
                };
            },
            messages: [
                ["formError", { role: "alert", class: "rounded-xl bg-safety-red-bg px-4 py-3 text-sm font-semibold text-safety-red" }],
                ["notice", { role: "status", class: "rounded-xl bg-safety-green-bg px-4 py-3 text-sm font-semibold leading-relaxed text-safety-green" }],
            ],
            fieldError: "mt-1.5 text-sm font-semibold text-safety-red",
            button: (state, pending) => (pending ? "보내는 중…" : state?.notice ? "다시 보내기" : "재설정 메일 받기"),
        },
        reset: {
            async act(data) {
                const password = String(data.get("password") ?? "");
                const confirm = String(data.get("confirm") ?? "");
                const token = String(data.get("token") ?? "");
                if (!STRONG_PASSWORD_RE.test(password))
                    return { fieldErrors: { password: WEAK_PASSWORD } };
                if (password !== confirm)
                    return { fieldErrors: { password: "두 비밀번호가 서로 달라요" } };
                try {
                    if (token) {
                        const response = await postJson("/api/auth/reset-password", { newPassword: password, token });
                        return response.ok ? { redirect: "/my" } : { formError: PASSWORD_FAILED };
                    }
                    const currentPassword = String(data.get("currentPassword") ?? "");
                    const response = await postJson("/api/account/password", { currentPassword, password, confirm });
                    if (response.ok)
                        return await response.json();
                    if (response.status === 429)
                        return { formError: TOO_MANY_TRIES };
                    const { code } = await response.json().catch(() => ({}));
                    if (code === "INVALID_PASSWORD")
                        return { fieldErrors: { currentPassword: "현재 비밀번호가 맞지 않아요" } };
                    if (code === "CREDENTIAL_ACCOUNT_NOT_FOUND")
                        return { formError: NO_PASSWORD_YET };
                    return { formError: PASSWORD_FAILED };
                }
                catch {
                    return { formError: PASSWORD_FAILED };
                }
            },
            messages: [
                ["formError", { role: "alert", class: "rounded-xl bg-safety-red-bg px-4 py-3 text-sm font-semibold leading-relaxed text-safety-red" }],
            ],
            fieldError: "mt-1.5 text-sm font-semibold text-safety-red",
            button: (_state, pending) => (pending ? "저장 중…" : "비밀번호 변경"),
        },
    };
    const fieldsOf = (form) => [...form.querySelectorAll("input[name][aria-invalid]")].map((input) => ({
        input,
        hint: document.getElementById(`${input.id}-hint`),
    }));
    const loginCopy = () => document.pageCopy ?? {
        loginSubmit: "로그인", loginPending: "로그인 중…", signupSubmit: "가입하고 시작하기", signupPending: "가입 중…",
    };
    const submitButton = (submit, pendingKey) => (form, button, _state, pending) => {
        const copy = loginCopy();
        const agree = form.querySelector('input[name="agree"]');
        button.disabled = pending || (agree ? !agree.checked : false);
        const label = pending ? copy[pendingKey] : copy[submit];
        if (pending) {
            const spinner = document.createElement("span");
            spinner.setAttribute("aria-hidden", "true");
            spinner.className = "h-4 w-4 animate-spin rounded-full border-2 border-white/40 border-t-white";
            button.replaceChildren(spinner, label);
        }
        else {
            button.replaceChildren(label);
        }
    };
    const sameSitePath = (value) => (/^\/(?![\/\\])/.test(value) && !value.includes("\\") ? value : "/");
    const LOGIN_ERROR_CLASS = "mt-1.5 text-sm text-safety-red";
    const FORM_ERROR = ["formError", { role: "alert", class: "rounded-xl bg-safety-red-bg px-4 py-3 text-safety-red" }];
    const INTERNAL_DOMAINS = ["@auth.memecatch.internal", "@wallet.memecatch.internal", "@kakao.memecatch.internal"];
    const blockedPublicEmail = (email) => INTERNAL_DOMAINS.some((domain) => email.trim().toLowerCase().endsWith(domain));
    FORMS.signin = {
        async act(data) {
            const email = String(data.get("email") ?? "").trim();
            const password = String(data.get("password") ?? "");
            const next = sameSitePath(String(data.get("next") ?? "/"));
            const fieldErrors = {};
            if (!email)
                fieldErrors.email = loginCopy().emailRequired ?? "이메일을 입력해 주세요";
            else if (!EMAIL_RE.test(email))
                fieldErrors.email = loginCopy().emailInvalid ?? "이메일 형식이 맞지 않아요";
            if (!password)
                fieldErrors.password = loginCopy().passwordRequired ?? "비밀번호를 입력해 주세요";
            if (Object.keys(fieldErrors).length > 0)
                return { fieldErrors, values: { email } };
            const response = await postJson("/api/auth/sign-in/email", { email, password }).catch(() => null);
            if (!response?.ok) {
                const code = response?.status === 403 ? (await response.json().catch(() => null))?.code : null;
                if (code === "EMAIL_NOT_VERIFIED") {
                    return { formError: loginCopy().emailUnverified ?? "아직 이메일 확인 전이에요. 확인 메일의 링크를 연 뒤 로그인해 주세요. 메일은 로그인할 때 다시 보내 드려요(10분에 한 번).", values: { email } };
                }
                return { formError: loginCopy().loginFailed ?? "이메일 또는 비밀번호가 맞지 않아요", values: { email } };
            }
            storage.remove("localStorage", SIGNUP_NEXT_KEY);
            return { redirect: next };
        },
        messages: [FORM_ERROR],
        fieldError: LOGIN_ERROR_CLASS,
        renderButton: submitButton("loginSubmit", "loginPending"),
    };
    FORMS.signup = {
        async act(data) {
            const nickname = String(data.get("nickname") ?? "").trim();
            const email = String(data.get("email") ?? "").trim();
            const password = String(data.get("password") ?? "");
            const fieldErrors = {};
            if (nickname.length < 2 || nickname.length > 20)
                fieldErrors.nickname = loginCopy().nicknameInvalid ?? "닉네임은 2~20자로 지어 주세요";
            if (!email)
                fieldErrors.email = loginCopy().emailRequired ?? "이메일을 입력해 주세요";
            else if (!EMAIL_RE.test(email))
                fieldErrors.email = loginCopy().emailInvalid ?? "이메일 형식이 맞지 않아요";
            else if (blockedPublicEmail(email))
                fieldErrors.email = loginCopy().emailBlocked ?? "가입할 수 없는 이메일 도메인이에요";
            if (!STRONG_PASSWORD_RE.test(password))
                fieldErrors.password = loginCopy().passwordWeak ?? WEAK_PASSWORD;
            if (Object.keys(fieldErrors).length > 0)
                return { fieldErrors, values: { email, nickname } };
            await postJson("/api/auth/sign-up/email", { email, password, name: nickname }).catch(() => undefined);
            await postJson("/api/auth/sign-out", {}).catch(() => undefined);
            const next = sameSitePath(String(data.get("next") ?? "/"));
            if (next !== "/")
                kept.put(SIGNUP_NEXT_KEY, next);
            return {
                notice: loginCopy().signupNotice ?? "가입 요청을 접수했어요. 가입 가능한 이메일이면 확인 메일을 보내요. 메일의 링크(1시간 동안 유효)를 열면 로그인할 수 있어요.",
                values: { email, nickname },
            };
        },
        messages: [["notice", { role: "status", "aria-live": "polite", class: "rounded-xl bg-surface-2 px-4 py-3 text-foreground" }], FORM_ERROR],
        fieldError: LOGIN_ERROR_CLASS,
        renderButton: submitButton("signupSubmit", "signupPending"),
        init(form, isPending) {
            const agree = form.querySelector('input[name="agree"]');
            const button = form.querySelector('button[type="submit"]');
            agree.addEventListener("change", () => {
                button.disabled = isPending() || !agree.checked;
            });
        },
    };
    const render = (form, spec, fields, state, pending) => {
        for (const message of form.querySelectorAll(":scope > [data-form-message]"))
            message.remove();
        const messages = spec.messages
            .filter(([key]) => state?.[key])
            .map(([key, attributes]) => {
            const element = paragraph(attributes, state[key]);
            element.dataset.formMessage = "";
            return element;
        });
        let anchor = null;
        for (const child of form.children) {
            if (child.matches('input[type="hidden"]'))
                anchor = child;
            else
                break;
        }
        if (anchor)
            anchor.after(...messages);
        else
            form.prepend(...messages);
        for (const { input, hint } of fields) {
            const error = state?.fieldErrors?.[input.name];
            const errorId = `${input.id}-error`;
            document.getElementById(errorId)?.remove();
            input.setAttribute("aria-invalid", error ? "true" : "false");
            if (error) {
                input.setAttribute("aria-describedby", errorId);
                const element = paragraph({ id: errorId, role: "alert", class: spec.fieldError }, error);
                if (hint?.isConnected)
                    hint.replaceWith(element);
                else
                    input.after(element);
            }
            else if (hint) {
                if (!hint.isConnected)
                    input.after(hint);
                input.setAttribute("aria-describedby", hint.id);
            }
            else {
                input.removeAttribute("aria-describedby");
            }
        }
        if (!pending) {
            for (const input of form.querySelectorAll('input[name]:not([type="hidden"]):not([type="checkbox"])')) {
                input.value = state?.values?.[input.name] ?? "";
            }
        }
        const button = form.querySelector('button[type="submit"]');
        if (spec.renderButton)
            spec.renderButton(form, button, state, pending);
        else {
            button.disabled = pending;
            button.textContent = spec.button(state, pending);
        }
    };
    const bind = (form) => {
        const spec = FORMS[form.dataset.authForm];
        if (!spec)
            return;
        const fields = fieldsOf(form);
        let state = null;
        let pending = false;
        form.addEventListener("submit", async (event) => {
            event.preventDefault();
            if (pending)
                return;
            const data = new FormData(form);
            pending = true;
            render(form, spec, fields, state, true);
            const next = await spec.act(data);
            if (next?.redirect) {
                location.assign(next.redirect);
                return;
            }
            state = next;
            pending = false;
            render(form, spec, fields, state, false);
        });
        spec.init?.(form, () => pending);
    };
    for (const form of document.querySelectorAll("form[data-auth-form]"))
        bind(form);
    return bind;
})();
{
    const root = document.querySelector("[data-login]");
    if (root) {
        if (root.dataset.loginCopy)
            document.pageCopy = JSON.parse(root.dataset.loginCopy);
        const slot = root.querySelector("[data-login-slot]");
        const notice = root.querySelector("[data-login-notice]");
        let next = root.dataset.loginNext || "/";
        const signupNext = root.hasAttribute("data-login-verified") && next === "/" ? kept.get(SIGNUP_NEXT_KEY) : null;
        if (signupNext?.startsWith("/") && !signupNext.startsWith("//")) {
            next = signupNext;
            const forms = [root, ...[...document.querySelectorAll("template[data-login-form]")].map((template) => template.content)];
            for (const form of forms)
                for (const input of form.querySelectorAll('input[name="next"]'))
                    input.value = next;
            const tiktok = root.querySelector('a[href^="/auth/tiktok?next="]');
            if (tiktok)
                tiktok.href = `/auth/tiktok?next=${encodeURIComponent(next)}`;
            const note = root.querySelector("[data-login-plus-note]");
            if (note)
                note.hidden = next !== "/api/plus/checkout";
        }
        const own = document.createElement("template");
        own.dataset.loginForm = root.dataset.login;
        own.content.append(slot.firstElementChild.cloneNode(true));
        root.after(own);
        const templateFor = (mode) => document.querySelector(`template[data-login-form="${mode}"]`);
        const KO = {
            loginTitle: "다시 만나서 반가워요",
            signupTitle: "밈캐치에 어서 오세요",
            loginDescription: "로그인하면 밈 저장과 제보를 이어서 할 수 있어요.",
            signupDescription: "가입하면 밈을 저장하고 직접 제보할 수 있어요.",
            providerNames: { kakao: "카카오", google: "구글" },
            oauthUnavailable: "{provider} 로그인은 곧 열려요. 지금은 이메일로 시작해 주세요.",
        };
        let mode = root.dataset.login;
        const text = (key) => (document.pageCopy ?? KO)[key];
        const applyHeading = () => {
            root.querySelector("[data-login-title]").textContent = text(mode === "login" ? "loginTitle" : "signupTitle");
            root.querySelector("[data-login-description]").textContent = text(mode === "login" ? "loginDescription" : "signupDescription");
        };
        document.addEventListener("memecatch:page-copy", applyHeading);
        const pill = root.querySelector("[data-login-pill]");
        for (const tab of root.querySelectorAll("[data-login-tab]")) {
            tab.addEventListener("click", () => {
                const chosen = tab.dataset.loginTab;
                if (chosen === mode)
                    return;
                mode = chosen;
                for (const other of root.querySelectorAll("[data-login-tab]")) {
                    const on = other === tab;
                    other.setAttribute("aria-selected", String(on));
                    other.classList.toggle("text-foreground", on);
                    other.classList.toggle("text-muted", !on);
                }
                tab.prepend(pill);
                const form = templateFor(mode).content.firstElementChild.cloneNode(true);
                slot.replaceChildren(form);
                bindAuthForm(form);
                applyHeading();
            });
        }
        const SPINNER = { kakao: "border-[#191600]/30 border-t-[#191600]", google: "border-muted/30 border-t-muted" };
        const providers = [...root.querySelectorAll("[data-login-provider]")];
        let busy = null;
        const setBusy = (provider) => {
            busy = provider;
            for (const button of providers) {
                button.disabled = Boolean(provider);
                const icon = button.firstElementChild;
                if (button.dataset.loginProvider === provider) {
                    const spinner = document.createElement("span");
                    spinner.setAttribute("aria-hidden", "true");
                    spinner.className = `h-4 w-4 animate-spin rounded-full border-2 ${SPINNER[provider]}`;
                    button.icon = icon;
                    icon.replaceWith(spinner);
                }
                else if (button.icon) {
                    icon.replaceWith(button.icon);
                    button.icon = null;
                }
            }
        };
        for (const button of providers) {
            button.addEventListener("click", async () => {
                if (busy)
                    return;
                const provider = button.dataset.loginProvider;
                setBusy(provider);
                notice.textContent = "";
                if (await startSocialSignIn(provider, next))
                    return;
                setBusy(null);
                notice.textContent = text("oauthUnavailable").replace("{provider}", text("providerNames")[provider]);
            });
        }
    }
}
{
    const form = document.querySelector("form[data-onboarding]");
    if (form) {
        const on = form.dataset.chipOn.split(" ");
        const off = form.dataset.chipOff.split(" ");
        const values = (name) => [...form.querySelectorAll(`input[type="hidden"][name="${name}"]`)].map((input) => input.value);
        let interests = values("interests");
        let platforms = values("preferred_platforms");
        const single = (name) => form.querySelector(`input[type="hidden"][name="${name}"]`);
        const hidden = (name, value) => {
            const input = document.createElement("input");
            input.type = "hidden";
            input.name = name;
            input.value = value;
            return input;
        };
        const writeLists = () => {
            for (const input of form.querySelectorAll('input[name="interests"], input[name="preferred_platforms"]'))
                input.remove();
            single("age_group").before(...interests.map((value) => hidden("interests", value)));
            single("use_purpose").after(...platforms.map((value) => hidden("preferred_platforms", value)));
        };
        const paint = (button, active, attribute) => {
            button.setAttribute(attribute, String(active));
            button.classList.remove(...(active ? off : on));
            button.classList.add(...(active ? on : off));
        };
        const repaint = () => {
            for (const button of form.querySelectorAll("[data-onboarding-interest]")) {
                paint(button, button.dataset.onboardingInterest.split(" ").some((category) => interests.includes(category)), "aria-pressed");
            }
            for (const button of form.querySelectorAll("[data-onboarding-platform]")) {
                paint(button, platforms.includes(button.dataset.onboardingPlatform), "aria-pressed");
            }
            for (const button of form.querySelectorAll("[data-onboarding-purpose]")) {
                paint(button, single("use_purpose").value === button.dataset.onboardingPurpose, "aria-checked");
            }
            for (const button of form.querySelectorAll("[data-onboarding-age]")) {
                paint(button, single("age_group").value === button.dataset.onboardingAge, "aria-checked");
            }
        };
        form.addEventListener("click", (event) => {
            const button = event.target instanceof Element ? event.target.closest("button[type='button']") : null;
            if (!button)
                return;
            if (button.dataset.onboardingInterest !== undefined) {
                const categories = button.dataset.onboardingInterest.split(" ");
                interests = categories.some((category) => interests.includes(category))
                    ? interests.filter((category) => !categories.includes(category))
                    : [...interests, ...categories.filter((category) => !interests.includes(category))];
            }
            else if (button.dataset.onboardingPlatform !== undefined) {
                const platform = button.dataset.onboardingPlatform;
                platforms = platforms.includes(platform) ? platforms.filter((value) => value !== platform) : [...platforms, platform];
            }
            else if (button.dataset.onboardingPurpose !== undefined) {
                single("use_purpose").value = button.dataset.onboardingPurpose;
            }
            else if (button.dataset.onboardingAge !== undefined) {
                single("age_group").value = button.dataset.onboardingAge;
            }
            else {
                return;
            }
            writeLists();
            repaint();
        });
        document.addEventListener("memecatch:page-copy", (event) => {
            const optional = event.detail?.onboarding?.optional;
            if (optional)
                form.querySelector("[data-onboarding-optional]").textContent = `(${optional})`;
        });
        const showError = () => {
            const template = document.querySelector("template[data-action-error]");
            const page = document.querySelector("main");
            if (!template || !page)
                return;
            const panel = template.content.firstElementChild.cloneNode(true);
            panel.querySelector("[data-action-retry]")?.addEventListener("click", () => location.reload());
            page.replaceWith(panel);
        };
        const submit = form.querySelector('button[type="submit"]');
        let pending = false;
        form.addEventListener("submit", async (event) => {
            event.preventDefault();
            if (pending)
                return;
            if (!form.reportValidity())
                return;
            pending = true;
            const copy = document.pageCopy?.onboarding;
            const spinner = document.createElement("span");
            spinner.setAttribute("aria-hidden", "true");
            spinner.className = "h-4 w-4 animate-spin rounded-full border-2 border-white/40 border-t-white";
            submit.disabled = true;
            submit.replaceChildren(spinner, copy?.submitting ?? "저장 중…");
            const data = new FormData(form);
            const body = {
                next: String(data.get("next") ?? ""),
                nickname: String(data.get("nickname") ?? ""),
                interests: data.getAll("interests").map(String),
                age_group: String(data.get("age_group") ?? ""),
                use_purpose: String(data.get("use_purpose") ?? ""),
                preferred_platforms: data.getAll("preferred_platforms").map(String),
            };
            try {
                const response = await fetch("/api/account/onboarding", {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    credentials: "same-origin",
                    body: JSON.stringify(body),
                });
                const answer = await response.json();
                if (answer?.redirect) {
                    location.assign(answer.redirect);
                    return;
                }
            }
            catch {
            }
            showError();
        });
    }
}
{
    const pending = document.querySelector('[data-auth-invite="pending"]');
    if (pending) {
        currentUser().then((user) => {
            if (user) {
                pending.remove();
                return;
            }
            const card = pending.firstElementChild;
            card.removeAttribute("aria-hidden");
            for (const link of card.querySelectorAll("[tabindex]"))
                link.removeAttribute("tabindex");
            pending.replaceWith(card);
        });
    }
}
for (const visual of document.querySelectorAll("[data-house-visual]")) {
    const on = visual.dataset.tabOn.split(" ");
    const off = visual.dataset.tabOff.split(" ");
    const panels = {
        card: visual.querySelector('[data-house-panel="card"]'),
        storyboard: visual.querySelector("template[data-house-storyboard]").content.firstElementChild.cloneNode(true),
    };
    visual.addEventListener("click", (event) => {
        const tab = event.target instanceof Element ? event.target.closest("[data-house-tab]") : null;
        if (!tab)
            return;
        for (const button of visual.querySelectorAll("[data-house-tab]")) {
            const active = button === tab;
            button.classList.remove(...(active ? off : on));
            button.classList.add(...(active ? on : off));
        }
        const shown = panels[tab.dataset.houseTab];
        if (!shown.isConnected) {
            const current = Object.values(panels).find((panel) => panel.isConnected);
            current.replaceWith(shown);
        }
    });
}
{
    const ERROR = "콘텐츠를 불러오지 못했습니다.";
    const TIKTOK_UNAVAILABLE = "이 TikTok 콘텐츠를 현재 재생할 수 없습니다.";
    const trusted = (provider, raw) => {
        try {
            const url = new URL(raw);
            if (url.protocol !== "https:")
                return false;
            if (provider === "tiktok")
                return url.hostname === "www.tiktok.com" && url.pathname.startsWith("/player/v1/");
            if (provider === "instagram")
                return url.hostname === "www.instagram.com" && url.pathname.endsWith("/embed/captioned/");
            if (provider === "threads")
                return false;
            return url.hostname === "www.facebook.com" && url.pathname.startsWith("/plugins/");
        }
        catch {
            return false;
        }
    };
    const playerOf = (box, embed) => {
        const frame = document.createElement("iframe");
        if (embed.embedUrl)
            frame.src = embed.embedUrl;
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
            if (!response.ok || !("embedUrl" in data))
                throw new Error("error" in data ? data.error : undefined);
            const ok = provider === "threads"
                ? typeof data.embedHtml === "string" && data.embedHtml.length > 0
                : typeof data.embedUrl === "string" && trusted(provider, data.embedUrl);
            if (data.provider !== provider || !ok)
                throw new Error("안전한 임베드 주소를 확인하지 못했습니다.");
            if (box.dataset.unavailable)
                return;
            const current = box.lastElementChild;
            if (current.localName !== "iframe" || current.src !== (data.embedUrl ?? ""))
                current.replaceWith(playerOf(box, data));
        }
        catch (error) {
            if (box.lastElementChild.localName === "iframe")
                return;
            const copy = copyOf(box);
            showError(box, copy ? copy.error : error instanceof Error && error.message ? error.message : ERROR);
        }
    };
    const watch = (box) => {
        if (box.dataset.social === "tiktok") {
            const frame = box.querySelector("iframe");
            addEventListener("message", (event) => {
                const player = box.querySelector("iframe");
                if (event.origin !== "https://www.tiktok.com" || !player || event.source !== player.contentWindow)
                    return;
                const message = event.data;
                if (!message || typeof message !== "object" || message["x-tiktok-player"] !== true || message.type !== "onPlayerError")
                    return;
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
        if (box.querySelector("iframe") || typeof IntersectionObserver === "undefined") {
            check(box);
            return;
        }
        const observer = new IntersectionObserver((entries) => {
            if (!entries[0]?.isIntersecting)
                return;
            observer.disconnect();
            check(box);
        }, { rootMargin: "200px" });
        observer.observe(box);
    };
    for (const box of document.querySelectorAll("[data-social]"))
        watch(box);
    const YOUTUBE = "https://www.youtube-nocookie.com";
    const players = new Set();
    document.addEventListener("click", (event) => {
        const still = event.target instanceof Element ? event.target.closest("[data-youtube]") : null;
        if (!still)
            return;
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
            if (box.clientWidth && box.clientHeight)
                box.style.setProperty("--player-scale", String(Math.min(box.clientWidth / width, box.clientHeight / height)));
        };
        fit();
        new ResizeObserver(fit).observe(box);
        frame.addEventListener("load", () => {
            frame.contentWindow?.postMessage('{"event":"listening","id":1,"channel":"widget"}', YOUTUBE);
        }, { once: true });
        still.replaceWith(frame);
        players.add(frame);
        frame.focus();
        if (still.dataset.playShortId)
            track("meme_video_play", { short_id: still.dataset.playShortId });
    });
    window.addEventListener("message", (event) => {
        if (event.origin !== YOUTUBE || typeof event.data !== "string")
            return;
        const frame = [...players].find((player) => player.contentWindow === event.source);
        if (!frame)
            return;
        let message;
        try {
            message = JSON.parse(event.data);
        }
        catch {
            return;
        }
        const quality = message?.info?.playbackQuality;
        if (message?.event === "infoDelivery" && typeof quality === "string" && quality !== "unknown")
            frame.parentElement.dataset.quality = quality;
    });
    const checkStill = (image) => {
        const fallback = image.dataset.stillFallback;
        if (!fallback || image.naturalWidth > 120 || image.src === fallback)
            return;
        image.removeAttribute("srcset");
        image.src = fallback;
    };
    const onStill = (event) => {
        if (event.target instanceof HTMLImageElement && event.target.dataset.stillFallback)
            checkStill(event.target);
    };
    document.addEventListener("load", onStill, true);
    document.addEventListener("error", onStill, true);
    for (const image of document.querySelectorAll("img[data-still-fallback]")) {
        if (image.complete)
            checkStill(image);
    }
}
{
    const IMAGE = 'img[data-thumbnail-state="image"]';
    const toFallback = (image) => {
        const template = image.nextElementSibling;
        if (!(template instanceof HTMLTemplateElement) || !template.hasAttribute("data-thumbnail-fallback"))
            return;
        image.replaceWith(template.content.firstElementChild.cloneNode(true));
        template.remove();
    };
    for (const image of document.querySelectorAll(IMAGE)) {
        if (image.complete && image.naturalWidth === 0)
            toFallback(image);
    }
    document.addEventListener("error", (event) => {
        if (event.target instanceof HTMLImageElement && event.target.matches(IMAGE))
            toFallback(event.target);
    }, true);
}
{
    const url = document.body.dataset.deckModule;
    if (url && typeof window.HTMLDialogElement?.prototype.showModal === "function" && typeof ResizeObserver === "function") {
        root.dataset.decks = "";
        document.addEventListener("click", async (event) => {
            const trigger = event.target instanceof Element && event.target.closest("[data-deck-open]");
            if (!trigger || trigger.hasAttribute("aria-busy"))
                return;
            trigger.setAttribute("aria-busy", "true");
            try {
                const { openDeck } = await import(url);
                if (trigger.isConnected && !document.querySelector("dialog[open]"))
                    openDeck(trigger);
            }
            catch {
                const first = trigger.closest("section, main")?.querySelector("a[data-meme-card], a[data-dictionary-entry], a[data-directory-entry]");
                first?.focus();
                delete root.dataset.decks;
            }
            finally {
                trigger.removeAttribute("aria-busy");
            }
        });
    }
}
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
            }
            else
                a.textContent = title;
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
            headings.forEach((heading, index) => { if (heading.getBoundingClientRect().top <= edge)
                active = index; });
            if (last === active)
                return;
            links[last]?.removeAttribute("aria-current");
            links[active].setAttribute("aria-current", "location");
            if (list.scrollWidth > list.clientWidth && !nav.contains(document.activeElement)) {
                const link = links[active];
                const left = link.offsetLeft - (list.clientWidth - link.offsetWidth) / 2;
                list.scrollLeft = left;
            }
            last = active;
        };
        const schedule = () => { if (!pending)
            pending = requestAnimationFrame(update); };
        addEventListener("scroll", schedule, { passive: true });
        addEventListener("resize", schedule);
        update();
    }
}
for (const row of document.querySelectorAll("[data-browse-replies]")) {
    const items = [...row.querySelectorAll("[data-browse-example]")];
    const next = row.querySelector("[data-browse-next]");
    if (!next || items.length < 2)
        continue;
    let index = 0;
    next.hidden = false;
    next.addEventListener("click", () => {
        items[index].hidden = true;
        index = (index + 1) % items.length;
        items[index].hidden = false;
    });
}
for (const picker of document.querySelectorAll("[data-reply-picker]")) {
    const tabs = [...picker.querySelectorAll("[data-scene]")];
    const examples = [...picker.querySelectorAll("[data-reply]")];
    const next = picker.querySelector("[data-next-reply]");
    const position = picker.querySelector("[data-position]");
    const foot = picker.querySelector(".reply-foot");
    if (!tabs.length || !examples.length || !next || !position || !foot)
        continue;
    const positions = new Map();
    let active = examples[0].dataset.reply;
    const show = (scene, advance = 0) => {
        const choices = examples.filter((el) => el.dataset.reply === scene);
        if (!choices.length)
            return;
        active = scene;
        const index = ((positions.get(scene) || 0) + advance + choices.length) % choices.length;
        positions.set(scene, index);
        for (const tab of tabs)
            tab.setAttribute("aria-pressed", String(tab.dataset.scene === scene));
        for (const el of examples)
            el.hidden = el !== choices[index];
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
        if (!target)
            return;
        const scene = target.dataset.reply;
        positions.set(scene, examples.filter((el) => el.dataset.reply === scene).indexOf(target));
        show(scene);
        picker.scrollIntoView?.({ block: "start" });
    };
    for (const tab of tabs)
        tab.addEventListener("click", () => select(tab.dataset.scene));
    next.addEventListener("click", () => select(active, 1));
    picker.querySelector("[data-prev-reply]")?.addEventListener("click", () => select(active, -1));
    show(active);
    fromAddress();
    addEventListener("hashchange", fromAddress);
    picker.querySelector(".reply-tabs").hidden = false;
}
for (const library of document.querySelectorAll("#usage-library")) {
    const tools = library.querySelector(".usage-tools");
    const input = tools.querySelector("input");
    const types = tools.querySelector("[data-usage-type]");
    const scenes = tools.querySelector("[data-usage-scene]");
    const status = library.querySelector("[data-match-count]");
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
            if (!wasFiltering)
                group.expanded = year.open;
            let visible = 0;
            for (const { el, text } of entries) {
                const typeMatches = types.value === "all" || (types.value === "mixed") === el.hasAttribute("data-mixed");
                const sceneMatches = !scenes.value || el.dataset.use === scenes.value;
                el.hidden = !typeMatches || !sceneMatches || !(text.includes(query) || words.every((word) => text.includes(word)));
                const pair = el.querySelector(".usage-match");
                if (pair)
                    pair.hidden = el.hidden || !(query || scenes.value);
                if (!el.hidden)
                    visible++;
            }
            count.textContent = String(visible);
            year.hidden = visible === 0;
            year.open = filtering ? visible > 0 : group.expanded;
            total += visible;
        }
        status.textContent = !filtering ? "" : total ? "검색 결과 " + total + "편" : "맞는 기록이 없어요.";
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
{
    const essay = document.querySelector("article[data-essay]");
    const comparison = essay?.querySelector("[data-essay-compare]");
    if (comparison && typeof IntersectionObserver === "function") {
        const params = { short_id: essay.dataset.essay };
        let visible = false;
        let started = false;
        let timer;
        const update = () => {
            clearTimeout(timer);
            if (document.visibilityState !== "visible")
                return;
            if (!started) {
                track("essay_open", params);
                started = true;
            }
            if (!visible)
                return;
            timer = setTimeout(() => {
                if (document.visibilityState !== "visible")
                    return;
                observer.disconnect();
                document.removeEventListener("visibilitychange", update);
                track("essay_compare", params);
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
{
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    const spring = (CSS.supports("transition-timing-function", "linear(0, 1)")
        && getComputedStyle(root).getPropertyValue("--spring").trim()) || "cubic-bezier(0.34, 1.4, 0.64, 1)";
    const positioned = (element) => {
        if (getComputedStyle(element).position === "static")
            element.style.position = "relative";
    };
    const decoration = (tag, className) => {
        const element = document.createElement(tag);
        element.className = className;
        element.setAttribute("aria-hidden", "true");
        return element;
    };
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
            if (fresh)
                pill.style.transition = "none";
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
                if (!item)
                    return;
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
    if (headerNav)
        pillGroup(headerNav, (nav) => [...nav.querySelectorAll(":scope > a, :scope > [data-menu] > button")], true);
    const index = document.querySelector(".reading-index > div");
    if (index)
        pillGroup(index, (list) => [...list.querySelectorAll(":scope > a")], false);
    const tabs = document.querySelector("[data-site-bottom-nav]");
    tabs?.addEventListener("click", (event) => {
        const link = event.target instanceof Element ? event.target.closest("a") : null;
        if (!link || link.hasAttribute("aria-current") || event.button || event.metaKey || event.ctrlKey || event.shiftKey)
            return;
        link.querySelector("svg")?.classList.add("motion-pop");
        const bar = tabs.querySelector("[data-tab-bar]");
        if (!bar)
            return;
        const from = bar.getBoundingClientRect();
        const to = link.getBoundingClientRect();
        bar.style.translate = `${to.left + to.width / 2 - from.left - from.width / 2}px 0`;
    });
    window.addEventListener("pageshow", (event) => {
        if (!event.persisted || !tabs)
            return;
        tabs.querySelector("[data-tab-bar]")?.style.removeProperty("translate");
        tabs.querySelector(".motion-pop")?.classList.remove("motion-pop");
    });
    for (const button of document.querySelectorAll("[data-save-meme]")) {
        let pressedAt = -Infinity;
        let was = button.getAttribute("aria-pressed");
        button.addEventListener("click", () => {
            pressedAt = performance.now();
        }, true);
        new MutationObserver(() => {
            const now = button.getAttribute("aria-pressed");
            if (now === was)
                return;
            was = now;
            const icon = button.querySelector("svg");
            if (!icon || reduced.matches || performance.now() - pressedAt > 2000)
                return;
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
    const COPIED = { ko: "복사됨", ja: "コピー済み", "zh-Hans": "已复制", "zh-Hant": "已複製" };
    const labelOf = (button) => {
        const last = [...button.childNodes].reverse().find((node) => node.textContent.trim() && (node.nodeType === Node.TEXT_NODE || node.nodeName === "SPAN"));
        if (!last || last.nodeType !== Node.TEXT_NODE)
            return last ?? null;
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
        }
        catch {
        }
        label.textContent = text;
        const to = button.offsetWidth;
        if (from !== to)
            button.animate({ width: [`${from}px`, `${to}px`] }, { duration: 420, easing: spring });
        label.animate([{ translate: `0 ${70 * direction}%`, opacity: 0 }, { translate: "0 0", opacity: 1 }], { duration: 420, easing: spring });
    };
    const idleLabels = new WeakMap();
    new MutationObserver((records) => {
        for (const { target: button } of records) {
            if (!button.matches("[data-copy]"))
                continue;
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
            if (!label)
                continue;
            if (copied) {
                if (!idleLabels.has(button))
                    idleLabels.set(button, label.textContent);
                rollLabel(button, label, COPIED[root.lang] ?? "Copied", 1);
            }
            else if (idleLabels.has(button)) {
                rollLabel(button, label, idleLabels.get(button), -1);
                idleLabels.delete(button);
            }
        }
    }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["data-copied"] });
    for (const rail of document.querySelectorAll(".home-picks, .home-recent, .meme-rail")) {
        const count = rail.children.length;
        if (count < 2 || count > 12)
            continue;
        const dots = decoration("div", "motion-dots");
        dots.hidden = true;
        for (let i = 0; i < count; i += 1)
            dots.append(document.createElement("i"));
        rail.after(dots);
        let frame = 0;
        const update = () => {
            frame = 0;
            const span = rail.scrollWidth - rail.clientWidth;
            dots.hidden = span < 8;
            if (dots.hidden)
                return;
            const at = Math.round((Math.abs(rail.scrollLeft) / span) * (count - 1));
            [...dots.children].forEach((dot, i) => dot.toggleAttribute("data-on", i === at));
        };
        const schedule = () => {
            frame || (frame = requestAnimationFrame(update));
        };
        rail.addEventListener("scroll", schedule, { passive: true });
        new ResizeObserver(schedule).observe(rail);
    }
    if (!reduced.matches && matchMedia("(hover: hover)").matches) {
        for (const link of document.querySelectorAll('[data-frame="footer"] nav a')) {
            if (link.childElementCount)
                continue;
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
    const odometer = (element) => {
        const text = element.textContent.trim();
        if (reduced.matches || !/\d/.test(text) || text.length > 12)
            return;
        if (getComputedStyle(element).display === "inline")
            element.style.display = "inline-block";
        positioned(element);
        const columns = decoration("span", "motion-odo");
        const digits = text.replace(/\D/g, "").length;
        let seen = 0;
        for (const letter of text) {
            const column = document.createElement("i");
            if (/\d/.test(letter)) {
                seen += 1;
                column.dataset.to = letter;
                column.style.setProperty("--wait", `${(digits - seen) * 70}ms`);
            }
            else {
                column.dataset.ch = letter;
            }
            columns.append(column);
        }
        element.dataset.rolling = "";
        element.append(columns);
        requestAnimationFrame(() => requestAnimationFrame(() => {
            for (const column of columns.children)
                if (column.dataset.to)
                    column.style.setProperty("--d", column.dataset.to);
        }));
        setTimeout(() => {
            columns.remove();
            delete element.dataset.rolling;
        }, 1100 + digits * 70);
    };
    const inView = new IntersectionObserver((entries) => {
        for (const entry of entries) {
            if (!entry.isIntersecting)
                continue;
            inView.unobserve(entry.target);
            odometer(entry.target);
        }
    }, { threshold: 0.6 });
    for (const element of document.querySelectorAll("[data-odometer]"))
        inView.observe(element);
    if ([...document.querySelectorAll("template")].some((template) => template.content.querySelector("[data-odometer]"))) {
        new MutationObserver((records) => {
            for (const { addedNodes } of records) {
                for (const node of addedNodes) {
                    if (!(node instanceof Element))
                        continue;
                    for (const element of node.querySelectorAll("[data-odometer]"))
                        inView.observe(element);
                }
            }
        }).observe(document.body, { subtree: true, childList: true });
    }
    const WORD_FIRST_MS = 3200;
    const WORD_HOLD_MS = 2400;
    for (const word of document.querySelectorAll("[data-word-roll]")) {
        const words = [word.textContent, ...word.dataset.wordRoll.split("|").filter(Boolean)];
        const heading = word.closest("h1, h2, p");
        if (reduced.matches || words.length < 2 || !heading)
            continue;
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
                await Promise.all(leaving.map((cell, i) => cell.animate([{ translate: "0 0" }, { translate: "0 -115%" }], { duration: 240, delay: i * 30, easing: "cubic-bezier(0.4, 0, 1, 1)", fill: "forwards" }).finished));
                const arriving = letters(words[next]);
                word.replaceChildren(...arriving);
                const to = word.offsetWidth;
                word.animate({ width: [`${from}px`, `${to}px`] }, { duration: 520, easing: spring });
                await Promise.all(arriving.map((cell, i) => cell.animate([{ translate: "0 115%" }, { translate: "0 0" }], { duration: 520, delay: i * 45, easing: spring, fill: "backwards" }).finished));
            }
            catch {
            }
            word.textContent = words[next];
            delete word.dataset.rolling;
            at = next;
            if (at)
                setTimeout(turn, WORD_HOLD_MS);
        };
        setTimeout(turn, WORD_FIRST_MS);
    }
}
})();
