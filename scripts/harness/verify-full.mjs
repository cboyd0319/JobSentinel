#!/usr/bin/env node
// Runs the full local verification gate in concurrent lanes or serially and reports step durations.
import { spawn, spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptPath = fileURLToPath(import.meta.url);
const defaultRoot = resolve(dirname(scriptPath), "../..");

// Canonical order of the full local gate. Serial mode runs it top to bottom.
// Lane mode runs each stage in order and the lanes of a stage concurrently;
// steps inside a lane keep this order. Cargo steps share the rust lane because
// they contend for the target directory lock. The runtime stage runs alone
// because the smoke journey has a wall-clock budget.
export const verifyFullSteps = [
  { name: "harness:check", lane: "policy" },
  { name: "doctor", lane: "policy" },
  { name: "lint:architecture", lane: "policy" },
  { name: "lint:security", lane: "policy" },
  { name: "lint:bloat", lane: "policy" },
  { name: "lint:deps", lane: "policy" },
  { name: "lint:deps:why", lane: "policy" },
  { name: "lint:actions", lane: "policy" },
  { name: "lint:sqlx", lane: "rust" },
  { name: "lint:dup", lane: "policy" },
  { name: "lint:tests", lane: "policy" },
  { name: "lint:tauri-invokes", lane: "policy" },
  { name: "lint:md", lane: "policy" },
  { name: "lint:links", lane: "policy" },
  { name: "lint:skills", lane: "policy" },
  { name: "lint:prose", lane: "policy" },
  { name: "lint:language", lane: "policy" },
  { name: "typecheck", lane: "frontend" },
  { name: "lint", lane: "frontend" },
  { name: "lint:scripts", lane: "frontend" },
  { name: "test:scripts", lane: "frontend" },
  { name: "test:run", lane: "frontend" },
  // build is "tsc && vite build". typecheck above runs tsc --build over the same
  // tsconfig.json plus its referenced node project, so only the bundle remains.
  { name: "build:bundle", lane: "frontend" },
  { name: "build-storybook", lane: "frontend" },
  { name: "doctor:e2e", lane: "runtime" },
  { name: "test:e2e:smoke:budget", lane: "runtime" },
  { name: "verify:rust", lane: "rust" },
  { name: "git diff --check", lane: "whitespace", command: "git", args: ["diff", "--check"] },
];

export const verifyFullStages = [["policy", "frontend", "rust"], ["runtime"], ["whitespace"]];

export function parseVerifyArgs(argv) {
  const options = { serial: false };
  for (const arg of argv) {
    if (arg === "--serial") options.serial = true;
    else if (arg === "--help") options.help = true;
    else throw new Error(`Unknown option: ${arg}`);
  }
  return options;
}

export function planStages(steps = verifyFullSteps, stages = verifyFullStages, serial = false) {
  if (serial) return steps.map((step) => [[step]]);
  const known = new Set(stages.flat());
  const stray = steps.find((step) => !known.has(step.lane));
  if (stray) throw new Error(`Step ${stray.name} uses a lane that no stage runs: ${stray.lane}`);
  return stages
    .map((lanes) => lanes.map((lane) => steps.filter((step) => step.lane === lane)).filter((lane) => lane.length))
    .filter((stage) => stage.length);
}

export function stepInvocation(step, env = process.env, platform = process.platform) {
  if (step.command) return { command: step.command, args: step.args ?? [], shell: false };
  if (env.npm_execpath) return { command: process.execPath, args: [env.npm_execpath, "run", step.name], shell: false };
  return platform === "win32"
    ? { command: "npm.cmd", args: ["run", step.name], shell: true }
    : { command: "npm", args: ["run", step.name], shell: false };
}

function killTree(child, platform = process.platform) {
  if (!child.pid || child.exitCode !== null || child.signalCode !== null) return;
  try {
    if (platform === "win32") spawnSync("taskkill", ["/pid", String(child.pid), "/T", "/F"], { stdio: "ignore" });
    else process.kill(-child.pid, "SIGTERM");
  } catch {
    child.kill();
  }
}

function spawnStep(step, context) {
  const { command, args, shell } = stepInvocation(step, context.env, context.platform);
  const buffered = !context.serial;
  return new Promise((resolveStep) => {
    const started = Date.now();
    const chunks = [];
    const child = context.spawn(command, args, {
      cwd: context.root,
      env: context.env,
      shell,
      detached: buffered && context.platform !== "win32",
      stdio: buffered ? ["ignore", "pipe", "pipe"] : "inherit",
    });
    context.running.add(child);
    child.stdout?.on("data", (chunk) => chunks.push(chunk));
    child.stderr?.on("data", (chunk) => chunks.push(chunk));
    const finish = (status, detail = "") => {
      if (!context.running.delete(child)) return;
      resolveStep({ ...step, status, durationMs: Date.now() - started, output: Buffer.concat(chunks).toString("utf8") + detail });
    };
    child.once("error", (error) => finish(1, `${command} could not start: ${error.message}\n`));
    child.once("close", (code) => finish(code ?? 1));
  });
}

export function formatSummary(results, steps, totalMs) {
  const seconds = (ms) => `${(ms / 1000).toFixed(1)}s`.padStart(8);
  const byName = new Map(results.map((result) => [result.name, result]));
  const lines = ["", "Full gate step durations"];
  for (const step of steps) {
    const result = byName.get(step.name);
    const state = !result ? "not run" : result.cancelled ? "stopped" : result.status === 0 ? "passed" : `FAILED (exit ${result.status})`;
    lines.push(`${result ? seconds(result.durationMs) : "".padStart(8)}  ${step.lane.padEnd(10)}  ${step.name}  ${state}`);
  }
  lines.push(`${seconds(totalMs)}  total wall-clock`);
  return lines.join("\n");
}

export async function runVerifyFull(options = {}) {
  const steps = options.steps ?? verifyFullSteps;
  const log = options.log ?? console.log;
  const context = {
    root: options.root ?? defaultRoot,
    env: options.env ?? process.env,
    platform: options.platform ?? process.platform,
    spawn: options.spawn ?? spawn,
    serial: Boolean(options.serial),
    running: new Set(),
  };
  const started = Date.now();
  const results = [];
  let failure = null;
  const stop = () => {
    for (const child of context.running) killTree(child, context.platform);
  };
  const onSignal = () => {
    failure ??= { name: "interrupted", status: 130 };
    stop();
  };
  process.once("SIGINT", onSignal);
  process.once("SIGTERM", onSignal);

  async function runLane(lane) {
    for (const step of lane) {
      if (failure) return;
      if (context.serial) log(`\n> ${step.name}`);
      const result = await spawnStep(step, context);
      // A step stopped because another lane failed is reported, not blamed.
      result.cancelled = Boolean(failure) && result.status !== 0;
      results.push(result);
      if (!context.serial && !result.cancelled) {
        log(`\n> [${step.lane}] ${step.name} (${(result.durationMs / 1000).toFixed(1)}s, exit ${result.status})`);
        if (result.output.trim()) log(result.output.trimEnd());
      }
      if (result.status !== 0 && !failure) {
        failure = result;
        stop();
      }
    }
  }

  try {
    for (const stage of planStages(steps, options.stages ?? verifyFullStages, context.serial)) {
      if (failure) break;
      await Promise.all(stage.map(runLane));
    }
  } finally {
    process.removeListener("SIGINT", onSignal);
    process.removeListener("SIGTERM", onSignal);
  }
  log(formatSummary(results, steps, Date.now() - started));
  if (failure) log(`\nFull gate failed at ${failure.name} (exit ${failure.status}).`);
  else log(`\nFull gate passed: ${results.length} of ${steps.length} steps.`);
  return failure ? failure.status || 1 : results.length === steps.length ? 0 : 1;
}

if (process.argv[1] === scriptPath) {
  try {
    const options = parseVerifyArgs(process.argv.slice(2));
    if (options.help) {
      console.log("Usage: npm run verify:full [-- --serial]");
      console.log("Default: independent lanes run concurrently; the runtime journey runs alone.");
      console.log("--serial: one step at a time in canonical order with live output.");
    } else {
      process.exitCode = await runVerifyFull(options);
    }
  } catch (error) {
    console.error(`Full gate failed to start: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}
