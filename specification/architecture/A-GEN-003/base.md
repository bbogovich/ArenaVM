---
id: A-GEN-003
title: Rendering
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 30
hash: ef3c0eafdf88
reverse_engineered: true
---

P1: provides: `Scene`, a map's surfaces batched by material with animated layers and door models (`src/render.rs`,
  `src/render/`)
P2: provides: skies, portal cameras, water, visibility, lighting, particles and effects (`src/sky.rs`, `src/water.rs`,
  `src/visibility.rs`, `src/lighting.rs`, `src/particles.rs`, `src/render_fx.rs`)
U1: uses A-GEN-002 — maps, materials, images and emitters
U2: uses A-GEN-001 — what differs between games
K1: The renderer MUST draw through miniquad and macroquad, kept in `vendor/`, with no other rendering library.
<!-- file: prose.md -->
One renderer serves both game paths. Alice's cases still named inside it are counted by the boundary check (#3).
See the implementation site's rendering page.
