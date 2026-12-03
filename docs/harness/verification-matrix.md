<!-- Routes development checks by changed owner and reserves exhaustive proof for release qualification. -->

# Verification Matrix

Select checks by the claim and changed owner. Run
`npm run harness:plan -- --since <valid-ref>` when the diff is not obvious.
The planner conservatively lists aggregate coverage; its broad test commands
are not an automatic per-edit queue. During development, select the focused
checks below, preserving the full-lane triggers and release gate.

## Fast Lane

Every maintained change:

```bash
npm run harness:check
npm run lint:file-size
npm run lint:bloat
npm run lint:language
git diff --check
```

`lint:bloat` and `lint:language` are repository-wide content sensors whose
privacy, docs-drift, product-copy, and language rules key on individual paths,
so any maintained file can trip them. Add the closest parser, compiler, linter,
or focused test for the owner.

## Targeted Owners

| Change | Required checks |
| ------ | --------------- |
| Harness, init, state, scripts, validation | `npm run harness:check` plus the affected `node --test` script/contract files and `npm run lint:scripts` for `scripts/**/*.{js,mjs}`; use `npm run test:scripts` for script-wide changes |
| Documentation or copy | `npm run lint:docs`, `npm run lint:language` |
| Any source under `src`, `src-tauri`, `crates`, `tests`, or `scripts` | `npm run lint:security` (includes `lint:external-ai`), `npm run lint:dup`, `npm run lint:tests` |
| Frontend invokes, Tauri command registration, or the command counts in `README.md` and `docs/ROADMAP.md` | `npm run lint:tauri-invokes` |
| Frontend source or config, or shared `resources/` | `npm run lint:architecture`, `npm run typecheck`, `npm run lint`, closest Vitest test |
| Cross-component UI behavior | Frontend checks plus `npm run doctor:e2e` and affected Playwright journey |
| Owned Rust/Tauri source | `npm run lint:architecture`, pinned formatting, the affected crate/test filter through `node scripts/dev/run-cargo.mjs test`, and scoped clippy |
| Cargo workspace, shared Rust contracts, or broad resource changes | Owning checks plus `npm run verify:rust`; use the full lane when the shared boundary requires it |
| SQL or SQLx metadata | Rust checks plus `npm run lint:sqlx`; use `npm run sqlx:prepare` only when metadata must change |
| Security, privacy, credentials, hook, workflow | `npm run lint:security`, `npm run lint:deps`, relevant contract tests; workflows add `npm run lint:actions` |
| Dependency change, including `Cargo.lock`, `package-lock.json`, and `.npmrc` | `npm run lint:deps`, `npm run lint:deps:why`, audit, owning tests, and build |

## Security Claim Matrix

| Surface | Required evidence |
| ------- | ----------------- |
| URL, file path, command, or HTML input | Unit tests for malicious input |
| Credential handling | Keyring behavior check and no plaintext path |
| External network destination | Privacy docs update and explicit user configuration |
| Browser automation | Human-in-the-loop submit behavior preserved |
| Browser extension manifest | least-privilege manifest review and no broad host permissions |
| Scraper behavior | Rate limit and error handling tests |

## Full Local Gate

`npm run verify:full` runs the canonical broad gate: harness and file-size
semantics, read-only doctor, architecture, security and external AI gateway
boundaries, dependency and action policy, SQLx metadata, duplication and test
quality, IPC registration, docs and Markdown links, skill packages, language,
type checking, lint, script and frontend tests, production and Storybook builds,
the bounded runtime smoke journey, the Rust workspace gate, and whitespace
validation.

`scripts/harness/verify-full.mjs` owns the step list, and `npm run harness:check`
fails when a `lint:*` sensor is not reachable from it. By default the policy,
frontend, and Rust lanes run concurrently, then the runtime smoke journey runs
alone so its wall-clock budget is not measured under CPU contention, then
whitespace validation. The gate builds with `npm run build:bundle` because its
`typecheck` step already runs `tsc --build` over the project that `npm run
build` checks with `tsc`. Each step prints its whole output when it finishes, the
first failure stops the other lanes and sets the exit code, and a per-step
duration summary ends the run. `npm run verify:full:serial` runs the same steps
one at a time in canonical order with live output; use it to debug a failure or
on a machine where concurrent lanes are unstable.

Use it for shared contracts, broad refactors, uncertain routing, or a repository
completion claim. A narrow lane cannot claim whole-repository health.
Do not run it merely because a development milestone or checkpoint ends.
Name the shared risk before expanding beyond focused checks. Reuse applicable
evidence while source, environment, and inputs remain unchanged.

## Release Gate

Release execution needs separate authority. Before an authorized release, run:

```bash
npm run verify:full
npm run lint:sqlx
npm run test:e2e:all
node scripts/dev/run-cargo.mjs test --workspace --all-features
npm run release:readiness -- --version <version>
```

Then run platform packaging, signature, notarization, SBOM, checksum, artifact,
and public verification for the selected platforms. Workflow configuration alone
is not execution evidence.
For v3.0, the master plan places this campaign after M9/M10 development and
Gate 5, in M11. Current 8 GiB, installed-platform, production-signing, and
full-workflow evidence remains mandatory there. Earlier integration checks
are limited to a concrete architecture, security, data-loss, or changed-boundary
question; they do not replace final release qualification.

## Evidence

Durable completion evidence records the feature id, repository revision or
explicit working-tree checkpoint, command, exit status, relevant result,
platform, timestamp, and caveat. A skipped required check is a gap. Keep raw
logs and sensitive payloads out of the repository.
