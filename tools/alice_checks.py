#!/usr/bin/env python3
"""Alice's own checks (R-GEN-003), run by `scripts/check.sh`.

    python3 tools/alice_checks.py <arenavm> <data> <logs> quick|all

`quick` is the everyday gate's set: headless, seconds each. `all` adds the slow headless checks and
the windowed ones, which play in windows that are never put on screen.

A word below is one check, named by the engine's flag without its `--`. `+` chains steps, run one
after another in one home so that a later step reads what an earlier one wrote; `,` separates a
step's further arguments. Every step must exit 0 within the time limit.
"""
import concurrent.futures
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

QUICK = """
animation-check animation-runtime-check ant-check blade-cards-check campaign-graph-check centipede1-check
centipede2-check character-check cheshire-check chess-check cinematic-check clock-check combat-check
console-check decorations-check dice-check duchess-check event-check facade-check facial-check
fidelity-check footing-check fortress-cinematic-check funhouse-check garden1-check garden1-world-check
grounds1-check grounds1-route-check grounds2-check hatter2-check heavy-check hedge1-check hedge2-check
hud-check ice-jacks-check imp-check items-check jlair1-check jlair2-check jlair2-route-check ladybug-check
ledge-check loadout-check mallet-jack-check movie-check npc-check npc-placement-check opening-dialogue-check
pandemonium-check pandemonium-route-check pandemonium-skip-route-check physics-check presentation-check
progression-check rchess1-check registry-check resident-check school-check swim-check tower1-check
traversal-check utemple-check utemple-route-check utemple-skip-route-check validate-all
village-cinematic-check village-machinery-check wchess1-check wchess2-check wchess2-route-check
wchess2-route-skip-check weapon-check weapon-input-check wforest-check wforest-return-check
wforest-return-route-check wforest-route-check wildlife-check wildlife-save-write+wildlife-save-read
""".split()

SLOW = """
audio-check beyond-check centipede1-route-check centipede1-skip-route-check fortress-route-check
hatter1-check hatter1-traversal-check hatter2-route-check hedge3-check jlair1-traversal-check keep-check
pool-check potears1-route-check potears1-skip-route-check potears2-check potears2-route-check
potears2-transport-check qlair-check rchess1-route-check route-difficulty-check school-return-check
school-route-check school2-check tower2-check village-route-check wchess1-route-check
wchess1-route-skip-check
""".split()

WINDOWED = """
ant-render-check ant-save-write+ant-save-read beyond-render-check blade-cards-render-check
campaign-route-check,--campaign-expect,frontier=pandemonium$first+campaign-save-chain-write+campaign-save-chain-read
centipede1-render-check centipede1-save-write+centipede1-save-read centipede2-render-check
centipede2-save-write+centipede2-save-read cheshire-render-check clock-render-check
clock-save-write+clock-save-read death-retry-check decorations-render-check dice-render-check
dice-watch-render-check facade-render-check fidelity-corpus-check fidelity-render-check
fortress-cinematic-render-check funhouse-render-check garden1-cast-check garden1-render-check
garden2-route-check garden4-render-check grounds1-render-check grounds2-render-check hatter1-render-check
hatter2-render-check heavy-render-check hedge2-render-check hedge3-render-check hedge3-route-check
ice-jacks-render-check imp-render-check imp-save-write+imp-save-read jlair1-render-check jlair2-render-check
keep-render-check ladybug-render-check ledge-render-check level-swap-check magma-render-check
mallet-jack-render-check opening-audit-check pandemonium-machinery-render-check pandemonium-render-check
pool-render-check potears1-render-check+potears1-save-write+potears1-save-read potears2-render-check
potears2-route-native-check progression-render-check qlair-render-check qlair-save-write+qlair-save-read
rchess1-render-check render-check render-fx-check save-legacy-check save-preview-check school-render-check
school-return-render-check school2-render-check snark-render-check snark-save-write+snark-save-read
swim-render-check targeting-render-check tower1-actors-check tower1-render-check tower2-cast-check
tower2-render-check tower2-route-check tower3-render-check utemple-render-check
village-cinematic-render-check village-gesture-render-check village-machinery-render-check
water-render-check wchess1-render-check wchess2-render-check wforest-render-check
wforest-return-render-check wildlife-render-check
""".split()

