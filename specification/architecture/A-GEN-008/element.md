---
id: A-GEN-008
title: Extractor
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 80
hash: 1f6602aac739
reverse_engineered: true
---

P1: provides: export of maps and models as binary glTF, and of images, sounds and music as files
  (`src/arena/extract.rs`, `src/arena/gltf.rs`)
P2: provides: a Blender add-on that applies a map's lightmaps (`tools/blender/`)
U1: uses A-GEN-002 — the same readers the engine draws from
U2: uses A-GEN-007 — where a map's entities stand
K1: The extractor MUST need no dependency beyond those of the engine.
