// components/attribution-tracker.tsx: once per session, where the visitor
// came from. The rules are lib/attribution.ts itself (lib.attribution).
if (measureVisits) {
  const FIRST_TOUCH_KEY = "mc:attr:first";
  const SESSION_TOUCH_KEY = "mc:attr:session";
  const readTouch = (area, key) => {
    try {
      const parsed = JSON.parse(storage.get(area, key) ?? "null");
      return parsed && typeof parsed.source === "string" ? parsed : null;
    } catch {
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
  if (isNewUser) storage.set("localStorage", FIRST_TOUCH_KEY, JSON.stringify(firstTouch));
  storage.set("sessionStorage", SESSION_TOUCH_KEY, JSON.stringify(sessionTouch));
  const acquisition = {
    ...toEventParams(sessionTouch),
    ...toEventParams(firstTouch, "first_"),
    landing_page: measuredPath.slice(0, 100),
    is_returning: isNewUser ? "false" : "true",
  };
  if (sessionExpired) track("traffic_source", acquisition);
  // The session's and the first visit's source on every PostHog event: an
  // in-app browser and other sources PostHog cannot read from the address.
  withPostHog((posthog) => posthog.register_for_session({
    ...toEventParams(sessionTouch, "session_"),
    ...toEventParams(firstTouch, "first_"),
  }));
}
