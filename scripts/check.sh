#!/bin/sh
# The project's one quality gate (R-INIT-010): every check runs from here.
#
# Unit tests always run. The game checks run only when the player's own data is found, because
# no game content is in the repository. It is looked for in ../games; ARENAVM_EF2, ARENAVM_ALICE and
# ARENAVM_EF1 name other folders, and one that is named must be there. The checks run side by side,
# each with its own home and its own log in target/check/.
#
#   sh scripts/check.sh          the everyday run: all of the above and Alice's quick checks
#   sh scripts/check.sh alice    the second stage, before and after moving Alice's code: all of
#                                Alice's own checks, the slow and the windowed ones included
set -eu
stage=${1:-}
case $stage in
    "" | alice) ;;
    *) echo "no such stage: $stage (the only named one is alice)" >&2; exit 2 ;;
esac
# Game windows stay behind the developer's own.
export ARENAVM_BACKGROUND=1
unset CDPATH
caller=$PWD
cd "$(dirname "$0")/.."
# folder <variable> <its value> <default>: the data folder's full path, because the engine enters its
# home before it opens the data. Nothing when the default isn't there; an error when a named one isn't.
folder() {
    if [ -z "$2" ]; then
        if [ -d "$3" ]; then (cd "$3" && pwd); fi
    elif ! (cd "$caller" && cd "$2" && pwd) 2>/dev/null; then
        echo "$1 names a folder that is not there: $2" >&2
        return 1
    fi
}
missing=0
ef2=$(folder ARENAVM_EF2 "${ARENAVM_EF2:-}" "../games/Elite Force 2") || missing=1
alice=$(folder ARENAVM_ALICE "${ARENAVM_ALICE:-}" ../games/Alice1/bin/base) || missing=1
ef1=$(folder ARENAVM_EF1 "${ARENAVM_EF1:-}" ../games/EliteForce/gog/BaseEF) || missing=1
[ "$missing" = 0 ]
PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release --all-targets
bin=target/release/arenavm
logs="$PWD/target/check"
mkdir -p "$logs"
# Alice's own checks (R-GEN-003): tools/alice_checks.py holds the lists, and runs a few at a time.
alice_checks() {
    python3 -B tools/alice_checks.py "$bin" "$alice" "$logs/alice" "$1"
}
if [ "$stage" = alice ]; then
    if [ -z "$alice" ]; then
        echo "Alice data not found (ARENAVM_ALICE); her checks need it" >&2
        exit 1
    fi
    alice_checks all
    echo "checks: passed"
    exit 0
fi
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
# Shared code holds no name only one game has (R-GEN-001): tools/check_names.py and its own tests.
# It compares with the games' data, so it says so and passes where one of the three is missing.
(
    echo 1 > "$logs/game-names.rc"
    if { python3 -B -m unittest discover -s tools -p test_check_names.py \
        && python3 -B tools/check_names.py --data "alice=$alice" --data "ef2=$ef2" --data "ef1=$ef1"; } \
        > "$logs/game-names.log" 2>&1; then
        echo 0 > "$logs/game-names.rc"
    fi
) &
# This script finds its data folders, and the bundle tool a game's archives (A-GEN-009).
(
    echo 1 > "$logs/gate.rc"
    if { python3 -B -m unittest discover -s tools -p test_check.py \
        && python3 -B -m unittest discover -s tools -p test_build_bundle.py; } > "$logs/gate.log" 2>&1; then
        echo 0 > "$logs/gate.rc"
    fi
) &
names="unit-tests boundaries game-names gate"
if [ -n "$ef2" ]; then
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
if [ -n "$alice" ]; then
    start alice "^PASS" --data "$alice" --validate-all
    names="$names alice-checks"
    (
        echo 1 > "$logs/alice-checks.rc"
        if alice_checks quick > "$logs/alice-checks.log" 2>&1; then
            echo 0 > "$logs/alice-checks.rc"
        fi
    ) &
else
    echo "Alice data not found (ARENAVM_ALICE); Alice check skipped"
fi
if [ -n "$ef1" ]; then
    start ef1-maps "" --data "$ef1" --arena-check
    start ef1-scripts "^1918 of 1918 level scripts.*; 122 of 125 kinds of characters whole" --data "$ef1" --arena-level-script-check
    # Every map gives footing where it begins (docs/games/ef/README.md).
    start ef1-walk "^104 of 104 maps" --data "$ef1" --arena-walk-check
    start ef1-saves "" --data "$ef1" --arena-save-check
    # The campaign's levels follow one another to the last (R-EF-009).
    names="$names ef1-order"
    (
        echo 1 > "$logs/ef1-order.rc"
        if { python3 -B -m unittest discover -s tools -p test_ef_level_order.py \
            && python3 -B tools/ef_level_order.py "$ef1"; } > "$logs/ef1-order.log" 2>&1; then
            echo 0 > "$logs/ef1-order.rc"
        fi
    ) &
else
    echo "Elite Force data not found (ARENAVM_EF1); its checks skipped"
fi
wait
failed=0
for name in $names; do
    if [ "$(cat "$logs/$name.rc")" = 0 ]; then
        echo "ok $name: $(grep . "$logs/$name.log" | tail -1 | cut -c1-160)"
    else
        failed=1
        echo "FAILED $name, from $logs/$name.log:"
        # Alice's log is already cut to what failed, check by check.
        if [ "$name" = alice-checks ]; then cat "$logs/$name.log"; else tail -20 "$logs/$name.log"; fi
    fi
done
[ "$failed" = 0 ]
echo "checks: passed"
