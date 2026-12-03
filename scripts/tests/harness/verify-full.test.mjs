// Verifies the full gate step list, lane planning, and failure handling of the orchestrator.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

import {
  formatSummary,
  parseVerifyArgs,
  planStages,
  runVerifyFull,
  stepInvocation,
  verifyFullStages,
  verifyFullSteps,
} from "../../harness/verify-full.mjs";

const node = process.execPath;
const quiet = { log: () => {} };

function script(name, lane, source) {
  return { name, lane, command: node, args: ["-e", source] };
}

function capture() {
  const lines = [];
  return { lines, log: (line) => lines.push(String(line)) };
}

test("full gate keeps every canonical check in canonical order", () => {
  assert.deepEqual(verifyFullSteps.map((step) => step.name), [
    "harness:check", "doctor", "lint:architecture", "lint:security", "lint:bloat",
    "lint:deps", "lint:deps:why", "lint:actions", "lint:sqlx", "lint:dup", "lint:tests",
    "lint:tauri-invokes", "lint:md", "lint:links", "lint:skills", "lint:prose", "lint:language", "typecheck", "lint",
    "lint:scripts", "test:scripts", "test:run", "build:bundle", "build-storybook", "doctor:e2e",
    "test:e2e:smoke:budget", "verify:rust", "git diff --check",
  ]);
});

test("every npm step is a package script and both modes are exposed", () => {
  const scripts = JSON.parse(readFileSync(resolve("package.json"), "utf8")).scripts;
  for (const step of verifyFullSteps) {
    if (!step.command) assert.equal(typeof scripts[step.name], "string", step.name);
  }
  assert.equal(scripts["verify:full"], "node scripts/harness/verify-full.mjs");
  assert.equal(scripts["verify:full:serial"], "node scripts/harness/verify-full.mjs --serial");
});

test("the bundle-only build stays behind the type check that replaces its tsc pass", () => {
  const scripts = JSON.parse(readFileSync(resolve("package.json"), "utf8")).scripts;
  assert.equal(scripts.build, "tsc && vite build");
  assert.equal(scripts["build:bundle"], "vite build");
  assert.equal(scripts.typecheck, "tsc --build --pretty false");
  const frontend = verifyFullSteps.filter((step) => step.lane === "frontend").map((step) => step.name);
  assert.ok(frontend.includes("typecheck") && frontend.indexOf("typecheck") < frontend.indexOf("build:bundle"));
});

test("lane plan runs every step once, cargo in one lane, and the timed journey alone last", () => {
  const stages = planStages();
  assert.deepEqual(stages.flat(2).map((step) => step.name).sort(), verifyFullSteps.map((step) => step.name).sort());
  assert.deepEqual(stages.map((stage) => stage.map((lane) => lane[0].lane)), verifyFullStages);
  assert.deepEqual(stages[0][2].map((step) => step.name), ["lint:sqlx", "verify:rust"]);
  assert.deepEqual(stages[1], [verifyFullSteps.filter((step) => step.lane === "runtime")]);
  assert.deepEqual(stages[1][0].map((step) => step.name), ["doctor:e2e", "test:e2e:smoke:budget"]);
  assert.deepEqual(stages[2].flat().map((step) => step.name), ["git diff --check"]);
});

test("serial plan is the canonical order one step at a time", () => {
  assert.deepEqual(planStages(verifyFullSteps, verifyFullStages, true), verifyFullSteps.map((step) => [[step]]));
});

test("a step in a lane no stage runs is rejected instead of skipped", () => {
  assert.throws(() => planStages([{ name: "orphan", lane: "nowhere" }], [["policy"]]), /orphan/);
});

test("arguments are strict", () => {
  assert.deepEqual(parseVerifyArgs([]), { serial: false });
  assert.deepEqual(parseVerifyArgs(["--serial"]), { serial: true });
  assert.throws(() => parseVerifyArgs(["--skip"]), /Unknown option/);
});

