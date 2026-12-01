import { setTimeout as wait } from "node:timers/promises";

const ORIGIN = "https://opendict.korean.go.kr";
const REQUEST_INTERVAL_MS = 500;
const REQUEST_TIMEOUT_MS = 8000;
const MAX_ATTEMPTS = 3;
const MAX_RETRY_WAIT_MS = 10_000;

class OpenDictError extends Error {
  constructor(message, retryAfterMs = null) {
    super(message);
    this.retryAfterMs = retryAfterMs;
  }
}

function integer(value, min, max = Number.MAX_SAFE_INTEGER) {
  const number = typeof value === "string" && /^\d+$/.test(value) ? Number(value) : value;
  if (!Number.isSafeInteger(number) || number < min || number > max) {
    throw new OpenDictError("우리말샘 응답의 번호 형식이 올바르지 않습니다");
  }
  return number;
}

function text(value) {
  if (typeof value !== "string" || !value.trim() || value.includes("\0")) {
    throw new OpenDictError("우리말샘 응답의 필수 텍스트가 올바르지 않습니다");
  }
  return value;
}

function optionalText(value) {
  return value == null || value === "" ? null : text(value);
}

// Only word senses are read. Preserve definition whitespace and punctuation.
export function parseSearchResponse(payload) {
  if (payload?.error) {
    const code = integer(payload.error.error_code, 0, 999);
    throw new OpenDictError("우리말샘 API 오류 " + code, code === 0 ? 0 : null);
  }
  const channel = payload?.channel;
  const total = integer(channel?.total, 0);
  integer(channel?.start, total === 0 ? 0 : 1, 1);
  const count = integer(channel?.num, 0, 100);
  const items = channel.item ?? [];
  if (!Array.isArray(items) || items.length !== count || count > total) {
    throw new OpenDictError("우리말샘 응답의 항목 수가 올바르지 않습니다");
  }
  const entries = items.map((item) => {
    const sense = item?.sense;
    const targetCode = integer(sense?.target_code, 1);
    const link = ORIGIN + "/dictionary/view?sense_no=" + targetCode;
    if (sense.link !== link) {
      throw new OpenDictError("우리말샘 응답의 원문 링크가 대상 코드와 일치하지 않습니다");
    }
    return {
      headword: text(item.word),
      targetCode,
      senseNo: integer(sense.sense_no, 0, 999),
      definition: text(sense.definition),
      partOfSpeech: optionalText(sense.pos),
      originalWord: optionalText(sense.origin),
      link,
      category: text(sense.type),
    };
  });
  if (new Set(entries.map((entry) => entry.targetCode)).size !== entries.length) {
    throw new OpenDictError("우리말샘 응답에 중복된 대상 코드가 있습니다");
  }
  return { total, entries };
}

function retryDelay(value) {
  if (!value) return 0;
  const millis = /^\d+$/.test(value) ? Number(value) * 1000 : Date.parse(value) - Date.now();
  return Number.isNaN(millis) ? 0 : Math.max(0, millis);
}

// One client is used serially for the pilot, including retries.
export function createOpenDictSearch(key, {
  request = fetch,
  pause = wait,
  now = () => performance.now(),
} = {}) {
  if (!key?.trim()) throw new OpenDictError("OPENDICT_API_KEY를 설정하세요");
  let lastStart = -Infinity;

  async function requestPage(url) {
    let response;
    try {
      response = await request(url, {
        redirect: "error",
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
        headers: { Accept: "application/json" },
      });
    } catch {
      // Fetch errors can include the request URL, which contains the key.
      throw new OpenDictError("우리말샘 연결 또는 응답 시간 초과", 0);
    }
    if (!response.ok) {
      await response.body?.cancel().catch(() => {});
      const status = response.status;
      const retry = status === 429 || status >= 500 ? retryDelay(response.headers.get("retry-after")) : null;
      throw new OpenDictError("우리말샘 HTTP 오류 " + status, retry);
    }
    let body;
    try {
      body = await response.text();
    } catch {
      throw new OpenDictError("우리말샘 응답 본문 수신 실패", 0);
    }
    let payload;
    try {
      payload = JSON.parse(body);
    } catch {
      throw new OpenDictError("우리말샘 응답이 JSON 형식이 아닙니다");
    }
    return parseSearchResponse(payload);
  }

  return async (query) => {
    const url = new URL("/api/search", ORIGIN);
    url.search = new URLSearchParams({
      key, q: query, req_type: "json", advanced: "y", target: "1",
      method: "exact", type1: "word,phrase,idiom,proverb", type3: "general",
      sort: "dict", num: "100",
    });
    let retryAfterMs = 0;
    for (let attempt = 1; ; attempt++) {
      const delay = Math.max(retryAfterMs, REQUEST_INTERVAL_MS - (now() - lastStart));
      if (delay > 0) await pause(Math.ceil(delay));
      lastStart = now();
      try {
        return await requestPage(url);
      } catch (error) {
        if (attempt === MAX_ATTEMPTS || error.retryAfterMs == null || error.retryAfterMs > MAX_RETRY_WAIT_MS) {
          throw error;
        }
        retryAfterMs = Math.max(error.retryAfterMs, REQUEST_INTERVAL_MS * 2 ** attempt);
      }
    }
  };
}
