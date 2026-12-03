// Verifies the harness contract, hosted-workflow policy, gate reachability, and canonical state rules.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

import { checkHarness } from "../../checks/harness.mjs";
import { collectStaleSensorTargets, noCiExceptionId, unreachableLintScripts, validateHostedWorkflows, validateRetirement } from "../../harness/contract.mjs";
import { collectProductionExternalAiRequestFeatureIds } from "../../harness/external-ai-features.mjs";
import { collectStateViolations, validateFeatureList } from "../../harness/state.mjs";

const root = resolve(".");

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

function writeFixtureFile(fixtureRoot, path, content) {
  const fullPath = join(fixtureRoot, path);
  mkdirSync(dirname(fullPath), { recursive: true });
  writeFileSync(fullPath, content, "utf8");
}

function withFixture(callback) {
  const fixtureRoot = mkdtempSync(join(tmpdir(), "jobsentinel-harness-state-"));
  try {
    callback(fixtureRoot);
  } finally {
    rmSync(fixtureRoot, { recursive: true, force: true });
  }
}

function validFeatureList() {
  return {
    schema: "jobsentinel.feature_list.v1",
    project: "Fixture",
    last_updated: "2026-07-14",
    active_status: "active",
    features: [
      {
        id: "one",
        priority: 1,
        area: "harness",
        title: "One feature",
        behavior: "One observable behavior.",
        user_visible_behavior: "One visible outcome.",
        status: "active",
        verification: ["npm test"],
        evidence: [],
        blocker: "",
        next_trigger: "Verify it.",
      },
    ],
  };
}

test("live harness satisfies the canonical semantic contract", () => {
  assert.deepEqual(checkHarness(root), []);
});

test("every lint sensor runs in the full gate directly or through an aggregate", () => {
  const scripts = {
    "lint:direct": "node a.mjs",
    "lint:nested": "node b.mjs",
    "lint:security": "node c.mjs && npm run lint:nested",
    "lint:aggregate": "npm run lint:direct && npm run lint:nested",
    "lint:orphan": "node orphan.mjs",
    "lint:partial": "npm run lint:direct && npm run lint:orphan",
    "lint:md:fix": "markdownlint --fix",
    "lint:file-size": "node sizes.mjs",
  };
  assert.deepEqual(unreachableLintScripts(scripts, ["lint:direct", "lint:security"]), ["lint:orphan", "lint:partial"]);
  assert.deepEqual(unreachableLintScripts(readJson("package.json").scripts), []);
});

test("per-path sensor registries fail when a target file no longer exists", () => {
  withFixture((fixtureRoot) => {
    const registries = { "fixture/registry.mjs": { targets: new Set(["src/live.ts", "src/deleted.ts"]), helper: () => true } };
    writeFixtureFile(fixtureRoot, "src/live.ts", "export {};\n");
    assert.deepEqual(collectStaleSensorTargets(fixtureRoot, registries), [
      "remove or retarget stale sensor target fixture/registry.mjs targets: src/deleted.ts",
    ]);
    writeFixtureFile(fixtureRoot, "src/deleted.ts", "export {};\n");
    assert.deepEqual(collectStaleSensorTargets(fixtureRoot, registries), []);
  });
});

test("retired-command scan fails on a missing canonical reference instead of skipping it", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(fixtureRoot, "docs/live.md", "Run `npm run harness:score`.\n");
    const violations = [];
    validateRetirement(fixtureRoot, { retired_commands: ["harness:score"], canonical_reference_paths: ["docs/live.md", "docs/deleted.md"] }, violations);
    assert.deepEqual(violations, [
      "docs/live.md references retired command: npm run harness:score",
      "canonical reference path does not exist: docs/deleted.md",
    ]);
  });
});

test("retired-path scan fails when a canonical reference still points at a retired path", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(fixtureRoot, "docs/live.md", "Review against docs/harness/manifest.json.\n");
    const violations = [];
    validateRetirement(fixtureRoot, { retired_paths: ["docs/harness/manifest.json"], canonical_reference_paths: ["docs/live.md"] }, violations);
    assert.deepEqual(violations, ["docs/live.md references retired path: docs/harness/manifest.json"]);
  });
});

