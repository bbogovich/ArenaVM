#!/usr/bin/env python3
"""Shared code holds no name that only one game has (R-GEN-001 C1, C2).

A text constant in shared code (src/ and build.rs outside src/games/, without test code) is a find
when its names occur in one game's data and in no other's. What counts as a name depends on how
much the text says:

- a path, or a file name with a game file's extension, against the files and folders of the data;
- a word with a "_" or digits (five characters or more), against file, animation, map
  entity and entity class names; ending in "_", as the start of one;
- a plain word (four letters or more) that is the whole constant, only against the things a game
  defines: maps, models, menus and weapon folders. Animations and sounds are named with ordinary
  words ("main", "start", "float"), which would hide the finds among them.

Every game's data is needed to say a name belongs to one of them only, so with a folder missing the
comparison is skipped, and says so. The lists below are checked either way.
"""
import argparse
from pathlib import Path
import re
import struct
import sys
import zipfile

from check_boundaries import ROOT, lex

SUPPORTED = ("alice", "ef2", "ef1")

# File -> text (lower case) -> why this shared code may hold a name only one game's data has.
ALLOWED = {
    "build.rs": {"/stack": "a linker option, not a path"},
    "src/arena/actors/rig.rs": {"emitter": "a keyword of the model file format"},
    "src/arena/crash.rs": {"main": "Rust's name for the main thread"},
    "src/arena/script/arsenal.rs": {"bullet": "a value of a weapon file's firetype key"},
    "src/arena/script/mod.rs": {"main": "the script function a map's scripts start at"},
    "src/arena/script/weather.rs": {"emitter": "a keyword of the emitter script"},
    "src/arena/script/world.rs": {"null": "the script language's word for nothing"},
    "src/arena/ui.rs": {"null": "the menu language's word for nothing"},
    "src/arena/viewer/menus.rs": {"main": "the menu every such viewer asks for first", "quit": "a menu command word"},
}

# Elite Force II's finds, which issue 35 moves. Listed on every run, and no new one is let in.
OPEN = {
    "src/arena/actors/nav.rs": ["info_helpernode"],
    "src/arena/extract.rs": ["code/", "loc/", "loc/eng/"],
    "src/arena/script/acting.rs": ["func_spawnoutofsight", "cins/"],
    "src/arena/script/arsenal.rs": ["fire_noammo", "alternatefire_noammo", "charge_idle", "fire_broken", "alternatefire_broken", "fire-mode1-1", "reload_normal"],
    "src/arena/script/brain.rs": ["global/behaviorpackages.txt", "alcove_deactivate", "alcove_idle", "alcove_activate"],
    "src/arena/script/fx.rs": ["global/lensflare1.txt", "fire-mode1-1"],
    "src/arena/script/mod.rs": ["global/viewmodes.txt"],
    "src/arena/script/objectives.rs": ["global/objectiveslist.txt"],
    "src/arena/script/world.rs": ["branchdialog", "func_explodeobject", "func_explodingwall", "trigger_pushany", "trigger_volume_callvolume", "trigger_useonce", "trigger_secret", "trigger_use", "func_spawnoutofsight", "trigger_ladder", "puzzle_object", "emptyhud", "trigger_entryandexit"],
    "src/arena/ui.rs": ["sysimg/fonts/", "loc/eng/ui/", "branchdialog"],
    "src/arena/viewer/events.rs": ["branchdialog"],
    "src/arena/viewer/hud.rs": ["zoomhud", "bosshud", "trigger_secret"],
    "src/arena/viewer/input.rs": ["pausehud", "levelexit"],
    "src/arena/viewer/startup.rs": ["healthhud"],
    "src/assets.rs": ["loc/eng/"],
}

