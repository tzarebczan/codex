import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { afterEach, beforeEach } from "@jest/globals";

const originalCodexHome = process.env.CODEX_HOME;
let currentCodexHome: string | undefined;
const REMOVE_CODEX_HOME_RETRYABLE_ERRORS = new Set(["EBUSY", "ENOTEMPTY", "EPERM"]);

beforeEach(async () => {
  currentCodexHome = await fs.mkdtemp(path.join(os.tmpdir(), "codex-sdk-test-"));
  process.env.CODEX_HOME = currentCodexHome;
});

afterEach(async () => {
  const codexHomeToDelete = currentCodexHome;
  currentCodexHome = undefined;

  if (originalCodexHome === undefined) {
    delete process.env.CODEX_HOME;
  } else {
    process.env.CODEX_HOME = originalCodexHome;
  }

  if (codexHomeToDelete) {
    await removeCodexHomeWithRetries(codexHomeToDelete);
  }
});

async function removeCodexHomeWithRetries(codexHome: string): Promise<void> {
  const maxAttempts = 5;

  for (let attempt = 1; attempt <= maxAttempts; attempt += 1) {
    try {
      await fs.rm(codexHome, { recursive: true, force: true });
      return;
    } catch (error) {
      if (
        !isRetryableRemoveError(error) ||
        attempt === maxAttempts
      ) {
        throw error;
      }

      await sleep(50 * attempt);
    }
  }
}

function isRetryableRemoveError(error: unknown): error is NodeJS.ErrnoException {
  return (
    error instanceof Error &&
    "code" in error &&
    typeof error.code === "string" &&
    REMOVE_CODEX_HOME_RETRYABLE_ERRORS.has(error.code)
  );
}
