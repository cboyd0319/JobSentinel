// Verifies the shared init sequence, its arguments, and Windows-safe npm invocation.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { initializationSteps, parseInitArgs, runInitialization } from "../../harness/init.mjs";

test("native init arguments keep mutation explicit", () => {
  assert.deepEqual(parseInitArgs([]), { install: true, offline: false, runStart: false });
  assert.deepEqual(parseInitArgs(["--skip-install"]), { install: false, offline: false, runStart: false });
  assert.deepEqual(parseInitArgs(["--offline"]), { install: true, offline: true, runStart: false });
  assert.deepEqual(parseInitArgs(["--run-start"]), { install: true, offline: false, runStart: true });
  assert.throws(() => parseInitArgs(["--unknown"]), /Unknown option/);
});

test("initializer synchronizes only project dependencies and runs baseline checks", () => {
  const steps = initializationSteps({ install: true, platform: "linux" });
  assert.deepEqual(steps[0], { command: "npm", args: ["--version"] });
  assert.deepEqual(steps[1], { command: process.execPath, args: ["scripts/dev/doctor.mjs", "--preflight"] });
  assert.deepEqual(steps[2], {
    command: "npm",
    args: ["ci", "--ignore-scripts", "--prefer-offline", "--no-audit", "--no-fund"],
  });
  assert.deepEqual(steps.slice(3).map((step) => step.args.join(" ")), [
    "scripts/dev/doctor.mjs",
    "run harness:check",
    "run test:smoke",
  ]);
  assert.equal(steps.flatMap((step) => step.args).includes("--global"), false);
});

test("PowerShell runs the Windows npm shim through cmd.exe and skip-install is read-only", () => {
  // Node rejects a direct npm.cmd spawn without a shell (EINVAL), so no step may name a .cmd file.
  const steps = initializationSteps({ install: true, platform: "win32", env: { ComSpec: "C:\\Windows\\system32\\cmd.exe" } });
  assert.ok(steps.every((step) => !/\.cmd$/i.test(step.command)), JSON.stringify(steps));
  assert.deepEqual(steps[0], { command: "C:\\Windows\\system32\\cmd.exe", args: ["/d", "/s", "/c", "npm.cmd", "--version"] });
  assert.deepEqual(steps.at(-1).args, ["/d", "/s", "/c", "npm.cmd", "run", "test:smoke"]);
  assert.equal(initializationSteps({ install: false, platform: "win32" }).some((step) => step.args.includes("ci")), false);
});

test("Windows --run-start launches tauri:dev through cmd.exe", () => {
  const root = mkdtempSync(join(tmpdir(), "jobsentinel-init-win-"));
  try {
    writeFileSync(join(root, "package.json"), '{"name":"jobsentinel"}\n');
    const calls = [];
    runInitialization(root, {
      env: {},
      log() {},
      platform: "win32",
      runStart: true,
      spawnSync(command, args) {
        calls.push({ command, args });
        return { status: 0 };
      },
      stdio: "ignore",
    });
    assert.deepEqual(calls.at(-1), { command: "cmd.exe", args: ["/d", "/s", "/c", "npm.cmd", "run", "tauri:dev"] });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("offline initialization prohibits npm network fallback", () => {
  assert.deepEqual(initializationSteps({ install: true, offline: true, platform: "darwin" })[2].args, [
    "ci", "--ignore-scripts", "--offline", "--no-audit", "--no-fund",
  ]);
});

test("clean and warm initialization are repeatable from a path with spaces", () => {
  const root = mkdtempSync(join(tmpdir(), "Job Sentinel init "));
  try {
    writeFileSync(join(root, "package.json"), '{"name":"jobsentinel"}\n');
    mkdirSync(join(root, "scripts"));
    const calls = [];
    const options = {
      env: {},
      log() {},
      platform: "darwin",
      spawnSync(command, args, runOptions) {
        calls.push({ command, args, cwd: runOptions.cwd, shell: runOptions.shell });
        return { status: 0 };
      },
      stdio: "ignore",
    };
    runInitialization(root, options);
    runInitialization(root, options);
    assert.equal(calls.length, 12);
    assert.ok(calls.every((call) => call.cwd === root && call.shell === false));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("missing prerequisites fail with exact remediation", () => {
  const root = mkdtempSync(join(tmpdir(), "jobsentinel-init-missing-"));
  try {
    writeFileSync(join(root, "package.json"), '{"name":"jobsentinel"}\n');
    assert.throws(() => runInitialization(root, {
      env: {},
      log() {},
      spawnSync: () => ({ error: new Error("ENOENT"), status: null }),
      stdio: "ignore",
    }), /unavailable or could not start.*Install the repository-owned prerequisite/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
