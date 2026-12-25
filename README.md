# ArenaVM

An open-source engine, written in Rust, for several games of the Quake III Arena family. It runs on game files you
supply from your own copy.

> ## Built on Looking Glass
>
> **ArenaVM is a fork of [Looking Glass](https://github.com/looking-glass-project/LookingGlass), the original engine this
> project is built on.** Looking Glass is the Looking Glass contributors' re-creation of the engine for *American McGee's
> Alice*. The renderer, file formats and tools ArenaVM started from are theirs, and so is all of the Alice gameplay.
> Their commits are kept in this repository's history, their README is in
> [docs/looking-glass/README.md](docs/looking-glass/README.md), and their MIT licence and copyright notice apply unchanged.
>
> ArenaVM adds support for more games and a macOS version. It is a separate project: please report ArenaVM's problems
> here, not to Looking Glass.

## Games

| Game | Status |
|---|---|
| Star Trek: Elite Force II (2003) | The main work here. Each single-player mission has been played to its exit in the real game loop by recorded test routes, many with a player who can't die. The campaign hasn't been played in one go yet, and there is no multiplayer. [Known issues](docs/games/ef2/KNOWN_ISSUES.md) |
| American McGee's Alice (2000) | Runs on the game code from Looking Glass. [Documents](docs/games/alice/README.md) |
| Star Trek: Voyager – Elite Force (2000) | All 104 maps load and draw. Not playable yet. [Notes](docs/games/ef/README.md) |

This is experimental. It is developed and tested on macOS; the Windows version of ArenaVM is untested.

## Build and run

You need Rust and your own copy of a game.

    cargo build --release
    target/release/arenavm --data <your game folder>

[ARENAVM.md](ARENAVM.md) covers building an app, the controls, extracting maps and models for Blender or Godot, and testing.
[docs/games](docs/games/README.md) has the notes on each game.

## No game content

This repository contains no game archives, executables or extracted assets, and none may be added. The Alice footage
inherited from Looking Glass in `docs/media/` shows EA's content and is not covered by the MIT licence. The games, their
names and their content belong to their respective owners. ArenaVM is unofficial, and is not affiliated with or endorsed
by any of them. See Looking Glass's [rights notice](LEGAL.md), whose terms this project follows for every game.

## Licence

The engine is under the [MIT licence](LICENSE-MIT), as Looking Glass is. Third-party components keep their own licences:
[THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
