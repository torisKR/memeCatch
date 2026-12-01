import { spawnSync } from "node:child_process";
import { closeSync, existsSync, fsyncSync, mkdirSync, openSync, readFileSync, renameSync, rmdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { applyOrder, checkedFile, sha256 } from "./build-batches.mjs";

function main() {
  const [dir, batch, mode, separator, command, ...args] = process.argv.slice(2);
  if (!applyOrder.includes(batch) || !["apply", "rollback"].includes(mode) || separator !== "--" || !command) {
    throw new Error("Usage: run-batch.mjs <run directory> B1|B2|B3|B4|B5 apply|rollback -- <psql command>");
  }
  const prepared = join(dir, "prepared");
  const lock = join(prepared, "operation.lock");
  mkdirSync(lock, { mode: 0o700 });
  try {
    run(dir, prepared, batch, mode, command, args);
  } finally {
    rmdirSync(lock);
  }
}

function run(dir, prepared, batch, mode, command, args) {
  const manifest = JSON.parse(readFileSync(join(prepared, "manifest.json"), "utf8"));
  const rollbackOrder = [...applyOrder].reverse();
  if (manifest.phase !== "prepared" || String(manifest.applyOrder) !== String(applyOrder) ||
      String(manifest.rollbackOrder) !== String(rollbackOrder)) {
    throw new Error("Invalid batch manifest");
  }
  for (const [name, checksum] of Object.entries(manifest.files)) checkedFile(dir, name, checksum);

  const path = (name, suffix) => join(prepared, `${name}.${suffix}`);
  const applied = (name) => existsSync(path(name, "applied.sha256"));
  const rolledBack = (name) => existsSync(path(name, "rollback.jsonl"));
  if (applyOrder.some((name) => ["apply.pending", "rollback.pending"].some((suffix) => existsSync(path(name, suffix))) ||
      (existsSync(path(name, "applied.jsonl")) && !applied(name)))) {
    throw new Error("This run has an unconfirmed commit. Reconcile the batch before continuing.");
  }
  const rollingBack = rollbackOrder.some(rolledBack);
  const next = mode === "apply"
    ? !rollingBack && applyOrder.find((name) => !applied(name))
    : rollbackOrder.find((name) => applied(name) && !rolledBack(name));
  if (next !== batch) throw new Error(`Cannot ${mode} ${batch}. Next batch: ${next || "none"}`);

  const name = `prepared/${batch}.${mode}.sql`;
  let sql = checkedFile(dir, name, manifest.files[name]).toString("utf8");
  if (mode === "rollback") {
    const receipt = checkedFile(prepared, `${batch}.applied.jsonl`,
      readFileSync(path(batch, "applied.sha256"), "utf8").trim());
    const copy = /^(\\copy renewal_receipt from stdin[^\n]*)$/m;
    if (!copy.test(sql)) throw new Error("Rollback SQL has no receipt input");
    sql = sql.replace(copy, (_, line) => `${line}\n${receipt}\\.`);
  }

  // An interrupted invocation may have committed. Keep the marker and recover
  // from the captured output before allowing another write to this run.
  const pending = path(batch, `${mode}.pending`);
  const fd = openSync(pending, "wx", 0o600);
  let result;
  try {
    result = spawnSync(command, [...args, "-X", "-qAt", "-1", "-v", "ON_ERROR_STOP=1", "-f", "-"], {
      input: sql,
      stdio: ["pipe", fd, "inherit"],
    });
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
  if (result.status !== 0) throw new Error(`psql did not confirm commit for ${batch}: ${result.error ?? result.status}`);
  const output = readFileSync(pending);
  const lines = output.toString("utf8").trim().split("\n").filter(Boolean);
  lines.forEach((line) => JSON.parse(line));
  renameSync(pending, path(batch, mode === "apply" ? "applied.jsonl" : "rollback.jsonl"));
  if (mode === "apply") {
    writeFileSync(path(batch, "applied.sha256"), sha256(output) + "\n", { flag: "wx", mode: 0o600 });
    console.log(`${batch}: ${lines.length} changed rows`);
  } else if (lines.length) {
    console.error(`${batch}: rollback skipped ${lines.length} conflicts\n${lines.join("\n")}`);
    process.exitCode = 1;
  }
}

try {
  main();
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
