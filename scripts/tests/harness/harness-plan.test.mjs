// Verifies harness plan routing from changed paths to verification commands.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { collectChangedFiles, formatHarnessPlan, summarizeHarnessPlan } from "../../harness/plan.mjs";
import { classifyVerificationPath } from "../../harness/plan-paths.mjs";

function commandsFor(plan) {
  return plan.commands.map((entry) => entry.command);
}

test("routes every previously bypassed harness and configuration path", () => {
  const plan = summarizeHarnessPlan("/repo", {
    changedFiles: [
      ".nvmrc",
      ".github/CODEOWNERS",
      ".husky/pre-commit",
      ".sqlx/query.json",
      ".storybook/main.ts",
      "Cargo.toml",
      "crates/jobsentinel-domain/Cargo.toml",
      "playwright.config.ts",
      "scripts/harness/contracts/repository-structure.json",
    ],
  });
  const commands = commandsFor(plan);
  for (const required of [
    "npm run harness:check",
    "npm run lint:file-size",
    "npm run test:scripts",
    "npm run lint:deps",
    "npm run lint:architecture",
    "npm run typecheck",
    "npm run doctor:e2e",
    "npm run test:e2e:smoke",
    "npm run lint:sqlx",
    "npm run verify:rust",
    "npm run lint:security",
  ]) assert.ok(commands.includes(required), `missing ${required}`);
  assert.equal(plan.workflowFlags.harness, true);
  assert.equal(plan.workflowFlags.frontend, true);
  assert.equal(plan.workflowFlags.rust, true);
  assert.equal(plan.workflowFlags.security, true);
  assert.equal(plan.workflowFlags.e2e, true);
});

test("Rust sources with checked SQLx query macros select the SQLx metadata lint", () => {
  const root = mkdtempSync(join(tmpdir(), "jobsentinel-plan-sqlx-"));
  try {
    mkdirSync(join(root, "crates/store/src"), { recursive: true });
    writeFileSync(join(root, "crates/store/src/query.rs"), 'sqlx::query_as!(Row, "SELECT 1")\n', "utf8");
    writeFileSync(join(root, "crates/store/src/plain.rs"), "fn main() {}\n", "utf8");
    const routed = summarizeHarnessPlan(root, { changedFiles: ["crates/store/src/query.rs", "crates/store/src/deleted.rs"] });
    assert.deepEqual(routed.commands.find((entry) => entry.command === "npm run lint:sqlx")?.paths, ["crates/store/src/query.rs"]);
    const plain = summarizeHarnessPlan(root, { changedFiles: ["crates/store/src/plain.rs"] });
    assert.ok(!commandsFor(plain).includes("npm run lint:sqlx"));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("unknown paths fail closed to the full lane", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: ["unexpected-owner/new.file"] });
  assert.ok(commandsFor(plan).includes("npm run verify:full"));
  assert.equal(plan.workflowFlags.full, true);
  assert.match(formatHarnessPlan(plan), /Path has no verified owner/);
});

test("release workflow changes always select security verification", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: [".github/workflows/release.yml"] });
  assert.ok(commandsFor(plan).includes("npm run lint:security"));
  assert.equal(plan.workflowFlags.security, true);
});

test("skill-only changes select the skill package validator", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: ["skills/resume-tailoring/SKILL.md"] });
  assert.ok(commandsFor(plan).includes("npm run lint:skills"));
  assert.equal(plan.workflowFlags.skills, true);
});

test("Playwright configuration changes select the composite TypeScript build", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: ["playwright.config.ts"] });
  assert.ok(commandsFor(plan).includes("npm run typecheck"));
});

test("normalizes Windows path separators before routing", () => {
  const row = classifyVerificationPath("src\\app\\App.tsx");
  assert.equal(row.path, "src/app/App.tsx");
  assert.ok(row.flags.includes("frontend"));
});

test("invalid comparison bases fail closed", () => {
  assert.throws(
    () => collectChangedFiles("/repo", {
      since: "not-a-ref",
      execFileSync: (_command, args) => {
        if (args[0] === "diff" && args.at(-1) === "not-a-ref...HEAD") {
          const error = new Error("bad revision");
          error.stderr = "fatal: bad revision";
          throw error;
        }
        return "";
      },
    }),
    /git diff .* failed: fatal: bad revision/,
  );
});

test("changed-file collection includes base, staged, unstaged, deleted, and untracked paths", () => {
  const seen = [];
  const files = collectChangedFiles("/repo", {
    since: "base",
    execFileSync: (_command, args) => {
      seen.push(args.join(" "));
      if (args.at(-1) === "base...HEAD") return "committed.ts\ndeleted.ts\n";
      if (args.includes("--cached")) return "staged.ts\n";
      if (args[0] === "diff") return "unstaged.ts\n";
      return "untracked.ts\n";
    },
  });
  assert.deepEqual(files, ["committed.ts", "deleted.ts", "staged.ts", "unstaged.ts", "untracked.ts"]);
  assert.ok(seen.some((args) => args.includes("--diff-filter=ACDMRTUXB")));
});

