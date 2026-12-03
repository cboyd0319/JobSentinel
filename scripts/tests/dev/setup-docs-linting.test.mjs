// Proves the docs linting setup script runs Vale sync and the initializer from the repository root.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { createFixtureRunner, writeFixtureFile } from "../lib/filesystem-fixture.mjs";

const script = resolve(dirname(fileURLToPath(import.meta.url)), "../../dev/setup-docs-linting.sh");
const withFixture = createFixtureRunner("jobsentinel-docs-linting-");

test("setup-docs-linting runs vale sync and init.sh from the repository root", { skip: process.platform === "win32" }, () => {
  withFixture((root) => {
    const log = join(root, "calls.log");
    writeFixtureFile(root, "bin/vale", `#!/bin/sh\necho "vale $* in $PWD" >> "${log}"\n`);
    writeFixtureFile(root, "init.sh", `#!/bin/sh\necho "init in $PWD" >> "${log}"\n`);
    writeFixtureFile(root, "scripts/dev/.keep");
    copyFileSync(script, join(root, "scripts/dev/setup-docs-linting.sh"));
    for (const path of ["bin/vale", "init.sh", "scripts/dev/setup-docs-linting.sh"]) chmodSync(join(root, path), 0o755);

    execFileSync("bash", [join(root, "scripts/dev/setup-docs-linting.sh")], {
      env: { ...process.env, PATH: `${join(root, "bin")}:${process.env.PATH}`, INSTALL_HOOKS: "0" },
      stdio: "ignore",
    });

    const calls = readFileSync(log, "utf8").trim().split("\n");
    assert.deepEqual(calls.filter((line) => !line.startsWith("vale --version")), [`vale sync in ${root}`, `init in ${root}`]);
  });
});