test("npm steps reuse the running npm and fall back per platform", () => {
  assert.deepEqual(stepInvocation({ name: "lint" }, { npm_execpath: "/x/npm-cli.js" }, "win32"), {
    command: node, args: ["/x/npm-cli.js", "run", "lint"], shell: false,
  });
  assert.deepEqual(stepInvocation({ name: "lint" }, {}, "win32"), { command: "npm.cmd", args: ["run", "lint"], shell: true });
  assert.deepEqual(stepInvocation({ name: "lint" }, {}, "linux"), { command: "npm", args: ["run", "lint"], shell: false });
  assert.deepEqual(stepInvocation({ name: "git", command: "git", args: ["diff"] }, {}, "linux"), {
    command: "git", args: ["diff"], shell: false,
  });
});

test("all steps passing exits zero and prints whole step output with durations", async () => {
  const out = capture();
  const steps = [
    script("a", "one", "console.log('alpha-out'); console.error('alpha-err')"),
    script("b", "two", "console.log('beta-out')"),
    script("c", "last", "console.log('gamma-out')"),
  ];
  const code = await runVerifyFull({ steps, stages: [["one", "two"], ["last"]], log: out.log });
  const text = out.lines.join("\n");
  assert.equal(code, 0);
  for (const expected of ["alpha-out", "alpha-err", "beta-out", "gamma-out", "Full gate step durations", "total wall-clock", "Full gate passed: 3 of 3 steps."]) {
    assert.ok(text.includes(expected), expected);
  }
  assert.ok(text.indexOf("gamma-out") > text.indexOf("alpha-out") && text.indexOf("gamma-out") > text.indexOf("beta-out"));
});

test("lanes of one stage overlap in time", async () => {
  const sleep = "setTimeout(() => {}, 700)";
  const started = Date.now();
  const code = await runVerifyFull({ steps: [script("a", "one", sleep), script("b", "two", sleep)], stages: [["one", "two"]], ...quiet });
  assert.equal(code, 0);
  assert.ok(Date.now() - started < 1300, "two 700 ms lanes must not run back to back");
});

test("a failing step fails the gate with its exit code, stops other lanes, and skips later stages", async () => {
  const out = capture();
  const steps = [
    script("bad", "one", "console.error('boom'); process.exit(3)"),
    script("slow", "two", "setTimeout(() => console.log('slow-finished'), 20000)"),
    script("after-slow", "two", "console.log('after-slow-ran')"),
    script("later", "last", "console.log('later-ran')"),
  ];
  const started = Date.now();
  const code = await runVerifyFull({ steps, stages: [["one", "two"], ["last"]], log: out.log });
  const text = out.lines.join("\n");
  assert.equal(code, 3);
  assert.ok(Date.now() - started < 10000, "fail fast must not wait for the slow lane");
  assert.ok(text.includes("boom"));
  assert.ok(text.includes("Full gate failed at bad (exit 3)."));
  assert.match(text, /one\s+bad\s+FAILED \(exit 3\)/);
  assert.match(text, /two\s+slow\s+stopped/);
  assert.match(text, /two\s+after-slow\s+not run/);
  assert.match(text, /last\s+later\s+not run/);
  for (const absent of ["slow-finished", "after-slow-ran", "later-ran"]) assert.ok(!text.includes(absent), absent);
});

test("serial mode stops at the first failure", async () => {
  const out = capture();
  const steps = [script("ok", "one", ""), script("bad", "two", "process.exit(2)"), script("never", "one", "")];
  const code = await runVerifyFull({ steps, serial: true, log: out.log });
  assert.equal(code, 2);
  assert.match(out.lines.join("\n"), /one\s+never\s+not run/);
});

test("a command that cannot start fails the gate", async () => {
  const out = capture();
  const code = await runVerifyFull({ steps: [{ name: "missing", lane: "one", command: "jobsentinel-no-such-command" }], stages: [["one"]], log: out.log });
  assert.notEqual(code, 0);
  assert.ok(out.lines.join("\n").includes("could not start"));
});

test("summary lists every step in canonical order", () => {
  const steps = [{ name: "a", lane: "one" }, { name: "b", lane: "two" }];
  const text = formatSummary([{ name: "b", status: 0, durationMs: 1500 }], steps, 2000);
  assert.match(text, /one\s+a\s+not run\n\s+1\.5s\s+two\s+b\s+passed\n\s+2\.0s\s+total wall-clock/);
});
