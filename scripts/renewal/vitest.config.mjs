import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["scripts/renewal/build-batches.test.mjs"] },
});
