// Chromium follows redirects outside Playwright's route handler. Keep every
// hop, including redirects from form submissions, inside one loopback fixture.
// A context without its own verified proxy must never navigate.
import { once } from "node:events";
import { createServer, request } from "node:http";
import { fixtureUrl, hasAdMarkup, localOrigin } from "../../scripts/qa-browser.mjs";

export const launchOptions = {
  args: [
    "--disable-background-networking",
    "--disable-quic",
    "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
    "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
    "--proxy-server=http://127.0.0.1:1",
  ],
};

const active = new Map();
const html = /^(?:text\/html|application\/xhtml\+xml)/i;

export async function localProxy(baseURL) {
  const origin = localOrigin(baseURL);
  const upstream = new URL(origin);
  if (upstream.protocol !== "http:" || upstream.hostname !== "127.0.0.1") {
    throw new Error("Use the behaviour runner's HTTP IPv4 loopback fixture.");
  }
  let unsafe = false;
  const proxy = createServer((req, res) => {
    const deny = () => { res.writeHead(403, { "Content-Type": "text/plain" }); res.end("Blocked by local QA"); };
    if (unsafe) return deny();
    let url;
    try {
      url = fixtureUrl(origin, req.url);
    } catch {
      return deny();
    }
    const headers = { ...req.headers, host: upstream.host, "accept-encoding": "identity" };
    delete headers["proxy-connection"];
    delete headers["proxy-authorization"];
    // Pin the socket destination. Never connect to a host from a browser
    // header or Location value. Node's http.request follows no redirects.
    const relay = request(upstream, { method: req.method, path: url.pathname + url.search, headers }, response => {
      response.on("error", () => res.destroy());
      const { location, "content-type": type, "content-encoding": encoding } = response.headers;
      if (location) {
        try {
          fixtureUrl(origin, new URL(location, url));
        } catch {
          response.resume();
          return deny();
        }
      }
      if (!html.test(type ?? "")) {
        res.writeHead(response.statusCode, response.headers);
        response.pipe(res);
        return;
      }
      const chunks = [];
      response.on("data", chunk => chunks.push(chunk));
      response.on("end", () => {
        const body = Buffer.concat(chunks);
        if (unsafe || (encoding && encoding !== "identity") || hasAdMarkup(body.toString())) {
          unsafe = true;
          return deny();
        }
        res.writeHead(response.statusCode, response.headers);
        res.end(body);
      });
    });
    relay.on("error", () => res.destroy());
    req.on("error", () => relay.destroy());
    req.pipe(relay);
  });
  // Playwright's APIRequestContext sends CONNECT even for plain HTTP.
  // Never open a tunnel: parse its HTTP inside this same checked server.
  proxy.on("connect", (req, socket, head) => {
    if (req.url !== upstream.host || head.length) return socket.destroy();
    socket.write("HTTP/1.1 200 Connection Established\r\n\r\n");
    proxy.emit("connection", socket);
  });
  proxy.on("upgrade", (_, socket) => socket.destroy());
  proxy.listen(0, "127.0.0.1");
  await once(proxy, "listening");
  const server = "http://127.0.0.1:" + proxy.address().port;
  active.set(server, origin);
  return {
    proxy: { server, bypass: "<-loopback>" },
    check() {
      if (unsafe) throw new Error("Refused an ad-enabled or unreadable QA page.");
    },
    close() {
      active.delete(server);
      proxy.closeAllConnections();
      proxy.close();
    },
  };
}

export async function guardLocalBrowser(context, baseURL, { proxy, serviceWorkers }) {
  const origin = localOrigin(baseURL);
  if (serviceWorkers !== "block" || proxy?.bypass !== "<-loopback>" || active.get(proxy.server) !== origin) {
    throw new Error("Browser QA isolation is missing. Stop before navigation.");
  }
  await context.routeWebSocket("**/*", socket => socket.close());
  await context.route("**/*", route => {
    try {
      fixtureUrl(origin, route.request().url());
    } catch {
      return route.abort("blockedbyclient");
    }
    return route.fallback();
  });
}
