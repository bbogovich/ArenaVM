# Getting started

How to build ArenaVM and run Elite Force II or Alice for the first time. The full toolchain is in
[development environment](build/setup.md); making an app is in [packaging](build/packaging.md).

## Folder layout

The engine repository sits inside a project folder that also holds the game data and the built
apps. Game data and apps are outside the repository on purpose, so they cannot be committed.

| Folder | What it holds |
|---|---|
| `ArenaVM/engine` | The engine repository, branch `arenavm` |
| `ArenaVM/engine-docs` | This site, branch `docs` (a worktree of the same repository) |
| `ArenaVM/games/Elite Force 2` | The player's EF2 discs, copied as they are (`Disk 1/Setup/Data/base/*.pk3`, `Disk 2/...`) |
| `ArenaVM/games/Alice1` | The player's Alice data (`bin/base/*.pk3`) |
| `ArenaVM/games/EliteForce` | The player's first Elite Force (`gog/BaseEF`) |
| `ArenaVM/dist` | Apps made by `tools/build_bundle.py` |
| `ArenaVM/docs` | Plan documents |

## Build

```sh
cd ArenaVM/engine
cargo build --release
```

The binary is `target/release/arenavm`. The minimum Rust version is 1.86 (`rust-version` in
`Cargo.toml`). On macOS the build also compiles the Objective-C shim (`macos/shim/lg_platform.m`)
with `xcrun clang`, so the Xcode Command Line Tools are needed.

## Run Elite Force II

```sh
target/release/arenavm --data "../games/Elite Force 2"
```

`--data` can point at the folder the discs were copied into: every folder named `base` that holds
`.pk3` files is found, up to five levels down (`discovered_packs` in `src/assets.rs`). The first
map's header decides the game ([game profiles](architecture/game-profiles.md)). The game opens on
its own main menu.

| Option | Effect |
|---|---|
| `--map <name>` | Go straight to a map, skipping the menu |
| `--list` | Print the map names and stop |
| `--fly` | Start in free flight |
| `--view-from "x y z yaw pitch"` | Start flying at a place, angles in degrees |
| `--no-audio` | No sound |
| `--frames <n>` | Stop after `n` frames (also turns audio off) |
| `--capture <file>` | Write a screenshot (used with `--frames`) |

The default keys are listed in `ARENAVM.md` and on the [bindings](features/bindings.md) page.
**F1** turns developer mode on, **V** toggles flying.

If `--data` is left out, the path in `private/data-path.txt` (relative to the working directory)
is used. If neither gives readable archives, the run falls through to the Alice code.

## Run Alice

```sh
target/release/arenavm --data ../games/Alice1/bin/base
```

With Alice data, `arena::command` hands back and Looking Glass's own option parser and game loop
run, as they did before the fork (see [inherited Alice code](architecture/alice.md)). Alice's
default map is `skool1`.

## Check it works

```sh
cargo test --release
target/release/arenavm --data "../games/Elite Force 2" --arena-check
ARENAVM_EF2="$PWD/../games/Elite Force 2" ARENAVM_ALICE="$PWD/../games/Alice1/bin/base" \
  ARENAVM_EF1="$PWD/../games/EliteForce/gog/BaseEF" scripts/check.sh
```

`--arena-check` loads every map with no window and ends with a count of maps and failures.
To try the game without a window coming up, set `ARENAVM_BACKGROUND=1` and add `--no-audio`
([testing](testing.md#running-the-game-without-its-window)). `scripts/check.sh` is the gate: every check that
must pass. Every check is described on the [testing](testing.md) page.

## Where ArenaVM keeps its files

| What | Where |
|---|---|
| Saves | `~/Library/Application Support/ArenaVM/saves/<game>/<name>.json` |
| Settings changed in the menus | `~/Library/Application Support/ArenaVM/<game>/settings.cfg` |
| Key bindings | `~/Library/Application Support/ArenaVM/<game>/bindings.cfg` |
| Debug dumps (F8) | `~/Library/Application Support/ArenaVM/<game>/dumps/<map>-<time>.txt` |
| Map exports (F6) | `~/Documents/ArenaVM Exports/<game>/` |

`<game>` is the profile's slug, `ef2` or `alice`. Setting `ARENAVM_HOME` moves the first four
(`savestate::home` in `src/arena/script/savestate.rs`). It also makes that folder the working
folder, so with it set give `--data` as a full path: a relative one is looked for under
`ARENAVM_HOME` and not found.
