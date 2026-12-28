---
id: A-GEN-005
title: Audio
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 50
hash: dabce96c0b12
reverse_engineered: true
---

P1: provides: playback of sounds, music, speech and loops from the game's archives, placed in the world
  (`src/audio.rs`, `src/audio/`)
P2: provides: the sounds named on animation clips' timelines (`src/animation_events.rs`)
P3: provides: obstruction and early reflections computed from the map
U1: uses A-GEN-002 — sound files and definitions
U2: uses A-GEN-004 — what stands between a sound and the listener
K1: A run with `--no-audio` MUST play nothing.
<!-- file: prose.md -->
Audio is shared; Alice's cases still named in it are counted by the boundary check (#2). See the implementation site's
audio page.
