#!/bin/sh
# The project's one quality gate (R-INIT-010): every check runs from here.
#
# Unit tests always run. The game checks run only when the player's own data is found, because
# no game content is in the repository: set ARENAVM_EF2 and ARENAVM_ALICE to the data folders.
set -eu
cd "$(dirname "$0")/.."
PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo test --release
cargo build --release
bin=target/release/arenavm
ef2="${ARENAVM_EF2:-../games/Elite Force 2}"
if [ -d "$ef2" ]; then
    "$bin" --data "$ef2" --arena-check
    "$bin" --data "$ef2" --arena-save-check
    # The training levels and the opening run to their exits; the fight hook shoots what must be shot.
    for map in ent-training1 ent-training2 ent-training3 ent-training4 m0-intro credits; do
        ARENAVM_VISIT_FIGHT=1 "$bin" --data "$ef2" --arena-visit-check "$map" | tail -1 | grep -q "reached its exit"
    done
else
    echo "Elite Force II data not found; game checks skipped"
fi
alice="${ARENAVM_ALICE:-../games/Alice1/bin/base}"
if [ -d "$alice" ]; then
    "$bin" --data "$alice" --validate-all | tail -1 | grep -q "^PASS"
else
    echo "Alice data not found (ARENAVM_ALICE); Alice check skipped"
fi
echo "checks: passed"