# Checks that already fail; docs/games/alice/VALIDATION.md holds each one's message. They are not run,
# and are counted on every run so that the gap stays in sight.
KNOWN_FAILING = """
beyond-route-check billboard-check burrow-render-check burrow-save-read burrow-save-write camera-check
campaign-legs-check centipede2-route-check chess-render-check chess-save-read chess-save-write
facade-route-check facade-route-native-check facade-skip-route-check fortress-render-check friendly-check
funhouse-route-check funhouse-skip-route-check funhouse-traversal-probe garden1-path-check
garden1-route-check garden1-skip-route-check garden2-check garden2-render-check garden3-check
garden3-render-check garden3-route-check garden3-skip-route-check garden4-check garden4-route-check
garden4-skip-route-check grounds2-route-check grounds2-save-check gym-check hatter1-route-native-check
hedge1-render-check hedge1-route-check hedge1-save-read hedge1-save-write hedge2-route-check
jlair1-route-check keep-route-check keep-skip-route-check loot-render-check magma-save-read
npc-placement-render-check potears2-store-read-check potears2-store-write-check qlair-route-check
qlair-second-route-check qlair-skip-route-check resident-render-check resident-save-read resident-save-write
save-check-read save-check-write school-return-chain-check school-secret-check school2-route-check
sky-performance-check story-check tower1-probe tower1-route-check tower1-skip-route-check tower3-check
tower3-route-check tower3-skip-route-check visibility-check wchess1-floor-survey wchess2-floor-survey
world-check
""".split()

WORKERS = 4
LIMIT = 900


def checks(which):
    words = QUICK + (SLOW + WINDOWED if which == "all" else [])
    return [word.split("+") for word in words]


def run(binary, data, logs, steps):
    """Runs one check; returns its name and, when it failed, why."""
    name = steps[0].split(",")[0]
    home, log = logs / f"home-{name}", logs / f"{name}.log"
    shutil.rmtree(home, ignore_errors=True)
    home.mkdir()
    env = {k: v for k, v in os.environ.items() if not k.startswith(("ARENAVM_", "LOOKING_GLASS_"))}
    env.update(ARENAVM_HOME=str(home), ARENAVM_BACKGROUND="1")
    with open(log, "w") as out:
        for step in steps:
            flag, *more = step.split(",")
            flag = f"--{flag}"
            out.write(f"== {flag}\n")
            out.flush()
            try:
                code = subprocess.run([binary, "--data", data, "--no-audio", flag, *more], cwd=home, env=env,
                                      stdout=out, stderr=subprocess.STDOUT, timeout=LIMIT).returncode
            except subprocess.TimeoutExpired:
                return name, f"{flag} ran longer than {LIMIT} s, from {log}"
            if code:
                return name, f"{flag} exited {code}, from {log}"
    return name, None


def main(args):
    if len(args) != 4 or args[3] not in ("quick", "all"):
        raise SystemExit(__doc__)
    binary, data = (str(Path(a).resolve()) for a in args[:2])
    logs = Path(args[2]).resolve()
    logs.mkdir(parents=True, exist_ok=True)
    todo = checks(args[3])
    began = time.time()
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = list(pool.map(lambda steps: run(binary, data, logs, steps), todo))
    failed = 0
    for name, why in results:
        if why:
            failed += 1
            tail = (logs / f"{name}.log").read_text(errors="replace").splitlines()[-20:]
            print(f"FAILED alice {name}: {why}:", *tail, sep="\n")
    summary = f"{len(results) - failed} of {len(results)} Alice checks passed in {time.time() - began:.0f} s"
    if KNOWN_FAILING:
        print(f"not run, known to fail (docs/games/alice/VALIDATION.md): {' '.join(KNOWN_FAILING)}")
        summary += f"; {len(KNOWN_FAILING)} known to fail, not run"
    if args[3] == "quick":
        # Kept short: the gate shows 160 characters of its last line.
        summary += "; all: sh scripts/check.sh alice"
    print(summary)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
