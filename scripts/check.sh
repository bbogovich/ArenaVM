#!/bin/sh
# The project's one quality gate (R-INIT-010): every check runs from here.
#
# Unit tests always run. The game checks run only when the player's own data is found, because
# no game content is in the repository: set ARENAVM_EF2, ARENAVM_ALICE and ARENAVM_EF1 to the
# data folders. They run side by side, each with its own home and its own log in target/check/.
set -eu
# Game windows stay behind the developer's own.
export ARENAVM_BACKGROUND=1
cd "$(dirname "$0")/.."
PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release --all-targets
bin=target/release/arenavm
logs="$PWD/target/check"
mkdir -p "$logs"
# start <name> <what its last line must hold> <arguments...>
start() {
    name=$1 expected=$2
    shift 2
    names="$names $name"
    (
        export ARENAVM_HOME="$logs/home-$name"
        mkdir -p "$ARENAVM_HOME"
        echo 1 > "$logs/$name.rc"
        if "$bin" "$@" > "$logs/$name.log" 2>&1 && tail -1 "$logs/$name.log" | grep -q "$expected"; then
            echo 0 > "$logs/$name.rc"
        fi
    ) &
}
(
    echo 1 > "$logs/unit-tests.rc"
    if cargo test --release > "$logs/unit-tests.log" 2>&1; then
        echo 0 > "$logs/unit-tests.rc"
    fi
) &
# Shared code names no game (R-GEN-001): tools/check_boundaries.py and its own tests.
(
    echo 1 > "$logs/boundaries.rc"
    if { python3 -B -m unittest discover -s tools -p test_check_boundaries.py \
        && python3 -B tools/check_boundaries.py; } > "$logs/boundaries.log" 2>&1; then
        echo 0 > "$logs/boundaries.rc"
    fi
) &
names="unit-tests boundaries"
ef2="${ARENAVM_EF2:-../games/Elite Force 2}"
if [ -d "$ef2" ]; then
    start ef2-maps "" --data "$ef2" --arena-check
    start ef2-saves "" --data "$ef2" --arena-save-check
    # The training levels and the opening run to their exits; the fight hook shoots what must be shot.
    export ARENAVM_VISIT_FIGHT=1
    for map in ent-training1 ent-training2 ent-training3 ent-training4 m0-intro credits; do
        start "$map" "reached its exit" --data "$ef2" --arena-visit-check "$map"
    done
    unset ARENAVM_VISIT_FIGHT
else
    echo "Elite Force II data not found (ARENAVM_EF2); its checks skipped"
fi
alice="${ARENAVM_ALICE:-../games/Alice1/bin/base}"
if [ -d "$alice" ]; then
    start alice "^PASS" --data "$alice" --validate-all
else
    echo "Alice data not found (ARENAVM_ALICE); Alice check skipped"
fi
ef1="${ARENAVM_EF1:-../games/EliteForce/gog/BaseEF}"
if [ -d "$ef1" ]; then
    start ef1-maps "" --data "$ef1" --arena-check
else
    echo "Elite Force data not found (ARENAVM_EF1); its check skipped"
fi
wait
failed=0
for name in $names; do
    if [ "$(cat "$logs/$name.rc")" = 0 ]; then
        echo "ok $name: $(grep . "$logs/$name.log" | tail -1 | cut -c1-160)"
    else
        failed=1
        echo "FAILED $name, from $logs/$name.log:"
        tail -20 "$logs/$name.log"
    fi
done
[ "$failed" = 0 ]
echo "checks: passed"
