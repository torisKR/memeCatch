import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { rootCertificates } from "node:tls";

const script = fileURLToPath(new URL("./check-secret-diff.mjs", import.meta.url));
const create = (t) => {
  const root = mkdtempSync(join(tmpdir(), "memecatch-secret-fixture-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  // Do not let the CI step's process pin make the scanner's own invariant
  // silently pass this synthetic test. The child must set it independently.
  const unpinnedEnv = { ...process.env };
  delete unpinnedEnv.GIT_NO_REPLACE_OBJECTS;
  const git = (...args) => execFileSync("git", args, { cwd: root, env: unpinnedEnv,
    encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
  const write = (path, content) => {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  };
  git("init", "-b", "main");
  git("config", "user.name", "Synthetic fixture");
  git("config", "user.email", "fixture@example.invalid");
  write("README.md", "Owned synthetic fixture\n");
  git("add", ".");
  git("commit", "-m", "base");
  const base = git("rev-parse", "HEAD");
  const commit = () => { git("add", "-A"); git("commit", "-m", "candidate"); return git("rev-parse", "HEAD"); };
  const run = (head) => spawnSync(process.execPath, [script, "--base", base, "--head", head],
    { cwd: root, env: unpinnedEnv, encoding: "utf8" });
  const report = (head) => {
    const out = run(head);
    return { out, body: JSON.parse(out.stdout) };
  };
  return { root, write, base, git, commit, run, report };
};

test("only the exact changed commit blobs are checked; ordinary links and public certificates pass", (t) => {
  const f = create(t);
  f.write("docs/english.md", "K-meme explanation, https://example.org/story\n");
  f.write(".env.example", "OPENAI_API_KEY=your_key_here\nDATABASE_URL=postgresql://postgres:example@127.0.0.1/db\n");
  f.write("deploy/public-ca.pem", rootCertificates[0]);
  f.write("public/fixture.png", Buffer.from([0, 1, 2, 3]));
  const head = f.commit();
  // Uncommitted content must not influence an exact committed-input scan.
  f.write("docs/english.md", ["ghp_", "q".repeat(36)].join(""));
  const { out, body } = f.report(head);
  assert.equal(out.status, 0);
  assert.equal(body.changed, 4);
  assert.equal(body.scanned, 3);
  assert.equal(body.skippedBinaryAssets, 1);
  assert.equal(body.binarySkipPolicy, "filename-suffix-only");
  assert.equal(body.secretSafetyGuaranteed, false);
});

test("private-key headers and high-confidence provider strings block without returning bytes or names", (t) => {
  const f = create(t);
  const dummy = ["ghp_", "q".repeat(36)].join("");
  const keyHeader = ["-----BEGIN ", "PRIVATE", " KEY-----"].join("");
  f.write("private-note.md", dummy);
  f.write("source.txt", keyHeader);
  f.write(".env.example", ["CF_ACCESS_CLIENT_SECRET", "synthetic", "not-placeholder"].join("="));
  const { out, body } = f.report(f.commit());
  assert.equal(out.status, 1);
  assert.deepEqual(body.findings.map((x) => x.kind).sort(), ["credential-assignment", "github-token", "private-key"]);
  for (const item of body.findings) assert.match(item.path_sha256, /^[a-f0-9]{64}$/);
  assert.ok(!out.stdout.includes(dummy) && !out.stderr.includes(dummy));
  assert.ok(!out.stdout.includes(keyHeader) && !out.stdout.includes("private-note.md"));
});

test("credential filenames block without reading their opaque bytes", (t) => {
  const f = create(t);
  f.write(".env.local", Buffer.from([0, 255, 1]));
  f.write("deploy/app.p12", Buffer.from([0, 255, 2]));
  f.write("private.pem", "not a certificate");
  const { out, body } = f.report(f.commit());
  assert.equal(out.status, 1);
  assert.equal(body.scanned, 1);
  assert.deepEqual(body.findings.map((x) => x.kind).sort(), Array(3).fill("credential-file"));
  assert.ok(!out.stdout.includes(".env.local") && !out.stdout.includes("app.p12"));
});

test("exact commit validation refuses symbolic or unavailable base without arbitrary Git errors", (t) => {
  const f = create(t);
  const out = spawnSync(process.execPath, [script, "--base", "main", "--head", f.base], { cwd: f.root, encoding: "utf8" });
  assert.equal(out.status, 2);
  assert.deepEqual(JSON.parse(out.stderr), { status: "blocked", reason: "exact-commit-required" });
});

test("oversize changed text blocks rather than silently claiming scan", (t) => {
  const f = create(t);
  f.write("large.txt", "z".repeat(4 * 1024 * 1024 + 1));
  const { out, body } = f.report(f.commit());
  assert.equal(out.status, 1);
  assert.equal(body.findings[0].kind, "changed-text-size-limit");
  assert.equal(body.scanned, 0);
});

test("intermediate outgoing commits remain a separate pre-publication obligation", (t) => {
  const f = create(t);
  const dummy = ["ghp_", "x".repeat(36)].join("");
  f.write("removed-later.txt", dummy);
  const intermediate = f.commit();
  f.write("removed-later.txt", "now clean");
  const head = f.commit();
  assert.equal(f.report(intermediate).out.status, 1);
  // The final diff cannot prove its intermediate history was clean.
  assert.equal(f.report(head).out.status, 0);
});

test("credential-shaped paths and changed symlink entries block without echoing names", (t) => {
  const f = create(t);
  const dummy = ["ghp_", "q".repeat(36)].join("");
  f.write(dummy + ".txt", "ordinary text");
  symlinkSync("README.md", join(f.root, "fixture-link.txt"));
  const { out, body } = f.report(f.commit());
  assert.equal(out.status, 1);
  assert.deepEqual(body.findings.map((x) => x.kind).sort(),
    ["credential-like-path", "unsupported-changed-entry"]);
  assert.ok(!out.stdout.includes(dummy) && !out.stdout.includes("fixture-link.txt"));
});

test("local replacement refs cannot redirect the exact commit being scanned", (t) => {
  const f = create(t);
  const dummy = ["ghp_", "r".repeat(36)].join("");
  f.write("original.txt", dummy);
  const original = f.commit();
  f.git("checkout", "--detach", f.base);
  f.write("replacement.txt", "clean synthetic replacement");
  const replacement = f.commit();
  f.git("replace", original, replacement);
  // The disposable repository really resolves the replacement by default.
  assert.equal(f.git("rev-parse", original + "^{tree}"), f.git("rev-parse", replacement + "^{tree}"));
  const { out, body } = f.report(original);
  assert.equal(out.status, 1);
  assert.equal(body.findings[0].kind, "github-token");
  assert.ok(!out.stdout.includes(dummy) && !out.stderr.includes(dummy));
});

test("npm registry-scoped auth placeholders pass while opaque literal auth is blocked", (t) => {
  const f = create(t);
  f.write(".npmrc", "//registry.example.org/:_authToken=${NPM_TOKEN}\n");
  assert.equal(f.report(f.commit()).out.status, 0);
  const dummy = "opaque-inert-registry-test-value";
  for (const field of ["_authToken", "_auth", "_password"]) {
    f.write(".npmrc", "//registry.example.org/private/:" + field + "=" + dummy + "\n");
    const { out, body } = f.report(f.commit());
    assert.equal(out.status, 1);
    assert.deepEqual(body.findings.map((x) => x.kind), ["credential-assignment"]);
    assert.ok(!out.stdout.includes(dummy) && !out.stderr.includes(dummy));
  }
});


// Exact public Compose example at d96f4ba's root .env.example; inert
// documented placeholder only. Tests never read an actual environment.
const documentedComposeExample = "DATABASE_URL=postgresql://memecatch:change-me@postgres:5432/memecatch";
const documentedComposeUri = documentedComposeExample.slice("DATABASE_URL=".length);

test("an unrelated root example edit keeps the documented Compose placeholder", (t) => {
  const f = create(t);
  f.write(".env.example", documentedComposeExample + "\n");
  const templateBase = f.commit();
  f.write(".env.example", documentedComposeExample + "\n# ordinary example comment\n");
  const head = f.commit();
  const out = spawnSync(process.execPath, [script, "--base", templateBase, "--head", head],
    { cwd: f.root, encoding: "utf8" });
  assert.equal(out.status, 0);
  const body = JSON.parse(out.stdout);
  assert.equal(body.changed, 1);
  assert.equal(body.scanned, 1);
  assert.deepEqual(body.findings, []);
  assert.ok(!out.stdout.includes(documentedComposeUri) && !out.stderr.includes(documentedComposeUri));
});

test("the exact example exception does not trust other paths, values, assignments or findings", (t) => {
  // All content is synthetic or the already-public exact dummy assignment.
  for (const [path, content] of [
    [".env.example", documentedComposeExample + "-fixture-variant\n"],
    ["deploy/.env.example", documentedComposeExample + "\n"],
    [".ENV.EXAMPLE", documentedComposeExample + "\n"],
    [".env.example", "POSTGRES_PASSWORD=" + documentedComposeUri + "\n"],
    [".env.example", documentedComposeExample + "\nBETTER_AUTH_SECRET=synthetic-opaque-fixture-value\n"],
  ]) {
    const f = create(t);
    f.write(path, content);
    const { out, body } = f.report(f.commit());
    assert.equal(out.status, 1);
    assert.deepEqual(body.findings.map((item) => item.kind), ["credential-assignment"]);
    assert.ok(!out.stdout.includes(documentedComposeUri) && !out.stderr.includes(documentedComposeUri));
    assert.ok(!out.stdout.includes("synthetic-opaque-fixture-value"));
  }
});
