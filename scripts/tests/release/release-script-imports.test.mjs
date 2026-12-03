// Proves scripts that release workflow steps run before `npm ci` import only Node built-ins and repo files.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const workflowDir = resolve(repoRoot, ".github/workflows");
const npmScripts = JSON.parse(readFileSync(resolve(repoRoot, "package.json"), "utf8")).scripts;
const specifierPattern = /(?:^|\n)\s*(?:import|export)\s[^;]*?from\s+["']([^"']+)["']|(?:^|\n)\s*import\s+["']([^"']+)["']|\bimport\(\s*["']([^"']+)["']\s*\)/g;
const nodeScriptPattern = /\bnode\s+(scripts\/[\w./-]+\.mjs)/g;

function scriptsIn(command) {
  const direct = [...command.matchAll(nodeScriptPattern)].map((match) => match[1]);
  const viaNpm = [...command.matchAll(/\bnpm run\s+([\w:-]+)/g)].flatMap((match) => {
    assert(npmScripts[match[1]], `unknown npm script ${match[1]}`);
    return scriptsIn(npmScripts[match[1]]);
  });
  return [...direct, ...viaNpm];
}

function installFreeEntrypoints() {
  const entries = new Set();
  for (const file of readdirSync(workflowDir).filter((name) => name.endsWith(".yml"))) {
    const workflow = parse(readFileSync(resolve(workflowDir, file), "utf8"));
    for (const job of Object.values(workflow.jobs ?? {})) {
      for (const step of job.steps ?? []) {
        if (/\bnpm ci\b/.test(step.run ?? "")) break;
        for (const script of scriptsIn(step.run ?? "")) entries.add(script);
      }
    }
  }
  return [...entries].sort();
}

function importGraph(entry) {
  const seen = new Map();
  const visit = (path) => {
    if (seen.has(path)) return;
    const specifiers = [...readFileSync(path, "utf8").matchAll(specifierPattern)].map((match) => match[1] ?? match[2] ?? match[3]);
    seen.set(path, specifiers);
    for (const specifier of specifiers) {
      if (specifier.startsWith(".")) visit(resolve(dirname(path), specifier));
    }
  };
  visit(resolve(repoRoot, entry));
  return seen;
}

test("release workflow steps before npm ci run the install-free release entrypoints", () => {
  const entries = installFreeEntrypoints();
  for (const entry of [
    "scripts/release/confirm-verified-draft.mjs",
    "scripts/release/publish-gate.mjs",
    "scripts/release/publish-release.mjs",
    "scripts/release/stage-target.mjs",
    "scripts/release/verify-public-release-assets.mjs",
  ]) {
    assert(entries.includes(entry), entry);
  }
});

test("scripts run before npm ci import only node: built-ins and relative repository modules", () => {
  for (const entry of installFreeEntrypoints()) {
    for (const [path, specifiers] of importGraph(entry)) {
      for (const specifier of specifiers) {
        assert(specifier.startsWith("node:") || specifier.startsWith("."), `${entry}: ${path} imports third-party ${specifier}`);
      }
    }
  }
});