test("harness manifest names one owner per required subsystem and retired paths", () => {
  const manifest = readJson("scripts/harness/contracts/harness.json");
  const repositoryStructure = readJson("scripts/harness/contracts/repository-structure.json");
  assert.equal(manifest.schema_version, 1);
  assert.deepEqual(Object.keys(manifest.owners).sort(), [
    "architecture", "environment", "feedback", "instructions", "state", "tools",
  ]);
  assert.ok(manifest.required_pack.includes("docs/harness/current-status.md"));
  assert.ok(manifest.required_pack.includes("scripts/harness/state/feature-list.json"));
  assert.ok(manifest.required_pack.includes("init.sh"));
  assert.ok(manifest.required_pack.includes("init.ps1"));
  assert.ok(manifest.retired_commands.includes("harness:score"));
  assert.ok(manifest.canonical_reference_paths.includes(".github/PULL_REQUEST_TEMPLATE.md"));
  assert.equal(manifest.hosted_workflows.ci_enabled, false);
  assert.equal(manifest.hosted_workflows.authoritative_ci.length, 0);
  assert.equal(manifest.canonical_requirement_exceptions[0].id, noCiExceptionId);
  assert.match(manifest.canonical_requirement_exceptions[0].canonical_status, /nonconforming user override/);
  assert.equal(manifest.owners.feedback.local_hook_root, ".husky");
  assert.ok(!repositoryStructure.structure.allowed_configuration_roots.includes(".claude"));
});

test("hosted workflow policy rejects incomplete enabled CI", () => {
  withFixture((fixtureRoot) => {
    const path = ".github/workflows/ci.yml";
    writeFixtureFile(
      fixtureRoot,
      path,
      `name: CI

on:
  workflow_dispatch:

env:
  HOSTED_EXECUTION_DISABLED: "true"

jobs:
  unsafe:
    runs-on: ubuntu-latest
    steps:
      - if: \${{ false }}
        run: exit 0
`,
    );
    const violations = [];
    validateHostedWorkflows(
      fixtureRoot,
      { hosted_workflows: { ci_enabled: true, authoritative_ci: [path], manual_release: [] } },
      violations,
    );
    assert.match(violations.join("\n"), /must enable pull_request verification/);
    assert.match(violations.join("\n"), /must not contain a hosted-execution disable guard/);
  });
});

test("hosted workflow policy accepts only the exact active no-CI exception", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(
      fixtureRoot,
      "docs/developer/CI_CD.md",
      "# Verification\n\nNo hosted continuous integration is configured.\n",
    );
    const liveManifest = readJson("scripts/harness/contracts/harness.json");
    const violations = [];
    validateHostedWorkflows(
      fixtureRoot,
      {
        owners: { feedback: { hosted_workflow_root: ".github/workflows" } },
        hosted_workflows: {
          ci_enabled: false,
          authoritative_ci: [],
          manual_release: [],
          no_ci_projections: ["docs/developer/CI_CD.md"],
        },
        canonical_requirement_exceptions: liveManifest.canonical_requirement_exceptions,
      },
      violations,
    );
    assert.deepEqual(violations, []);
  });
});

test("hosted workflow policy rejects automatic CI while the exception is active", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(
      fixtureRoot,
      ".github/workflows/rogue.yml",
      "name: Rogue\non:\n  pull_request:\njobs: {}\n",
    );
    const liveManifest = readJson("scripts/harness/contracts/harness.json");
    const violations = [];
    validateHostedWorkflows(
      fixtureRoot,
      {
        owners: { feedback: { hosted_workflow_root: ".github/workflows" } },
        hosted_workflows: { ci_enabled: false, authoritative_ci: [], manual_release: [] },
        canonical_requirement_exceptions: liveManifest.canonical_requirement_exceptions,
      },
      violations,
    );
    assert.match(violations.join("\n"), /must not define automatic CI triggers/);
  });
});

test("automatic CI trigger detection covers every YAML form of the on key", () => {
  const forms = {
    "flow-list.yml": "on: [push, workflow_dispatch]\njobs: {}\n",
    "scalar.yml": "on: pull_request\njobs: {}\n",
    "quoted-four-space.yml": '"on":\n    schedule:\n      - cron: "0 0 * * *"\njobs: {}\n',
    "manual.yml": "on:\n  workflow_dispatch:\njobs: {}\n",
    "reusable.yml": "on: workflow_call\njobs: {}\n",
  };
  withFixture((fixtureRoot) => {
    for (const [name, text] of Object.entries(forms)) writeFixtureFile(fixtureRoot, `.github/workflows/${name}`, text);
    const violations = [];
    validateHostedWorkflows(
      fixtureRoot,
      {
        owners: { feedback: { hosted_workflow_root: ".github/workflows" } },
        hosted_workflows: { ci_enabled: false, authoritative_ci: [], manual_release: [] },
        canonical_requirement_exceptions: readJson("scripts/harness/contracts/harness.json").canonical_requirement_exceptions,
      },
      violations,
    );
    const flagged = violations.filter((line) => line.includes("automatic CI triggers")).map((line) => line.split(" ")[0]).sort();
    assert.deepEqual(flagged, [".github/workflows/flow-list.yml", ".github/workflows/quoted-four-space.yml", ".github/workflows/scalar.yml"]);
  });
});

