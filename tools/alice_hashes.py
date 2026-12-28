#!/usr/bin/env python3
"""Alice's level hashes, before and after a change (R-GEN-003).

`--registry-check` builds every campaign visit and prints one `HASH` line for each. Its own baseline
option skips the visits a level controller serves, so this keeps and compares all of them.

    python3 tools/alice_hashes.py record  <arenavm> <data> <file>    before the change
    python3 tools/alice_hashes.py compare <arenavm> <data> <file>    after it

The file comes from game data: keep it outside git. The engine runs in a temporary home of its own.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def capture(binary, data):
    with tempfile.TemporaryDirectory() as home:
        env = {k: v for k, v in os.environ.items() if not k.startswith(("ARENAVM_", "LOOKING_GLASS_"))}
        env.update(ARENAVM_HOME=home, ARENAVM_BACKGROUND="1")
        done = subprocess.run(
            [str(Path(binary).resolve()), "--data", str(Path(data).resolve()), "--no-audio", "--registry-check"],
            cwd=home, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=600)
    if done.returncode:
        raise SystemExit(f"--registry-check failed:\n{done.stdout[-2000:]}")
    lines = [line for line in done.stdout.splitlines() if line.startswith("HASH ")]
    if not lines:
        raise SystemExit("--registry-check printed no HASH line")
    return lines


def by_visit(lines):
    return {line.split()[1]: line for line in lines}


def differences(before, after):
    old, new = by_visit(before), by_visit(after)
    found = [f"{visit}: gone" for visit in old if visit not in new]
    found += [f"{visit}: new" for visit in new if visit not in old]
    found += [f"{visit}: changed\n    was {old[visit]}\n    is  {new[visit]}"
              for visit in old if visit in new and old[visit] != new[visit]]
    return found


def main(args):
    if len(args) != 4 or args[0] not in ("record", "compare"):
        raise SystemExit(__doc__)
    action, binary, data, file = args
    file = Path(file)
    if action == "record":
        lines = capture(binary, data)
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("\n".join(lines) + "\n")
        print(f"recorded {len(lines)} visit hashes in {file}")
        return 0
    before = file.read_text().splitlines()
    after = capture(binary, data)
    found = differences(before, after)
    for difference in found:
        print(difference)
    if found:
        print(f"FAILED {len(found)} of {len(before)} visit hashes differ from {file}")
        return 1
    print(f"PASS all {len(after)} visit hashes are as in {file}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
