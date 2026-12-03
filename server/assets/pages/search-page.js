(() => {
"use strict";
const lib = {};
lib.analytics = { track: (...args) => window.memecatch.track(...args) };
lib.searchSuggestions = (() => {
function createSearchSuggestionCache() {
    const entries = new Map();
    const ttlMs = 30000;
    const maxEntries = 32;
    return {
        get(query) {
            const entry = entries.get(query);
            if (!entry)
                return undefined;
            entries.delete(query);
            if (entry.expiresAt <= Date.now())
                return undefined;
            entries.set(query, entry);
            return entry.items;
        },
        set(query, items) {
            entries.delete(query);
            entries.set(query, { items, expiresAt: Date.now() + ttlMs });
            if (entries.size > maxEntries)
                entries.delete(entries.keys().next().value);
        },
    };
}
return { createSearchSuggestionCache };
})();
lib.referenceSearch = (() => {
const FALLBACK_MESSAGE = "의미 검색이 준비되지 않아 이름·별칭 검색 결과를 보여드려요.";
const REASONS = new Set(["disabled", "model_unavailable", "index_empty", "rpc_unavailable"]);
const SHORT_ID = /^[a-zA-Z0-9]{1,32}$/;
const memePath = (item) => `/memes/${item.short_id}-${encodeURIComponent(item.slug)}`;
function el(tag, className, text) {
    const node = document.createElement(tag);
    if (className)
        node.className = className;
    if (text !== undefined)
        node.textContent = text;
    return node;
}
function readResult(value) {
    const valid = value && typeof value === "object" && (value.mode === "hybrid" || value.mode === "keyword")
        && Array.isArray(value.items) && value.items.length <= 12
        && (value.reason === undefined || (typeof value.reason === "string" && REASONS.has(value.reason)));
    if (!valid)
        throw new Error("invalid_response");
    const items = value.items.map((row) => {
        const ok = row && typeof row === "object" && typeof row.id === "string" && row.id.trim()
            && typeof row.short_id === "string" && SHORT_ID.test(row.short_id)
            && typeof row.slug === "string" && row.slug.trim()
            && typeof row.title === "string" && row.title.trim() && typeof row.summary === "string";
        if (!ok)
            throw new Error("invalid_item");
        memePath(row);
        return row;
    });
    return { mode: value.mode, reason: value.reason, items };
}
function referenceSearch(section, initialQuery) {
    const button = section.querySelector("button");
    const label = button.textContent;
    const status = section.querySelector('[role="status"]');
    let query = initialQuery;
    let request = null;
    function show(state) {
        button.textContent = state.status === "pending" ? "검색 취소" : label;
        status.replaceChildren();
        section.querySelectorAll("[data-reference-out]").forEach((node) => node.remove());
        const line = (text) => status.append(el("p", "", text));
        if (state.status === "pending")
            line("참고할 밈을 찾고 있어요.");
        if (state.status === "cancelled")
            line("검색을 취소했어요.");
        if (state.status === "ready" && state.result.mode === "keyword")
            line(FALLBACK_MESSAGE);
        if (state.status === "ready" && state.result.items.length === 0) {
            line(state.result.reason === "index_empty"
                ? "아직 참고 자료가 준비되지 않았어요. 다른 검색어로 찾아보세요."
                : "참고할 밈을 찾지 못했어요. 다른 검색어로 찾아보세요.");
        }
        if (state.status === "error") {
            const alert = el("p", "mt-3 text-sm text-muted", "밈을 찾지 못했어요. 잠시 후 다시 시도해 주세요.");
            alert.setAttribute("role", "alert");
            alert.dataset.referenceOut = "";
            section.append(alert);
        }
        if (state.status === "ready" && state.result.items.length > 0) {
            const list = el("ul", "mt-3 grid gap-2 sm:grid-cols-2");
            list.dataset.referenceOut = "";
            for (const item of state.result.items) {
                const link = el("a", "block rounded-xl border border-border p-3 hover:border-accent focus-visible:outline-2 focus-visible:outline-accent");
                link.href = memePath(item);
                link.append(el("span", "block font-semibold", item.title), el("span", "mt-1 block text-sm text-muted", item.summary));
                const row = el("li");
                row.append(link);
                list.append(row);
            }
            section.append(list);
        }
    }
    function abort() {
        request?.abort();
        request = null;
    }
    button.addEventListener("click", async () => {
        if (request) {
            abort();
            show({ status: "cancelled" });
            return;
        }
        if (button.disabled)
            return;
        const controller = new AbortController();
        request = controller;
        show({ status: "pending" });
        try {
            const response = await fetch("/api/memes/semantic-search", {
                method: "POST", headers: { "content-type": "application/json" },
                body: JSON.stringify({ query, limit: 12 }), cache: "no-store", signal: controller.signal,
            });
            if (!response.ok)
                throw new Error("request_failed");
            const value = await response.json();
            if (controller.signal.aborted || request !== controller)
                return;
            show({ status: "ready", result: readResult(value) });
        }
        catch {
            if (controller.signal.aborted || request !== controller)
                return;
            show({ status: "error" });
        }
        finally {
            if (request === controller)
                request = null;
        }
    });
    return {
        abort,
        reset(next) {
            abort();
            query = next;
            button.disabled = !(next.length >= 2 && next.length <= 120);
            show({ status: "idle" });
        },
    };
}
return { referenceSearch };
})();
const { createSearchSuggestionCache } = lib.searchSuggestions;
const { track } = lib.analytics;
const { referenceSearch } = lib.referenceSearch;
{
    const main = document.querySelector("main[data-search-page]");
    const box = main?.querySelector("[data-search-box]");
    if (main && box) {
        const RECENT_KEY = "mc_recent_searches";
        const MAX_RECENT = 8;
        const DEBOUNCE_MS = 300;
        const SETTLE_MS = 900;
        const MAX_QUERY_LENGTH = 64;
        const LISTBOX_ID = "search-suggest-listbox";
        const config = JSON.parse(box.dataset.searchBox);
        const COPY = config.copy ?? {
            suggestionLabel: "자동완성 결과",
            loading: "검색 중…",
            noMatches: "일치하는 밈이 없어요",
            recent: "최근 검색어",
            clearRecent: "전체 지우기",
            popular: "인기 검색어",
            emptyHint: "밈 이름, 초성, 기억나는 대사로 찾아보세요",
            removeRecent: "최근 검색어 삭제",
        };
        const CHIP = "hover-glow-flame inline-flex min-h-11 items-center rounded-full border border-border bg-surface px-3.5 text-sm font-medium text-muted hover:text-accent active:scale-[0.97] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";
        const OPTION = "flex min-h-12 cursor-pointer items-center gap-2.5 rounded-xl border px-3 py-2 transition-[background-color,border-color,opacity]";
        const OPTION_ACTIVE = "border-flame-500/50 bg-surface-2 opacity-100";
        const OPTION_IDLE = "border-transparent opacity-85 hover:border-border hover:bg-surface-2 hover:opacity-100";
        const { popular } = config;
        const initial = JSON.parse(main.dataset.searchPage);
        const BODY = initial.body ?? "/_axum/search/body";
        const input = box.querySelector("#search-q");
        const form = box.querySelector("form");
        const clearSearch = box.querySelector("[data-search-clear]");
        const tags = box.querySelector("template[data-search-tags]").content;
        const cache = createSearchSuggestionCache();
        const content = main.querySelector("[data-search-content]");
        const progress = main.querySelector("[data-search-progress]");
        const el = (tag, className, text) => {
            const node = document.createElement(tag);
            if (className)
                node.className = className;
            if (text !== undefined)
                node.textContent = text;
            return node;
        };
        const loadRecent = () => {
            try {
                const parsed = JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]");
                return Array.isArray(parsed) ? parsed.filter((value) => typeof value === "string") : [];
            }
            catch {
                return [];
            }
        };
        const saveRecent = (list) => {
            try {
                localStorage.setItem(RECENT_KEY, JSON.stringify(list));
            }
            catch {
            }
        };
        let recent = loadRecent();
        let open = false;
        let composing = false;
        let suggestions = [];
        let loading = false;
        let activeIndex = -1;
        let lastPushed = input.value.trim();
        let displayedQuery = lastPushed;
        let suggestTimer = 0;
        let suggestRequest = null;
        let pushTimer = 0;
        let menu = null;
        const trimmed = () => input.value.trim();
        function render() {
            menu?.remove();
            menu = null;
            input.setAttribute("aria-expanded", String(open));
            if (activeIndex >= 0)
                input.setAttribute("aria-activedescendant", `search-suggest-option-${activeIndex}`);
            else
                input.removeAttribute("aria-activedescendant");
            if (!open)
                return;
            menu = el("div", "glass-panel menu-pop absolute inset-x-0 top-[calc(100%+8px)] z-20 max-h-[70vh] overflow-y-auto rounded-2xl p-2 shadow-xl");
            if (trimmed())
                menu.append(listbox());
            else
                menu.append(terms());
            box.append(menu);
        }
        function listbox() {
            const list = el("ul", "flex flex-col gap-0.5");
            list.id = LISTBOX_ID;
            list.setAttribute("role", "listbox");
            list.setAttribute("aria-label", COPY.suggestionLabel);
            suggestions.forEach((item, index) => {
                const option = el("li", `${OPTION} ${index === activeIndex ? OPTION_ACTIVE : OPTION_IDLE}`);
                option.id = `search-suggest-option-${index}`;
                option.setAttribute("role", "option");
                option.setAttribute("aria-selected", String(index === activeIndex));
                const text = el("span", "min-w-0 flex-1");
                text.append(el("span", "block truncate text-[15px] font-bold", item.title), el("span", "block truncate text-[13px] text-muted", item.summary));
                option.append(text);
                const tag = tags.querySelector(`[data-category="${CSS.escape(String(item.category))}"]`)?.firstElementChild;
                if (tag)
                    option.append(tag.cloneNode(true));
                option.addEventListener("mouseenter", () => {
                    activeIndex = index;
                    render();
                });
                option.addEventListener("click", () => selectSuggestion(item));
                list.append(option);
            });
            if (suggestions.length === 0)
                list.append(el("li", "px-3 py-6 text-center text-sm text-muted", loading ? COPY.loading : COPY.noMatches));
            return list;
        }
        function terms() {
            const root = el("div", "flex flex-col gap-4 p-1");
            if (recent.length > 0) {
                const group = el("div");
                const head = el("div", "flex items-center justify-between px-1");
                const clear = el("button", "min-h-11 text-xs font-medium text-muted underline-offset-2 hover:text-accent hover:underline", COPY.clearRecent);
                clear.type = "button";
                clear.addEventListener("click", () => setRecent([]));
                head.append(el("span", "text-xs font-bold text-muted", COPY.recent), clear);
                const list = el("ul", "mt-1.5 flex flex-wrap gap-2");
                for (const term of recent) {
                    const chip = el("span", "inline-flex min-h-11 items-center gap-1 rounded-full border border-border bg-surface pl-3.5 pr-1.5 text-sm font-medium text-muted");
                    const pick = el("button", "max-w-[9rem] truncate text-left", term);
                    pick.type = "button";
                    pick.addEventListener("click", () => selectTerm(term));
                    const remove = el("button", "flex size-7 shrink-0 items-center justify-center rounded-full text-muted/70 transition-colors hover:bg-surface-2 hover:text-foreground");
                    remove.type = "button";
                    remove.setAttribute("aria-label", `${COPY.removeRecent} '${term}'`);
                    remove.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true" class="size-3.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m6 6 12 12M18 6 6 18"></path></svg>';
                    remove.addEventListener("click", () => setRecent(recent.filter((value) => value !== term)));
                    chip.append(pick, remove);
                    const item = el("li");
                    item.append(chip);
                    list.append(item);
                }
                group.append(head, list);
                root.append(group);
            }
            if (popular.length > 0) {
                const group = el("div");
                const list = el("ul", "mt-1.5 flex flex-wrap gap-2");
                for (const term of popular) {
                    const chip = el("button", CHIP, term);
                    chip.type = "button";
                    chip.addEventListener("click", () => selectTerm(term));
                    const item = el("li");
                    item.append(chip);
                    list.append(item);
                }
                group.append(el("span", "px-1 text-xs font-bold text-muted", COPY.popular), list);
                root.append(group);
            }
            if (recent.length === 0 && popular.length === 0)
                root.append(el("p", "px-1 py-4 text-center text-sm text-muted", COPY.emptyHint));
            return root;
        }
        function setRecent(list) {
            recent = list;
            saveRecent(list);
            render();
        }
        function recordRecent(term) {
            const value = term.trim();
            if (value)
                setRecent([value, ...recent.filter((item) => item !== value)].slice(0, MAX_RECENT));
        }
        function suggest() {
            clearTimeout(suggestTimer);
            suggestRequest?.abort();
            suggestRequest = null;
            const query = trimmed();
            if (!query || !open || composing) {
                suggestions = [];
                activeIndex = -1;
                loading = false;
                return;
            }
            loading = true;
            const controller = new AbortController();
            suggestRequest = controller;
            suggestTimer = setTimeout(async () => {
                const cached = cache.get(query);
                let items = cached;
                if (!items) {
                    try {
                        items = await fetchSuggestions(query, controller.signal);
                        cache.set(query, items);
                    }
                    catch {
                        items = [];
                    }
                }
                if (controller.signal.aborted)
                    return;
                suggestRequest = null;
                suggestions = items;
                activeIndex = -1;
                loading = false;
                render();
            }, DEBOUNCE_MS);
        }
        async function fetchSuggestions(query, signal) {
            const response = await fetch(`/_axum/search/suggestions?q=${encodeURIComponent(query)}`, { signal });
            if (!response.ok)
                throw new Error(String(response.status));
            const items = await response.json();
            if (!Array.isArray(items))
                throw new Error("search suggestions");
            return items;
        }
        function goTo(term) {
            const value = term.trim();
            clearTimeout(pushTimer);
            lastPushed = value;
            history.replaceState(history.state, "", value ? `${location.pathname}?q=${encodeURIComponent(value)}` : location.pathname);
            void refresh(value);
        }
        function schedulePush() {
            clearTimeout(pushTimer);
            if (composing || (trimmed() === lastPushed && lastPushed === displayedQuery))
                return;
            pushTimer = setTimeout(() => goTo(trimmed()), DEBOUNCE_MS);
        }
        let bodyRequest = null;
        async function refresh(query) {
            bodyRequest?.abort();
            const controller = new AbortController();
            bodyRequest = controller;
            content?.setAttribute("aria-busy", "true");
            if (progress)
                progress.textContent = "검색 중이에요.";
            try {
                const response = await fetch(`${BODY}${query ? `?q=${encodeURIComponent(query)}` : ""}`, {
                    credentials: "same-origin",
                    signal: controller.signal,
                });
                if (!response.ok)
                    throw new Error(String(response.status));
                const body = await response.json();
                if (bodyRequest !== controller || query !== trimmed())
                    return;
                reference?.abort();
                aiSearch?.abort();
                const template = document.createElement("template");
                template.innerHTML = body.html;
                if (content) {
                    content.replaceChildren(template.content);
                }
                else {
                    const anchor = box.parentElement;
                    while (anchor.nextSibling)
                        anchor.nextSibling.remove();
                    anchor.after(template.content);
                }
                displayedQuery = query;
                bindResults(query);
                settle(query, body.results);
                if (progress)
                    progress.textContent = query ? `검색 결과 ${body.results}개` : "";
            }
            catch {
                if (bodyRequest === controller && query === trimmed())
                    location.reload();
            }
            finally {
                if (bodyRequest === controller) {
                    bodyRequest = null;
                    content?.removeAttribute("aria-busy");
                }
            }
        }
        function selectSuggestion(item) {
            track("search_suggest_click", { query: trimmed(), meme_short_id: item.short_id });
            recordRecent(trimmed());
            open = false;
            render();
            location.assign(item.href);
        }
        function selectTerm(term) {
            input.value = term;
            syncInput();
            recordRecent(term);
            goTo(term);
            open = false;
            suggest();
            render();
        }
        let lastQuery = trimmed();
        function syncInput() {
            const query = trimmed();
            if (clearSearch)
                clearSearch.hidden = input.value.length === 0;
            if (query !== lastQuery) {
                suggestions = [];
                activeIndex = -1;
                aiSearch?.syncQuery(query);
            }
            lastQuery = query;
        }
        input.addEventListener("input", () => {
            syncInput();
            schedulePush();
            suggest();
            render();
        });
        input.addEventListener("compositionstart", () => {
            composing = true;
            suggest();
            render();
        });
        input.addEventListener("compositionend", () => {
            composing = false;
            syncInput();
            schedulePush();
            suggest();
            render();
        });
        input.addEventListener("focus", () => {
            if (open)
                return;
            open = true;
            suggest();
            render();
        });
        input.addEventListener("keydown", (event) => {
            if (composing || event.isComposing || event.keyCode === 229) {
                if (event.key === "Enter")
                    event.preventDefault();
                return;
            }
            if (!open || !trimmed())
                return;
            if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                if (suggestions.length === 0)
                    return;
                event.preventDefault();
                const step = event.key === "ArrowDown" ? 1 : -1;
                activeIndex = (activeIndex + step + suggestions.length) % suggestions.length;
                render();
            }
            else if (event.key === "Enter") {
                if (activeIndex >= 0 && suggestions[activeIndex]) {
                    event.preventDefault();
                    selectSuggestion(suggestions[activeIndex]);
                }
            }
            else if (event.key === "Escape") {
                open = false;
                activeIndex = -1;
                suggest();
                render();
            }
        });
        form.addEventListener("submit", (event) => {
            event.preventDefault();
            if (composing)
                return;
            recordRecent(trimmed());
            open = false;
            suggest();
            render();
            goTo(trimmed());
        });
        main.addEventListener("click", (event) => {
            if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey)
                return;
            const example = event.target.closest("[data-search-example]");
            if (example) {
                event.preventDefault();
                selectTerm(example.dataset.searchExample);
                input.focus();
                open = false;
                suggest();
                render();
            }
            else if (event.target.closest("[data-search-clear]")) {
                event.preventDefault();
                selectTerm("");
                input.focus();
            }
        });
        document.addEventListener("mousedown", (event) => {
            if (open && !box.contains(event.target)) {
                open = false;
                suggest();
                render();
            }
        });
        box.addEventListener("focusout", (event) => {
            if (event.relatedTarget && !box.contains(event.relatedTarget)) {
                open = false;
                suggest();
                render();
            }
        });
        let lastFired = null;
        let settleTimer = 0;
        function settle(query, results) {
            clearTimeout(settleTimer);
            if (!query)
                return;
            settleTimer = setTimeout(() => {
                if (lastFired === query)
                    return;
                lastFired = query;
                const q = query.slice(0, MAX_QUERY_LENGTH);
                track("search_submit", { query: q, result_count: results });
                if (results === 0)
                    track("search_no_result", { query: q });
            }, SETTLE_MS);
        }
        let reference = null;
        let aiSearch = null;
        function bindResults(query) {
            const referenceSection = main.querySelector("[data-search-reference]");
            reference = referenceSection ? referenceSearch(referenceSection, query) : null;
            const aiSection = main.querySelector("[data-search-ai]");
            aiSearch = aiSection ? bindAiSearch(aiSection, query) : null;
        }
        function bindAiSearch(section, query) {
            const button = section.querySelector("[data-search-ai-button]");
            const status = section.querySelector("[data-search-ai-status]");
            const results = section.querySelector("[data-search-ai-results]");
            const label = button.textContent;
            const valid = query.length >= 2 && query.length <= 120;
            let request = null;
            function abort() {
                request?.abort();
                request = null;
                results.removeAttribute("aria-busy");
                button.textContent = label;
            }
            function announce(message) {
                status.classList.toggle("mt-3", Boolean(message));
                status.textContent = message;
            }
            function resultList(title, links) {
                if (links.length === 0)
                    return;
                const list = el("ul", "mt-2 grid gap-2 sm:grid-cols-2");
                for (const link of links) {
                    const item = el("li", "min-w-0");
                    item.append(link);
                    list.append(item);
                }
                results.append(el("h3", "mt-4 text-sm font-bold", title), list);
            }
            function linkCard(title, description, href) {
                const link = el("a", "block h-full min-h-11 rounded-xl border border-border bg-surface p-3 hover:border-accent focus-visible:outline-2 focus-visible:outline-accent");
                link.href = href;
                link.append(el("span", "block break-words font-semibold", title));
                if (description)
                    link.append(el("span", "mt-1 block break-words text-sm text-muted", description));
                return link;
            }
            function show({ items, sources }) {
                if (!Array.isArray(items) || !Array.isArray(sources))
                    throw new Error("invalid_ai_search");
                const seen = new Set();
                const matches = [];
                for (const item of items) {
                    if (!item || typeof item.title !== "string" || !item.title.trim()
                        || typeof item.short_id !== "string" || !/^[a-zA-Z0-9]{1,32}$/.test(item.short_id)
                        || typeof item.slug !== "string" || !item.slug.trim() || seen.has(item.short_id))
                        continue;
                    seen.add(item.short_id);
                    matches.push(linkCard(item.title, typeof item.summary === "string" ? item.summary : "", `/memes/${item.short_id}-${encodeURIComponent(item.slug)}`));
                }
                const findings = [];
                for (const item of sources) {
                    if (!item || typeof item.title !== "string" || !item.title.trim() || typeof item.url !== "string")
                        continue;
                    let url;
                    try {
                        url = new URL(item.url);
                    }
                    catch {
                        continue;
                    }
                    if (url.protocol !== "https:" || url.username || url.password || seen.has(url.href))
                        continue;
                    seen.add(url.href);
                    const link = linkCard(item.title, url.hostname, url.href);
                    link.target = "_blank";
                    link.rel = "noopener noreferrer";
                    findings.push(link);
                }
                resultList("밈캐치에서 찾은 밈", matches);
                resultList("웹에서 찾은 출처", findings);
                announce(matches.length + findings.length > 0
                    ? `밈캐치에서 ${matches.length}개, 웹에서 출처 ${findings.length}개를 찾았어요.`
                    : "관련 밈을 찾지 못했어요. 기억나는 대사나 장면을 더 넣어보세요.");
            }
            button.addEventListener("click", async () => {
                if (request) {
                    abort();
                    announce("AI 검색을 취소했어요.");
                    return;
                }
                if (button.disabled || query !== trimmed())
                    return;
                const controller = new AbortController();
                request = controller;
                results.replaceChildren();
                results.setAttribute("aria-busy", "true");
                button.textContent = "AI 검색 취소";
                announce("관련 밈과 출처를 찾고 있어요.");
                try {
                    const response = await fetch("/api/memes/ai-search", {
                        method: "POST",
                        headers: { "content-type": "application/json" },
                        body: JSON.stringify({ query }),
                        cache: "no-store",
                        signal: controller.signal,
                    });
                    if (request !== controller)
                        return;
                    if (response.status === 429) {
                        announce("AI 검색 요청이 많아요. 잠시 후 다시 시도해 주세요.");
                        return;
                    }
                    if (!response.ok)
                        throw new Error("ai_search_failed");
                    const data = await response.json();
                    if (request === controller)
                        show(data);
                }
                catch {
                    if (request === controller)
                        announce("AI 검색에 연결하지 못했어요. 잠시 후 다시 시도해 주세요.");
                }
                finally {
                    if (request === controller)
                        abort();
                }
            });
            return {
                abort,
                syncQuery(value) {
                    button.disabled = !valid || value !== query;
                    if (value !== query) {
                        abort();
                        results.replaceChildren();
                        announce("");
                    }
                },
            };
        }
        bindResults(initial.query);
        settle(initial.query, initial.results);
        if (document.activeElement === input) {
            open = true;
            render();
        }
    }
}
})();
