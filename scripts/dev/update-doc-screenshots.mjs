// Regenerates documentation screenshots through the repository Playwright runner.
import { runPlaywright } from "./run-playwright.mjs";

const args = ["test", "tests/e2e/playwright/screenshots.spec.ts", "--project=chromium", ...process.argv.slice(2)];

try {
  process.exitCode = await runPlaywright(args, { ...process.env, UPDATE_DOC_SCREENSHOTS: "1" });
} catch (error) {
  console.error(`Unable to start Playwright: ${error.message}`);
  process.exitCode = 1;
}
