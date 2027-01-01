/**
 * High-confidence credential preflight for one's own exact Git commits.
 * Run locally BEFORE publishing a branch:
 *   export GIT_NO_REPLACE_OBJECTS=1
 *   node scripts/check-secret-diff.mjs --base "$(git merge-base main HEAD)" --head "$(git rev-parse HEAD)"
 * The commits must already be present locally. Unstaged/uncommitted content,
 * unchanged history, and assets excluded by filename suffix are not scanned.
 * No network, external service, credential validation, or raw-match output.
 */
import { execFileSync } from "node:child_process";
import { createHash, X509Certificate } from "node:crypto";
import { extname, basename, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const SHA = /^[0-9a-f]{40}$/;
const MAX_FILES = 2000;
const MAX_BLOB = 4 * 1024 * 1024;
const MAX_TOTAL = 64 * 1024 * 1024;
const UTF8 = new TextDecoder("utf-8", { fatal: true });
// The exact documented, public root .env.example Compose DATABASE_URL
// assignment at d96f4ba (blob 10f7e0514f269c7ce3edd053a39fec855ead2492).
// Bind the entire assignment line, not a host, username, or password pattern.
const ROOT_COMPOSE_EXAMPLE_SHA256 = "9fcba0715934d8380fb7066fd71009aadfe4f7030bb73166d759b9b7ec403ec2";
const BINARY_ASSETS = new Set([
  ".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".ico", ".bmp",
  ".woff", ".woff2", ".ttf", ".otf", ".mp4", ".webm", ".mov", ".mp3",
  ".ogg", ".wav", ".zip", ".gz", ".3mf", ".glb", ".pdf",
]);
const PRIVATE_SUFFIXES = new Set([".key", ".p8", ".p12", ".pfx", ".jks", ".keystore"]);
const CREDENTIAL_NAMES = new Set([
  ".netrc", "credentials.json", "service-account.json", "id_rsa", "id_dsa",
  "id_ed25519", "id_ecdsa",
]);
const ENV_NAMES = new Set([
  "OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GITHUB_TOKEN", "GH_TOKEN",
  "CF_ACCESS_CLIENT_SECRET", "CLOUDFLARE_API_TOKEN", "DEPLOY_SSH_KEY",
  "AWS_SECRET_ACCESS_KEY", "R2_SECRET_ACCESS_KEY", "SUPABASE_SERVICE_ROLE_KEY",
  "BETTER_AUTH_SECRET", "MEMECATCH_SIGNING_SECRET", "CRON_SECRET",
  "GOOGLE_CLIENT_SECRET", "KAKAO_CLIENT_SECRET", "TIKTOK_CLIENT_SECRET",
  "POSTGRES_PASSWORD", "DATABASE_URL", "_authToken",
]);

// Deliberately high confidence rather than a generic entropy search. Do not
// print the matches, full lines, exact paths, or any Git stderr.
const RULES = [
  ["private-key", /-----BEGIN (?:RSA |EC |DSA |OPENSSH |ENCRYPTED |PGP )?PRIVATE KEY(?: BLOCK)?-----/],
  ["github-token", /\b(?:gh[pousr]_[A-Za-z0-9]{36,255}|github_pat_[A-Za-z0-9_]{70,255})\b/],
  ["openai-token", /\bsk-(?:(?:proj-|svcacct-|admin-)[A-Za-z0-9_-]{32,512}|[A-Za-z0-9]{48})\b/],
  ["slack-token", /\bxox[bpasr]-[A-Za-z0-9-]{20,200}\b/],
  ["google-api-key", /\bAIza[A-Za-z0-9_-]{35}\b/],
  ["stripe-secret", /\b(?:sk|rk)_(?:live|test)_[A-Za-z0-9]{20,255}\b/],
];

class Refused extends Error {}

function git(args, cwd, maxBuffer = 1024 * 1024) {
  try {
    return execFileSync("git", args, {
      cwd,
      maxBuffer,
      stdio: ["ignore", "pipe", "pipe"],
      // A SHA must refer to its actual Git object, not a local replacement.
      env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_OPTIONAL_LOCKS: "0",
        GIT_NO_REPLACE_OBJECTS: "1" },
    });
  } catch {
    throw new Refused("git-input-unavailable");
  }
}

function safeSha(value) {
  return typeof value === "string" && SHA.test(value) && value !== "0".repeat(40);
}

function pathId(path) {
  return createHash("sha256").update(path, "utf8").digest("hex");
}

function credentialPath(path) {
  const name = basename(path).toLowerCase();
  const ext = extname(name);
  return PRIVATE_SUFFIXES.has(ext)
    || CREDENTIAL_NAMES.has(name)
    || (/^\.env(?:\.|$)/.test(name) && name !== ".env.example");
}

function envTemplate(path) {
  const name = basename(path).toLowerCase();
  return name === ".env.example" || name.endsWith(".env") || name === ".npmrc";
}

