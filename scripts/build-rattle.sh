#!/usr/bin/env bash
# Compile rablog with the Rattle compiler.
#
#   ./scripts/build-rattle.sh            uses `rattle-run` from PATH (rattleup), or
#                                        Docker image ghcr.io/nwnuyhs/rattle if missing
#
# Output: ./rablog, a static x86-64 Linux binary. This is an unproved build.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
cd "$HERE"
if command -v rattle-run >/dev/null 2>&1; then
  rattle-run --build-only --release --name rablog -o rablog .
else
  docker run --rm -v "$HERE":/src ghcr.io/nwnuyhs/rattle \
    rattle-run --build-only --release --name rablog -o rablog .
fi
ls -l rablog
