#!/usr/bin/env python3
"""The order of the first Elite Force's campaign, followed from exit to exit in the data (R-EF-009.TC-1).

    python3 tools/ef_level_order.py <Elite Force's BaseEF>

It starts at New Game's level. A level's exit names the next one; exits to maps whose name begins with an
underscore are side visits (the brig, the holodeck's programs) that a player comes back from. It fails when
a level has no exit before the last one, two different ones, or one to a map that isn't in the data.
"""
import re
import struct
import sys
import zipfile
from pathlib import Path

FIRST, LAST = "borg1", "voy20"
# An exit the data itself leaves broken: it names a map there is none of, beside the level's real one.
BROKEN = {("voy4", "brig")}


def exits(bsp):
    """The maps a level's exits name, in the order of its entities."""
    offset, length = struct.unpack_from("<ii", bsp, 8)
    text = bsp[offset : offset + length].decode("latin-1")
    found = []
    for entity in re.findall(r"\{[^{}]*\}", text):
        keys = {k.lower(): v for k, v in re.findall(r'"([^"]*)"\s+"([^"]*)"', entity)}
        if keys.get("classname") == "target_level_change" and keys.get("mapname"):
            found.append(keys["mapname"].lower())
    return found


def follow(levels, first=FIRST, last=LAST, broken=BROKEN):
    """The levels from `first` to `last`, by a dictionary of each level's exits. ValueError where it stops."""
    order = [first]
    while order[-1] != last:
        here = order[-1]
        ways = {to for to in levels[here] if not to.startswith("_") and (here, to) not in broken}
        if len(ways) != 1:
            raise ValueError(f"{here}: exits to {sorted(ways) or 'nowhere'}, not to one level")
        to = ways.pop()
        if to not in levels:
            raise ValueError(f"{here}: its exit names {to}, which isn't in the data")
        if to in order:
            raise ValueError(f"{here}: its exit goes back to {to}")
        order.append(to)
    return order


def read(folder):
    """Every map's exits. A later pack's map replaces an earlier one's."""
    levels = {}
    for pack in sorted(Path(folder).glob("*.pk3"), key=lambda p: p.name.lower()):
        with zipfile.ZipFile(pack) as archive:
            for name in archive.namelist():
                if found := re.fullmatch(r"maps/([^/]+)\.bsp", name.lower()):
                    levels[found[1]] = exits(archive.read(name))
    return levels


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        order = follow(read(sys.argv[1]))
    except (KeyError, ValueError) as error:
        sys.exit(f"The order of the levels breaks: {error}")
    print(" ".join(order))
    print(f"{len(order)} levels, {order[0]} to {order[-1]}")
