"""Fail when a shared Rust file names a game's package (R-GEN-001). Read-only.

Shared means every Rust file of the crate outside src/games/. A game's package is any folder or
module of src/games/ but mod.rs. A file names one by a path into it (`games::alice`, also in a
`use` group), by a particular `GameId::` variant, or by a file path into it (`#[path]`,
`include_str!`); renaming or glob-importing `games` or `GameId` counts too, as it would hide the
rest. Comments and other text do not count.

The one exception is the entry point: src/main.rs may call `games::<game>::run(`.
"""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
ENTRY_POINT = "src/main.rs"
CRATE_DIRS = ("src", "tests", "examples", "benches")

LEXEME = re.compile(
    r"""(?P<line>//[^\n]*)
      |(?P<block>/\*)
      |(?P<raw>\b[bc]?r(?P<hashes>\#*)".*?"(?P=hashes))
      |(?P<string>(?:\b[bc])?"(?:\\.|[^"\\])*")
      |(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')""",
    re.S | re.X,
)
COMMENT_EDGE = re.compile(r"/\*|\*/")


def lex(source):
    """The source with comments and literals blanked (offsets kept), and its string literals."""
    code, strings, done = list(source), [], 0
    while True:
        match = LEXEME.search(source, done)
        if not match:
            return "".join(code), strings
        done = match.end()
        if match.lastgroup == "block":
            depth = 1
            while depth:
                edge = COMMENT_EDGE.search(source, done)
                if not edge:
                    done = len(source)
                    break
                depth += 1 if edge.group() == "/*" else -1
                done = edge.end()
        elif match.lastgroup in ("raw", "string"):
            strings.append((match.start(), match.group()))
        for i in range(match.start(), done):
            if code[i] != "\n":
                code[i] = " "


def group_items(code, start):
    """The top-level items of the `{…}` group opening at `start`, as (offset, text)."""
    depth, begin = 0, start + 1
    for i in range(start, len(code)):
        c = code[i]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        if depth == 0 or (depth == 1 and c == ","):
            item = code[begin:i]
            if item.strip():
                yield begin + len(item) - len(item.lstrip()), item.strip()
            begin = i + 1
            if depth == 0:
                return


def findings(source, games, path):
    """Each naming of a game in one shared file, as (line, what it names)."""
    code, strings = lex(source)
    names = "|".join(map(re.escape, games))
    found = []

    for match in re.finditer(rf"\bgames\s*::\s*(?:r#)?({names})\b", code):
        starts = re.compile(r"\s*::\s*run\s*\(").match(code, match.end())
        if not (path == ENTRY_POINT and starts):
            found.append((match.start(), f"games::{match.group(1)}"))

    for match in re.finditer(r"\b(games|GameId)\s*::\s*\{", code):
        owner = match.group(1)
        for offset, item in group_items(code, match.end() - 1):
            head = re.match(r"(?:r#)?(\w+|\*)", item)
            head = head.group(1) if head else ""
            if owner == "games" and (head in games or head == "*" or re.match(r"self\s+as\b", item)):
                found.append((offset, f"games::{item.split('::')[0].strip()}"))
            elif owner == "GameId" and (head == "*" or head[:1].isupper()):
                found.append((offset, f"GameId::{head}"))

    for pattern in (
        r"\bGameId\s*::\s*(?:[A-Z]\w*|\*)",
        r"\bgames\s*::\s*\*",
        r"\b(?:games|GameId)\s+as\s+\w+",
    ):
        for match in re.finditer(pattern, code):
            found.append((match.start(), " ".join(match.group().split())))

    for offset, text in strings:
        for match in re.finditer(rf"\bgames[/\\]+({names})(?=[/\\.\"])", text):
            found.append((offset, f"games/{match.group(1)}"))

    return [(code.count("\n", 0, offset) + 1, what) for offset, what in sorted(found)]


def packages(root):
    folder = root / "src" / "games"
    if not folder.is_dir():
        raise ValueError(f"No src/games/ under {root}")
    found = {p.name for p in folder.iterdir() if p.is_dir() and any(p.rglob("*.rs"))}
    found |= {p.stem for p in folder.glob("*.rs") if p.name != "mod.rs"}
    if not found:
        raise ValueError(f"No game package in {folder}")
    return tuple(sorted(found))


def scan(root):
    """Every shared file that names a game, with its namings."""
    games = packages(root)
    files = [root / "build.rs"]
    for folder in CRATE_DIRS:
        files.extend((root / folder).rglob("*.rs"))
    result = {}
    for file in sorted(files):
        name = file.relative_to(root).as_posix()
        if name.startswith("src/games/") or not file.is_file():
            continue
        found = findings(file.read_text(encoding="utf-8"), games, name)
        if found:
            result[name] = found
    return result


def check(found):
    """One message for each shared file that names a game."""
    return [f"{path} names a game. Shared code takes a game's differences from the active game."
            + "".join(f"\n    line {line}: {what}" for line, what in here)
            for path, here in sorted(found.items())]


def main():
    errors = check(scan(ROOT))
    if errors:
        print("Boundary check failed:\n" + "\n".join(errors))
        return 1
    print("Boundary check passed: no shared file names a game.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
