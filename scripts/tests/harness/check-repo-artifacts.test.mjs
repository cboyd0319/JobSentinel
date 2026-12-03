// Verifies artifact policy boundaries while preserving local agent metadata.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import {
  collectFilesystemBloat,
  collectUnexpectedRootEntries,
  isTrackedBloat,
  listTrackedFiles,
  normalizeRepoPath,
} from "../../harness/checks/repo-artifacts.mjs";

function writeFixtureFile(root, path, content = "") {
  const fullPath = join(root, path);
  mkdirSync(dirname(fullPath), { recursive: true });
  writeFileSync(fullPath, content, "utf8");
}

function withGitFixture(callback) {
  const root = mkdtempSync(join(tmpdir(), "jobsentinel-repo-artifacts-"));

  try {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    writeFixtureFile(
      root,
      "scripts/harness/contracts/repository-structure.json",
      `${JSON.stringify(
        {
          structure: {
            allowed_root_files: [
              ".nvmrc",
              "README.md",
              "package.json",
              "rust-toolchain.toml",
            ],
            allowed_top_level_directories: [".claude", "scripts", "src"],
          },
        },
        null,
        2,
      )}\n`,
    );
    callback(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("normalizeRepoPath converts Windows-style paths", () => {
  assert.equal(normalizeRepoPath("src\\components\\Settings.tsx"), "src/components/Settings.tsx");
});

test("artifact checks reject unexpected root entries and local artifacts", () => {
  withGitFixture((root) => {
    writeFixtureFile(root, "package.json", "{}\n");
    writeFixtureFile(root, "README.md", "# JobSentinel\n");
    writeFixtureFile(root, ".nvmrc", "24.17.0\n");
    writeFixtureFile(root, "rust-toolchain.toml", 'channel = "1.96.0"\n');
    writeFixtureFile(root, "scratch.log", "local log\n");
    writeFixtureFile(root, "dist/bundle.js", "generated\n");
    mkdirSync(join(root, "src/unused"), { recursive: true });

    assert.deepEqual(collectUnexpectedRootEntries(root).sort(), [
      "dist is not in the root allowlist",
      "scratch.log is not in the root allowlist",
    ]);

    assert.deepEqual(collectFilesystemBloat(root).sort(), [
      "dist/ is a disposable local artifact",
      "scratch.log is a disposable local artifact",
      "src/unused/ is an empty local directory",
    ]);
  });
});

test("artifact checks skip gitignored generated output but not unignored bloat", () => {
  withGitFixture((root) => {
    writeFixtureFile(root, ".git/info/exclude", "/dist\n/storybook-static\n/test-results/\n");
    writeFixtureFile(root, "package.json", "{}\n");
    writeFixtureFile(root, "dist/bundle.js", "generated\n");
    writeFixtureFile(root, "storybook-static/index.html", "generated\n");
    writeFixtureFile(root, "test-results/run.log", "generated\n");
    writeFixtureFile(root, "src/test-results/stray.js", "generated\n");

    assert.deepEqual(collectUnexpectedRootEntries(root), []);
    assert.deepEqual(collectFilesystemBloat(root), [
      "src/test-results/ is a disposable local artifact",
    ]);
  });
});

test("artifact checks preserve local agent metadata directories", () => {
  withGitFixture((root) => {
    writeFixtureFile(root, "package.json", "{}\n");
    writeFixtureFile(root, "README.md", "# JobSentinel\n");
    writeFixtureFile(root, ".claude/settings.local.json", "{}\n");
    writeFixtureFile(root, ".serena/project.local.yml", "language: rust\n");

    assert.deepEqual(collectUnexpectedRootEntries(root), []);
    assert.deepEqual(collectFilesystemBloat(root), []);
  });
});

test("tracked artifact checks preserve allowed generated schemas", () => {
  assert.equal(isTrackedBloat("src-tauri/gen/schemas/capabilities.json"), false);
  assert.equal(isTrackedBloat("src-tauri/gen/temporary-output.json"), true);
  assert.equal(isTrackedBloat("src/components/settings/README.md"), true);
  assert.equal(isTrackedBloat("IMPLEMENTATION_REPORT.md"), true);
});

test("listTrackedFiles returns existing tracked and untracked nonignored files", () => {
  withGitFixture((root) => {
    writeFixtureFile(root, "package.json", "{}\n");
    writeFixtureFile(root, "src/app.js", "export {};\n");
    writeFixtureFile(root, "src/deleted.js", "export {};\n");
    execFileSync("git", ["add", "package.json", "src/app.js", "src/deleted.js"], {
      cwd: root,
    });
    rmSync(join(root, "src/deleted.js"));
    // An unstaged new file must be scanned before it is committed.
    writeFixtureFile(root, "src/new.js", "export {};\n");
    writeFixtureFile(root, ".gitignore", "ignored.js\n");
    writeFixtureFile(root, "ignored.js", "export {};\n");

    assert.deepEqual(listTrackedFiles(root).sort(), [
      ".gitignore",
      "package.json",
      "scripts/harness/contracts/repository-structure.json",
      "src/app.js",
      "src/new.js",
    ]);
  });
});
