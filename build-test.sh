#!/usr/bin/env bash
# =============================================================================
# EH3D-VISION-STUDIO - build-test.sh
# Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
# GPL-3.0-or-later - see LICENSE
# =============================================================================
# EH3D-VISION-STUDIO build-test launcher: a build that is checked and not kept, shown in a live panel; the version, the manifest and the CHANGELOG are never changed. GPL-3.0-or-later.
# PRETTY_RUN_BEGIN
if [ -z "${PRETTY_RUN:-}" ] && [ -f "$(dirname "$0")/tools/pretty_run.py" ] && command -v python3 >/dev/null 2>&1; then
    NOPAUSE=1 PRETTY_RUN=1 exec python3 "$(dirname "$0")/tools/pretty_run.py" --wrap --mode "${PRETTY_MODE:-build-test}" -- bash "$0" "$@"
fi
# PRETTY_RUN_END
cd "$(dirname "$0")" || exit 1
cargo build --release --locked || exit $?
cargo test --no-run --locked
