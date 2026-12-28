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
| Zensical | `zensical`, `pymdown-extensions` and `mockitdown`, on Python 3.11 or later (`requirements.txt` on this branch) | Optional: building this site |

## Dependencies

All are pinned in `Cargo.toml`, several to exact versions because a newer patch needs a newer
compiler than Rust 1.86.

| Crate | Pin | Used for |
|---|---|---|
| `macroquad` | `=0.4.14`, from `vendor/macroquad` | Window, input, OpenGL drawing. A modified copy, see below |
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

### The vendored macroquad

Since `8c969d5`, `Cargo.toml` replaces the crates.io macroquad with the copy in the repository:

```toml
[patch.crates-io]
macroquad = { path = "vendor/macroquad" }
```

| Effect | Detail |
|---|---|
| Builds | Cargo builds macroquad from `vendor/macroquad`; its own dependencies (miniquad, fontdue, glam and the rest) still come from crates.io. `Cargo.lock` lists macroquad 0.4.14 with no registry source or checksum. |
| Version | The copy must stay 0.4.14, because `[dependencies]` pins `=0.4.14`. |
| Change | `QuadGl::draw` (`src/quad_gl.rs`) and `end_frame` (`src/lib.rs`): one buffer upload per flush. Recorded in the header of `vendor/macroquad/Cargo.toml` and in `THIRD_PARTY_NOTICES.txt`. |
| Updating macroquad | Copy the new release into `vendor/macroquad`, apply the change again, update both records and the pins. |
| Licence | MIT OR Apache-2.0, both files kept in the copy. |

Why: [DEV-13](../deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad); what it
changes at run time: [performance and draw batching](../features/performance.md).

## Game data for checks

The checks that need game data look for it at run time and skip without it.

| Variable | Default | Used by |
|---|---|---|
| `ARENAVM_EF2` | `../games/Elite Force 2` | `scripts/check.sh` |
| `ARENAVM_ALICE` | `../games/Alice1/bin/base` | `scripts/check.sh` |
| `ARENAVM_EF1` | `../games/EliteForce/gog/BaseEF` | `scripts/check.sh` |

The defaults are relative to the repository. A check whose default folder isn't there is skipped with
a line saying so; a folder you name in a variable must be there, or the gate fails and names it.

## Building this site

```sh
cd ArenaVM/engine-docs
python3.14 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/zensical build --strict
```

Use any Python of 3.11 or later for the virtual environment (`python3.14` is Homebrew's); the
`python3` of the Xcode tools is 3.9 and can't install Zensical.

`docs/` and `mkdocs.yml` are generated: edit `implementation/narrative/` and `site.yml`, then run
`vio-docs build` and `vio-docs check` (VibeItOut) before building.

The branch is on GitHub. Hosting it as a website needs the developer's go-ahead.

## Windows

The Windows build and its setup scripts (`Setup.cmd`, `Launch.cmd`, `tools/windows_setup.ps1`)
are Looking Glass's. They have not been compiled or run since the fork, because no Windows
machine is available.
