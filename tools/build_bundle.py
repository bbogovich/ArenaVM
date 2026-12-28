#!/usr/bin/env python3
"""Package the engine and one game into a macOS app for your own use.

    python3 tools/build_bundle.py --game ef2 --data "../games/Elite Force 2"
    python3 tools/build_bundle.py --game alice --data ../../LookingGlass-Mac/Alice1
    python3 tools/build_bundle.py --game ef --data ../games/EliteForce/gog/BaseEF
    python3 tools/build_bundle.py --game ef2 --no-data

--data is the folder you copied your discs (or install) into. Every `base` folder inside it
(`BaseEF` for Elite Force, `ef`) is built into the app. The result is ArenaVM/dist/ArenaVM-<game>-<version>.app. It contains
your copy of the game, so it is for local use only: never share or upload it. ArenaVM/dist is
outside the engine's repository for that reason.

With --no-data the app has no game inside, is safe to share, and opens the set-up window
(macos/SetupHelper) when it first opens. Standard library only; needs Rust and the Xcode
Command Line Tools.
"""
import argparse
import os
import plistlib
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT.parent / "dist"
TARGET = "aarch64-apple-darwin"
MIN_MACOS = "26.0"
GAMES = {"ef2", "ef", "alice", "q3"}
HELPER_PACKAGE = ROOT / "macos/SetupHelper"
HELPER_EXECUTABLE = "ArenaVMSetup"
BUNDLE_ID = "io.github.bbogovich.arenavm"
BASE_FOLDERS = {"base", "baseef"}
NOTICE = """This copy of ArenaVM contains game files from {game} supplied by its owner.
It was built for that owner's personal use on their own computer.
Do not share, upload or redistribute this app. The game's content belongs to its rights holders.
The ArenaVM engine itself is open source under the MIT licence; see THIRD_PARTY_NOTICES.txt.
"""


def fail(message):
    sys.exit(f"build_bundle: {message}")


def run(*command, **options):
    subprocess.run([str(part) for part in command], check=True, **options)


def version():
    for line in (ROOT / "Cargo.toml").read_text().splitlines():
        if line.startswith("version"):
            return line.split('"')[1]
    fail("no version in Cargo.toml")


def find_cargo():
    extra = [Path.home() / ".cargo/bin", Path("/opt/homebrew/opt/rustup/bin")]
    extra += sorted((Path.home() / ".rustup/toolchains").glob("*/bin"))
    path = os.pathsep.join([os.environ.get("PATH", "")] + [str(p) for p in extra])
    cargo = shutil.which("cargo", path=path)
    if not cargo:
        fail("Rust was not found. Install it from https://rustup.rs, then run this again.")
    return cargo, path


def base_folders(source):
    """Every folder with a game's base name that holds archives, in a stable order."""
    found = [source] if any(source.glob("*.pk3")) else []
    if not found:
        for folder, _, files in os.walk(source):
            if Path(folder).name.lower() in BASE_FOLDERS and any(f.lower().endswith(".pk3") for f in files):
                found.append(Path(folder))
    return sorted(found)


def copy_game(source, data):
    """Clone the game into the app. On APFS clones cost almost no disk, however many versions."""
    bases = base_folders(source)
    if not bases:
        fail(f"no game archives (.pk3) were found under {source}")
    target = data / "base"
    target.mkdir(parents=True)
    count = 0
    for base in bases:
        print(f"  from {base}")
        for item in sorted(base.rglob("*")):
            relative = item.relative_to(base)
            if item.is_dir() or item.name.startswith("."):
                continue
            if relative.parts[0].lower() in ("savegame", "saves"):
                continue
            out = target / relative
            out.parent.mkdir(parents=True, exist_ok=True)
            if out.exists():
                fail(f"two discs both contain {relative}")
            run("cp", "-c", item, out)
            count += 1
    print(f"  {count} files")


def build_helper(build):
    """The set-up window's program, built unless an earlier build is to be reused."""
    if build:
        print("Building the set-up window...")
        run("xcrun", "swift", "build", "-c", "release", "--package-path", HELPER_PACKAGE)
    built = HELPER_PACKAGE / ".build/release" / HELPER_EXECUTABLE
    if not built.is_file():
        fail("the set-up window is not built; run again without --skip-build")
    return built


