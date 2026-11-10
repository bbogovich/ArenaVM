# Phase 8 — Modding

Version 0.9.0 (planned; the number was used in `74c2911` for Phase 7's mission 1 release, so Phase 8's is to be decided: [DEV-14](../deviations/index.md#dev-14-version-090-used-before-phase-8)). **Not started.**

## Delivers

Mod folders and overlays; a packaging tool that refuses original content; scene capture for
machinima (extractor stage X3).

## Hand test

Run a sample mod; capture a cutscene to Blender.

## What exists already

| Item | Where |
|---|---|
| Provenance stamp the packager will check (`asset.extras.arenavm_source`) | `src/arena/extract.rs` (`stamp`) |
| `manifest.json` with each exported file's source SHA-256 | `src/arena/extract.rs` (`run`) |

The design is in `ArenaVM/docs/MODDING.md` (written for the earlier C++ plan: cells placed with
transforms, reference-don't-copy packages, convex-hull collision for new content) and
`ArenaVM/docs/EXTRACTOR.md` §2 (X3 capture). Which parts still apply to the Rust fork has not been
decided.