test("hosted workflow policy rejects stale current CI documentation", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(
      fixtureRoot,
      "docs/developer/TESTING.md",
      "# Testing\n\nTests run in CI with two retries.\n",
    );
    const liveManifest = readJson("scripts/harness/contracts/harness.json");
    const violations = [];
    validateHostedWorkflows(
      fixtureRoot,
      {
        owners: { feedback: { hosted_workflow_root: ".github/workflows" } },
        hosted_workflows: {
          ci_enabled: false,
          authoritative_ci: [],
          manual_release: [],
          no_ci_projections: ["docs/developer/TESTING.md"],
        },
        canonical_requirement_exceptions: liveManifest.canonical_requirement_exceptions,
      },
      violations,
    );
    assert.match(violations.join("\n"), /must state the active pre-alpha-private-no-ci posture/);
    assert.match(violations.join("\n"), /must not claim tests run in hosted CI/);
  });
});

test("feature validator rejects ambiguous, unsupported, and unevidenced state", () => {
  const noActive = validFeatureList();
  noActive.features[0].status = "not_started";
  assert.match(validateFeatureList(root, noActive).join("\n"), /exactly one active feature; found 0/);

  const duplicate = validFeatureList();
  duplicate.features.push({ ...duplicate.features[0] });
  assert.match(validateFeatureList(root, duplicate).join("\n"), /feature id must be unique/);

  const passing = validFeatureList();
  passing.features[0].status = "passing";
  assert.match(validateFeatureList(root, passing).join("\n"), /passing requires evidence/);

  const blocked = validFeatureList();
  blocked.features[0].status = "blocked";
  blocked.features.push({ ...validFeatureList().features[0], id: "active-two" });
  assert.match(validateFeatureList(root, blocked).join("\n"), /blocked status requires blocker/);
});

test("progress markers must agree with the feature ledger", () => {
  withFixture((fixtureRoot) => {
    writeFixtureFile(fixtureRoot, "scripts/harness/state/feature-list.json", `${JSON.stringify(validFeatureList(), null, 2)}\n`);
    writeFixtureFile(
      fixtureRoot,
      "docs/harness/current-status.md",
      "# Progress\n\nLast updated: 2026-07-13\n\n- Active feature: `wrong`\n- Status: `active`\n",
    );
    const violations = collectStateViolations(fixtureRoot).join("\n");
    assert.match(violations, /active feature must match/);
    assert.match(violations, /last-updated dates must match/);
  });
});

test("a feature passing at HEAD can be neither reopened nor removed", () => {
  withFixture((fixtureRoot) => {
    const git = (...args) => execFileSync("git", ["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid", ...args], { cwd: fixtureRoot, stdio: "ignore" });
    const ledger = validFeatureList();
    ledger.features.push({ ...ledger.features[0], id: "done", priority: 2, status: "passing" }, { ...ledger.features[0], id: "gone", priority: 3, status: "passing" });
    const writeLedger = (value) => writeFixtureFile(fixtureRoot, "scripts/harness/state/feature-list.json", `${JSON.stringify(value, null, 2)}\n`);
    writeLedger(ledger);
    writeFixtureFile(fixtureRoot, "docs/harness/current-status.md", "Last updated: 2026-07-14\n\n- Active feature: `one`\n- Status: `active`\n");
    git("init", "--quiet");
    git("add", ".");
    git("commit", "--quiet", "-m", "baseline");
    assert.doesNotMatch(collectStateViolations(fixtureRoot).join("\n"), /irreversible/);

    ledger.features[1].status = "not_started";
    ledger.features.pop();
    writeLedger(ledger);
    const violations = collectStateViolations(fixtureRoot).join("\n");
    assert.match(violations, /feature done was passing at HEAD; passing is irreversible/);
    assert.match(violations, /feature gone was passing at HEAD and must not be removed; passing is irreversible/);
  });
});

test("feature privacy labels cover shipped external AI requests", () => {
  const labels = readJson("docs/harness/feature-privacy-labels.json");
  const featuresById = new Map(labels.features.map((feature) => [feature.id, feature]));
  const featureIds = collectProductionExternalAiRequestFeatureIds();
  assert.ok(featureIds.length > 0, "external AI request scan found no shipped feature ids; the scan is vacuous");
  for (const featureId of featureIds) {
    const feature = featuresById.get(featureId);
    assert.ok(feature, `missing privacy label manifest entry for ${featureId}`);
    assert.equal(feature.externalAi.allowed, true);
    assert.ok(feature.labels.includes("External AI optional") || feature.labels.includes("External AI required"));
  }
});

test("canonical state and manifest contain no local home paths", () => {
  const text = ["docs/harness/current-status.md", "scripts/harness/state/feature-list.json", "scripts/harness/contracts/harness.json"]
    .map((path) => readFileSync(path, "utf8"))
    .join("\n");
  assert.doesNotMatch(text, /(?:\/Users\/[^/<\s]+\/|[A-Za-z]:\\Users\\[^\\<\s]+\\)/);
});
