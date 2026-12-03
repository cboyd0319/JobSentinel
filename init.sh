#!/usr/bin/env bash
# Launches the shared Node initializer (scripts/harness/init.mjs) on macOS and Linux.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

exec node scripts/harness/init.mjs "$@"
