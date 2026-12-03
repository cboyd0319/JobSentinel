#!/usr/bin/env node
// Runs the deterministic local checks required before accepting staged repository changes.

import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";

import { npmInvocation } from "../lib/dependency/npm-invocation.mjs";

export function preCommitCommands(platform = process.platform, env = process.env) {
  const npm = (args, reason) => ({ ...npmInvocation(args, platform, env), reason });
  return [
    npm(["run", "lint:secrets"], "reject staged or tracked secrets"),
    npm(["run", "lint:file-description", "--", "--staged"], "require staged file responsibility descriptions"),
    npm(["exec", "--no", "--", "lint-staged"], "check only staged files with installed tools"),
  ];
}

export function runPreCommit(options = {}) {
  const run = options.spawnSync ?? spawnSync;
  const cwd = options.cwd ?? process.cwd();
  for (const step of preCommitCommands(options.platform, options.env)) {
    const result = run(step.command, step.args, {
      cwd,
      env: options.env ?? process.env,
      shell: false,
      stdio: options.stdio ?? "inherit",
    });
    if (result.error) {
      console.error(`Pre-commit could not run ${step.command}: ${result.error.message}`);
      console.error("Install locked project dependencies, or use --no-verify only for recovery and run the applicable local gate before relying on the commit.");
      return 127;
    }
    if (result.status !== 0) {
      const status = Number.isInteger(result.status) ? result.status : 1;
      console.error(`Pre-commit failed (${status}): ${step.reason}.`);
      console.error("Correct the reported issue, or use --no-verify only for recovery and run the applicable local gate before relying on the commit.");
      return status;
    }
  }
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = runPreCommit();
}
