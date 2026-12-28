---
id: A-GEN-002
title: Game data and format readers
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 20
hash: ea1488925e7e
reverse_engineered: true
---

P1: provides: `Assets`, the files of the `.pk3` archives of a data folder by case-insensitive name (`src/assets.rs`)
P2: provides: readers of the map formats (`src/bsp.rs`), materials and images (`src/materials.rs`, `src/texture.rs`,
  `src/dds.rs`), skeletal and vertex models (`src/skeletal.rs`, `src/tan.rs`, `src/arena/models.rs`) and video
  (`src/movie.rs`)
K1: The engine MUST read game data through `Assets` and MUST NOT run an original game's program or scripts natively.