test("no diff selects only restart-state validation", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: [] });
  assert.deepEqual(commandsFor(plan), ["npm run harness:session"]);
});

test("a command selected by several owners is planned once with every reason and path", () => {
  const plan = summarizeHarnessPlan("/repo", { changedFiles: ["crates/jobsentinel-domain/src/lib.rs", "src/app/App.tsx"] });
  const architecture = plan.commands.filter((entry) => entry.command === "npm run lint:architecture");
  assert.equal(architecture.length, 1);
  assert.deepEqual(architecture[0].paths, ["crates/jobsentinel-domain/src/lib.rs", "src/app/App.tsx"]);
  assert.equal(architecture[0].reasons.length, 2);
  assert.equal(new Set(commandsFor(plan)).size, plan.commands.length);
});

test("lintable script changes select the script linter once", () => {
  const plan = summarizeHarnessPlan("/repo", {
    changedFiles: ["scripts\\harness\\plan.mjs", "scripts/legacy/tool.js", "scripts/harness/contracts/harness.json", "scripts/run.sh"],
  });
  const lint = plan.commands.filter((entry) => entry.command === "npm run lint:scripts");
  assert.equal(lint.length, 1);
  assert.deepEqual(lint[0].paths, ["scripts/harness/plan.mjs", "scripts/legacy/tool.js"]);
  assert.deepEqual(lint[0].reasons, ["Lintable repository scripts changed."]);
  assert.ok(commandsFor(plan).includes("npm run test:scripts"));
  assert.match(formatHarnessPlan(plan), /npm run lint:scripts\n {3}Reason: Lintable repository scripts changed\./);
});

test("paths outside the script linter do not select it", () => {
  for (const path of ["scripts/harness/contracts/harness.json", "scripts/run.sh", "src/app/App.tsx", "eslint.config.js", "docs/scripts/example.mjs"]) {
    const plan = summarizeHarnessPlan("/repo", { changedFiles: [path] });
    assert.ok(!commandsFor(plan).includes("npm run lint:scripts"), `unexpected lint:scripts for ${path}`);
  }
});

test("every change runs the cheap repository-wide content sensors", () => {
  for (const path of ["docs/features/job-sources.md", "src/app/App.tsx", "crates/jobsentinel-domain/src/lib.rs", "Cargo.toml"]) {
    const commands = commandsFor(summarizeHarnessPlan("/repo", { changedFiles: [path] }));
    for (const required of ["npm run lint:bloat", "npm run lint:language"]) {
      assert.ok(commands.includes(required), `missing ${required} for ${path}`);
    }
  }
});

test("source changes select the security, duplication, and test-quality sensors that scan them", () => {
  for (const path of ["src/app/App.tsx", "src-tauri/src/ipc/jobs.rs", "crates/jobsentinel-sources/src/scrapers/greenhouse.rs", "tests/e2e/playwright/smoke.spec.ts", "scripts/checks/secrets.mjs"]) {
    const commands = commandsFor(summarizeHarnessPlan("/repo", { changedFiles: [path] }));
    for (const required of ["npm run lint:security", "npm run lint:dup", "npm run lint:tests"]) {
      assert.ok(commands.includes(required), `missing ${required} for ${path}`);
    }
  }
});

test("IPC surfaces and command-count claims select the Tauri invoke check", () => {
  for (const path of ["src/platform/tauri/commandClient.ts", "src-tauri/src/ipc/registry.rs", "README.md", "docs/ROADMAP.md"]) {
    assert.ok(commandsFor(summarizeHarnessPlan("/repo", { changedFiles: [path] })).includes("npm run lint:tauri-invokes"), path);
  }
  assert.ok(!commandsFor(summarizeHarnessPlan("/repo", { changedFiles: ["crates/jobsentinel-domain/src/lib.rs"] })).includes("npm run lint:tauri-invokes"));
});

test("resources shared with the frontend select frontend and Rust lanes", () => {
  const commands = commandsFor(summarizeHarnessPlan("/repo", { changedFiles: ["resources/taxonomies/application-screening-aliases.json"] }));
  for (const required of ["npm run typecheck", "npm run test:run", "npm run verify:rust"]) assert.ok(commands.includes(required), `missing ${required}`);
});

test("lockfiles, npm configuration, and manifests select dependency pins and rationale", () => {
  for (const path of ["Cargo.lock", "package-lock.json", ".npmrc", "crates/jobsentinel-domain/Cargo.toml"]) {
    const plan = summarizeHarnessPlan("/repo", { changedFiles: [path] });
    for (const required of ["npm run lint:deps", "npm run lint:deps:why"]) assert.ok(commandsFor(plan).includes(required), `missing ${required} for ${path}`);
    assert.equal(plan.workflowFlags.full, false, path);
  }
});

test("workflow changes select the action pin check", () => {
  assert.ok(commandsFor(summarizeHarnessPlan("/repo", { changedFiles: [".github/workflows/release.yml"] })).includes("npm run lint:actions"));
});
