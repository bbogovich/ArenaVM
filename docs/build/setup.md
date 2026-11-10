# Development environment

What a machine needs to build, test and document ArenaVM.

## Toolchain

| Tool | Version | Why |
|---|---|---|
| macOS on Apple silicon | 26.0 or later for apps (`MIN_MACOS` in `tools/build_bundle.py`) | First supported platform. `build.rs` refuses any macOS architecture but `aarch64`. |
| Rust (rustup) | 1.86 or later (`rust-version` in `Cargo.toml`) | The engine. `scripts/check.sh` adds `/opt/homebrew/opt/rustup/bin` to `PATH`. |
| Xcode Command Line Tools | Any recent | `build.rs` compiles `macos/shim/lg_platform.m` with `xcrun clang` and links GameController, AppKit and Foundation. `codesign` signs apps. |
| Python 3 | Standard library only | `tools/build_bundle.py` and other tools |
| Blender | 4.2 or later (checked in 5.2) | Optional: viewing extractor output with `tools/blender/arenavm_tools.py` |
| MkDocs | `mkdocs>=1.6,<2` and `mkdocs-material` (`requirements-docs.txt` on this branch) | Optional: building this site |

## Dependencies

All are pinned in `Cargo.toml`, several to exact versions because a newer patch needs a newer
compiler than Rust 1.86.

| Crate | Pin | Used for |
|---|---|---|
| `macroquad` | `=0.4.14` | Window, input, OpenGL drawing |
| `zip` | `=0.6.6`, deflate only | Reading `.pk3` archives |
| `image` | `=0.24.9`, TGA/JPEG/PNG | Decoding textures, writing PNG |
| `fontdue` | `=0.9.3` | Fonts (pinned for Rust 1.86) |
| `rodio` | `=0.20.1`, WAV and Symphonia MP3 | Sound and music |
| `hound` | `=3.5.1` | WAV writing (inherited) |
| `encoding_rs` | `=0.8.35` | Pinned for Rust 1.86 (through Symphonia) |
| `deunicode` | `=1.6.2` | Plain-text fallbacks (inherited) |
| `serde`, `serde_json` | `=1.0.228`, `=1.0.145` | Saves, manifests, glTF JSON |
| `glam` | `=0.27.0` with `serde` | Maths types shared with macroquad |
| `sha2` | `=0.10.9` | Asset fingerprints, extractor provenance stamps |
| `anyhow` | `1.0` | Errors |

The extractor's glTF writer (`src/arena/gltf.rs`) is ArenaVM's own, so no glTF crate is used.

## Game data for checks

The checks that need game data look for it at run time and skip without it.

| Variable | Default | Used by |
|---|---|---|
| `ARENAVM_EF2` | `../games/Elite Force 2` | `scripts/check.sh` |
| `ARENAVM_ALICE` | unset (Alice check skipped) | `scripts/check.sh` |

## Building this site

```sh
cd ArenaVM/engine-docs
python3 -m venv .venv && .venv/bin/pip install -r requirements-docs.txt
.venv/bin/mkdocs build --strict
```

The site is never published from here. Publishing follows the `publish-pages` procedure and
needs the developer's go-ahead.

## Windows

The Windows build and its setup scripts (`Setup.cmd`, `Launch.cmd`, `tools/windows_setup.ps1`)
are Looking Glass's. They have not been compiled or run since the fork, because no Windows
machine is available.