function placeholder(raw) {
  const value = raw.trim().replace(/^(["'])(.*)\1$/, "$2").trim();
  if (!value || /^\$(?:[A-Za-z_][A-Za-z0-9_]*|\{[^}]+\}|\([\s\S]+\))$/.test(value)
      || /^<[^>]+>$/.test(value)) return true;
  if (/^(?:your[_ -]|replace[_ -]|example[_ -]|dummy[_ -]|test-only[_ -]|change[_ -]?me|placeholder|not-set)/i.test(value)) return true;
  // A local, non-production database URL with an explicit documented
  // example password is a template, never a credential in its own right.
  try {
    const url = new URL(value);
    return /^(?:postgres|postgresql):$/.test(url.protocol)
      && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)
      && /^(?:postgres|changeme|example|dummy|password|your_password)$/i.test(url.password);
  } catch {
    return false;
  }
}

function certificateOnly(text) {
  const blocks = text.match(/-----BEGIN CERTIFICATE-----[\s\S]*?-----END CERTIFICATE-----/g) ?? [];
  if (!blocks.length || text.replace(/-----BEGIN CERTIFICATE-----[\s\S]*?-----END CERTIFICATE-----/g, "").trim()) return false;
  try {
    for (const block of blocks) new X509Certificate(block);
    return true;
  } catch {
    return false;
  }
}

export function scanText(path, text) {
  const kinds = new Set();
  for (const [kind, pattern] of RULES) {
    if (pattern.test(text)) kinds.add(kind);
  }
  if (extname(path).toLowerCase() === ".pem" && !certificateOnly(text)) kinds.add("credential-file");
  if (envTemplate(path)) {
    for (const line of text.split(/\r?\n/)) {
      const match = /^(?:\s*export\s+|\s*)([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$/.exec(line);
      if (match && ENV_NAMES.has(match[1])) {
        const documentedComposeExample = path === ".env.example" && match[1] === "DATABASE_URL"
          && createHash("sha256").update(line, "utf8").digest("hex") === ROOT_COMPOSE_EXAMPLE_SHA256;
        if (!documentedComposeExample && !placeholder(match[2])) kinds.add("credential-assignment");
      }
      if (basename(path).toLowerCase() === ".npmrc") {
        // npm auth fields are commonly scoped to a registry URI fragment.
        // https://docs.npmjs.com/cli/configuring-npm/npmrc/#auth-related-configuration
        // Detect literal token/basic-auth/password values, not registry
        // names, username, certificate paths or ordinary env references.
        const auth = /^\s*(?:\/\/[^=\s]+:)?(_authToken|_auth|_password)\s*=\s*(.*?)\s*$/.exec(line);
        if (auth && !placeholder(auth[2])) kinds.add("credential-assignment");
      }
    }
  }
  return [...kinds].sort();
}

function changedPaths(base, head, cwd) {
  const bytes = git(["diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--name-only",
    "--diff-filter=ACMRT", "-z", base, head, "--"], cwd);
  const paths = UTF8.decode(bytes).split("\0");
  if (paths.pop() !== "" || paths.length > MAX_FILES || new Set(paths).size !== paths.length) throw new Refused("changed-path-limit");
  if (paths.some((path) => !path || path.startsWith("/") || /[\r\n]/.test(path)
      || path.split("/").some((part) => !part || part === "." || part === ".."))) throw new Refused("changed-path-format");
  return paths;
}

export function scanDiff(base, head, cwd = process.cwd()) {
  if (!safeSha(base) || !safeSha(head)) throw new Refused("exact-commit-required");
  if (git(["cat-file", "-t", base], cwd).toString().trim() !== "commit"
      || git(["cat-file", "-t", head], cwd).toString().trim() !== "commit") throw new Refused("exact-commit-required");
  const paths = changedPaths(base, head, cwd);
  let scanned = 0, skippedBinaryAssets = 0, total = 0;
  const findings = [];
  const add = (path, kind) => findings.push({ path_sha256: pathId(path), kind });
  for (const path of paths) {
    if (credentialPath(path)) { add(path, "credential-file"); continue; }
    if (RULES.some(([, pattern]) => pattern.test(path))) {
      add(path, "credential-like-path"); continue;
    }
    const tree = UTF8.decode(git(["ls-tree", "-z", head, "--", ":(literal)" + path], cwd));
    const match = /^(100644|100755) blob ([0-9a-f]{40})\t([^\0]*)\0$/.exec(tree);
    if (!match || match[3] !== path) { add(path, "unsupported-changed-entry"); continue; }
    const ext = extname(path).toLowerCase();
    if (BINARY_ASSETS.has(ext)) { skippedBinaryAssets++; continue; }
    const size = Number(git(["cat-file", "-s", match[2]], cwd).toString().trim());
    if (!Number.isSafeInteger(size) || size < 0 || size > MAX_BLOB || total + size > MAX_TOTAL) {
      add(path, "changed-text-size-limit"); continue;
    }
    const raw = git(["cat-file", "blob", match[2]], cwd, MAX_BLOB + 1);
    if (raw.length !== size) throw new Refused("blob-size-changed");
    total += size;
    let text;
    try { text = UTF8.decode(raw); } catch { add(path, "unsupported-text-encoding"); continue; }
    if (text.includes("\0")) { add(path, "unsupported-text-encoding"); continue; }
    scanned++;
    for (const kind of scanText(path, text)) add(path, kind);
  }
  return { status: findings.length ? "blocked" : "checked", changed: paths.length,
    scanned, skippedBinaryAssets, binarySkipPolicy: "filename-suffix-only", findings,
    fullHistoryScanned: false, secretSafetyGuaranteed: false };
}

export function main(args) {
  if (args.length !== 4 || args[0] !== "--base" || args[2] !== "--head") {
    console.error(JSON.stringify({ status: "blocked", reason: "exact-base-head-required" }));
    return 2;
  }
  try {
    const result = scanDiff(args[1], args[3]);
    console.log(JSON.stringify(result));
    return result.findings.length ? 1 : 0;
  } catch (error) {
    // Error messages from Git/UTF-8 parsers may carry supplied paths or
    // bytes. Only the fixed, locally defined refusal reason may be emitted.
    console.error(JSON.stringify({ status: "blocked",
      reason: error instanceof Refused ? error.message : "invalid-diff-input" }));
    return 2;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  process.exitCode = main(process.argv.slice(2));
}