EXTENSIONS = "tik|tga|jpg|wav|mp3|scr|txt|urc|shader|bsp|spr|ska|skb|tan|cfg|st|map|ftx|md3"
CANDIDATE = re.compile(r"[a-z0-9_./\-]+")
FILE_NAME = re.compile(rf".+\.(?:{EXTENSIONS})$")
ALIAS = re.compile(r"^[ \t]*([a-z_][\w\-]*)[ \t]+\S+\.(?:ska|tan|skc)\b", re.M)
ENTITY_NAME = re.compile(r'"(?:targetname|classname)"\s+"([^"]+)"')
WEAPON = re.compile(r"(?:^|/)(?:models|sound)/weapons?/([^/]+)/")
THING = re.compile(r"(?:^|/)[^/]+\.(?:bsp|tik|urc)$")


def entity_text(data):
    """The entity list of a map: the lump its header points to that opens one."""
    for at in range(4, min(len(data), 400) - 8, 4):
        offset, length = struct.unpack_from("<II", data, at)
        if 0 < length and offset + length <= len(data) and data[offset:offset + 1] == b"{":
            text = data[offset:offset + length]
            if b'"classname"' in text:
                return text.decode("latin-1").lower()
    return ""


class Index:
    """The names one game's data defines."""

    def __init__(self):
        self.paths, self.dirs, self.names, self.things = set(), set(), set(), set()

    @classmethod
    def read(cls, folder):
        index, archives = cls(), 0
        for archive in sorted(Path(folder).rglob("*")):
            if archive.suffix.lower() != ".pk3":
                continue
            archives += 1
            with zipfile.ZipFile(archive) as pk3:
                for info in pk3.infolist():
                    index.add(pk3, info)
        if not archives:
            raise OSError(f"no game data (.pk3) under {folder}")
        index.suffixes = {p[m.end():] for p in index.paths | index.dirs for m in re.finditer("/", p)}
        return index

    def add(self, pk3, info):
        path = info.filename.lower().replace("\\", "/")
        parts = path.rstrip("/").split("/")
        self.dirs.update("/".join(parts[:n]) + "/" for n in range(1, len(parts)))
        if path.endswith("/"):
            return
        self.paths.add(path)
        name = parts[-1]
        stem = name.rsplit(".", 1)[0]
        self.names.update((name, stem))
        if THING.search(path):
            self.things.add(stem)
        if weapon := WEAPON.search(path):
            self.things.add(weapon[1])
            self.names.add(weapon[1])
        if name.endswith(".tik"):
            found = ALIAS.findall(pk3.read(info).decode("latin-1").lower())
            self.names.update(found)
        elif name.endswith(".bsp"):
            self.names.update(ENTITY_NAME.findall(entity_text(pk3.read(info))))

    def has(self, token, whole):
        """Whether the data defines the name `token`; `whole`: it is the entire constant."""
        if "/" in token or FILE_NAME.match(token):
            path = token.removeprefix("./").lstrip("/")
            found = self.dirs if path.endswith("/") else self.paths
            return path in found or path in self.suffixes or ("/" not in path and path in self.names)
        if token.endswith("_"):
            return len(token) >= 4 and any(n.startswith(token) for n in self.names)
        if re.fullmatch("[a-z]+", token):
            return whole and len(token) >= 4 and token in self.things
        return len(token) >= 5 and any(c.isalpha() for c in token) and token in self.names


def tokens(text):
    """The names a text may hold: (token, whether it is the whole text). Lower case."""
    low = text.lower()
    for part in re.split(r"\{[^{}\s]*\}", low.replace("\\\\", "/")):
        for token in CANDIDATE.findall(part):
            token = token.rstrip(".")
            if token and token != "/":
                yield token, token == low


def item_end(code, at):
    """Where the item that starts at `at` ends: past its body, or its `;` or `,`."""
    depth = body = 0
    for match in re.finditer(r"[()\[\]{}<>;,]|->|=>", code[at:]):
        mark = match[0]
        if body:
            # Inside the body only braces count: "<" there may be a comparison.
            body += (mark == "{") - (mark == "}")
            if not body:
                return at + match.end()
        elif mark == "{" and depth == 0:
            body = 1
        elif mark in "([{<":
            depth += 1
        elif mark in ")]}>":
            depth -= 1
            if depth < 0:
                return at + match.start()
        elif mark in ";," and depth == 0:
            return at + match.end()
    return len(code)