def add_helper(contents, executable, number):
    """An app with no game inside carries the window that asks for one."""
    app = contents / "Helpers" / "ArenaVM Setup.app"
    (app / "Contents/MacOS").mkdir(parents=True)
    shutil.copy2(executable, app / "Contents/MacOS" / HELPER_EXECUTABLE)
    with open(app / "Contents/Info.plist", "wb") as file:
        plistlib.dump({
            "CFBundleDevelopmentRegion": "en",
            "CFBundleExecutable": HELPER_EXECUTABLE,
            "CFBundleIdentifier": f"{BUNDLE_ID}.setup",
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleName": "ArenaVM Setup",
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": number,
            "CFBundleVersion": number,
            "LSMinimumSystemVersion": MIN_MACOS,
            "NSHighResolutionCapable": True,
        }, file)
    return app


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--game", required=True, choices=sorted(GAMES))
    parser.add_argument("--data", type=Path, help="folder holding the raw disc contents")
    parser.add_argument("--no-data", action="store_true", help="no game inside; ask on first launch")
    parser.add_argument("--skip-build", action="store_true", help="reuse the last release build")
    parser.add_argument("--engine", type=Path, help="use this engine and build none")
    parser.add_argument("--helper", type=Path, help="use this set-up window program and build none")
    parser.add_argument("--out", type=Path, default=DIST, help="folder to put the app in (default: ArenaVM/dist)")
    args = parser.parse_args()
    if bool(args.data) == args.no_data:
        fail("give exactly one of --data or --no-data")
    if args.data and not args.data.is_dir():
        fail(f"{args.data} is not a folder")

    if not (args.skip_build or args.engine):
        cargo, path = find_cargo()
        env = {**os.environ, "PATH": path, "MACOSX_DEPLOYMENT_TARGET": MIN_MACOS}
        print("Building the engine...")
        run(cargo, "build", "--release", "--target", TARGET, cwd=ROOT, env=env)
    built = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    engine = args.engine or ROOT / built / TARGET / "release" / "arenavm"

    number = version()
    app = args.out / f"ArenaVM-{args.game}-{number}.app"
    if args.no_data:
        app = args.out / f"ArenaVM-{args.game}-{number}-nodata.app"
    helper = None
    if args.no_data:
        helper = args.helper or build_helper(not (args.skip_build or args.engine))
    args.out.mkdir(parents=True, exist_ok=True)
    shutil.rmtree(app, ignore_errors=True)
    contents = app / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    resources = contents / "Resources"
    resources.mkdir()
    shutil.copy2(engine, contents / "MacOS" / "arenavm")
    (resources / "game-id.txt").write_text(args.game + "\n")
    if args.data:
        print(f"Copying game data from {args.data}")
        copy_game(args.data.resolve(), resources / "game-data")
        (resources / "LOCAL-USE-ONLY.txt").write_text(NOTICE.format(game=args.game))
    shutil.copy2(ROOT / "tools/blender/arenavm_tools.py", resources / "arenavm_tools.py")
    for notice in ("LICENSE-MIT", "THIRD_PARTY_NOTICES.txt"):
        if (ROOT / notice).is_file():
            shutil.copy2(ROOT / notice, resources / notice)
    with open(contents / "Info.plist", "wb") as file:
        plistlib.dump({
            "CFBundleDevelopmentRegion": "en",
            "CFBundleExecutable": "arenavm",
            "CFBundleIdentifier": f"{BUNDLE_ID}.{args.game}",
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleName": f"ArenaVM {args.game}",
            "CFBundleDisplayName": f"ArenaVM {args.game} {number}",
            "CFBundlePackageType": "APPL",
            "CFBundleShortVersionString": number,
            "CFBundleVersion": number,
            "LSApplicationCategoryType": "public.app-category.games",
            "LSArchitecturePriority": ["arm64"],
            "LSMinimumSystemVersion": MIN_MACOS,
            "NSHighResolutionCapable": True,
            "GCSupportsControllerUserInteraction": True,
        }, file)
    nested = [add_helper(contents, helper, number)] if helper else []
    print("Signing (ad hoc)...")
    run("xattr", "-cr", app)
    for path in (*nested, app):
        run("codesign", "--force", "--sign", "-", path)
    run("codesign", "--verify", "--deep", "--strict", app)
    print(f"Built {app}")


if __name__ == "__main__":
    main()
