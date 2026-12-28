---
id: A-GEN-003
title: Rendering
status: active
version: 0.4.3
rev: 1
page: HOME
slot: architecture
order: 30
hash: 437dd8abb084
reverse_engineered: true
refs: [A-GEN-001, A-GEN-002]
---

P1: provides: `Scene`, a map's surfaces batched by material with animated layers and door models (`src/render.rs`,
  `src/render/`)
P2: provides: skies, portal cameras, water, visibility, lighting, particles and effects (`src/sky.rs`, `src/water.rs`,
  `src/visibility.rs`, `src/lighting.rs`, `src/particles.rs`, `src/render_fx.rs`)
P3: provides: `Drawing`, what a game declares it does differently when its world is drawn (`src/render/drawing.rs`,
  `Rules::drawing`)
U1: uses A-GEN-002 — maps, materials, images and emitters
U2: uses A-GEN-001 — what differs between games
K1: The renderer MUST draw through miniquad and macroquad, kept in `vendor/`, with no other rendering library.