TEST_ATTRIBUTE = re.compile(r"#\s*\[\s*cfg\s*\(\s*(?:test\b|all\s*\(\s*test\b)[^\]]*\]")


def shared_text(root):
    """(file, line, text) of every text constant of shared code outside tests."""
    root = Path(root)
    files = [root / "build.rs"] if (root / "build.rs").exists() else []
    files += sorted((root / "src").rglob("*.rs"))
    sources, test_only = {}, set()
    for path in files:
        if path.relative_to(root).parts[:2] == ("src", "games"):
            continue
        source = path.read_text()
        code, literals = lex(source)
        blanked = []
        for attribute in TEST_ATTRIBUTE.finditer(code):
            end = item_end(code, attribute.end())
            blanked.append((attribute.start(), end))
            if module := re.search(r"\bmod\s+(\w+)\s*;", code[attribute.end():end]):
                folder = path.parent if path.stem in ("mod", "lib", "main") else path.with_suffix("")
                test_only.update((folder / f"{module[1]}.rs", folder / module[1] / "mod.rs"))
        sources[path] = source, [(at, text) for at, text in literals
                                 if not any(start <= at < end for start, end in blanked)]
    for path, (source, literals) in sources.items():
        if path in test_only:
            continue
        for at, literal in literals:
            opening = literal.find('"')
            if opening >= 0:
                text = literal[opening + 1:literal.rfind('"')]
                yield path.relative_to(root).as_posix(), source.count("\n", 0, at) + 1, text


def occurrences(root):
    """(file, token) -> (first line, whether it is a whole constant there)."""
    found = {}
    for path, line, text in shared_text(root):
        for token, whole in tokens(text):
            first, was_whole = found.get((path, token), (line, False))
            found[path, token] = first, was_whole or whole
    return found


def main(argv=None, allowed=ALLOWED, opened=OPEN):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("root", nargs="?", default=ROOT)
    parser.add_argument("--data", action="append", default=[], metavar="GAME=FOLDER")
    args = parser.parse_args(argv)
    folders = dict(item.split("=", 1) for item in args.data)
    found = occurrences(args.root)

    failures = 0
    listed = [(path, text) for lists in (allowed, opened) for path, here in lists.items() for text in here]
    for path, text in listed:
        if (path, text) not in found:
            failures += 1
            print(f"{path}: the listed text {text!r} is no longer there; remove it from tools/check_names.py")

    missing = [game for game in SUPPORTED if not folders.get(game)]
    if missing:
        print(f"names: comparison skipped, no data for {', '.join(missing)}")
        return 1 if failures else 0
    try:
        indexes = {game: Index.read(folders[game]) for game in SUPPORTED}
    except (OSError, zipfile.BadZipFile) as error:
        print(f"names: {error}")
        return 1

    still_open = []
    for (path, token), (line, whole) in sorted(found.items(), key=lambda item: (item[0][0], item[1][0])):
        games = [game for game, index in indexes.items() if index.has(token, whole)]
        if len(games) != 1 or token in allowed.get(path, {}):
            continue
        if token in opened.get(path, ()):
            still_open.append(f"  {path}:{line} {token} ({games[0]})")
            continue
        failures += 1
        print(f"{path}:{line}: {token!r} is a name only {games[0]} has; "
              f"move it to src/games/{games[0]}/ (R-GEN-001)")
    if still_open:
        print("names: open for issue 35:", *still_open, sep="\n")
    if failures:
        print(f"names: {failures} failure(s)")
        return 1
    print(f"names: no other name of one game in shared code ({len(still_open)} open)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
