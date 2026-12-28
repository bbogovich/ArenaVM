---
id: A-GEN-005
title: Audio
status: active
version: 0.4.2
rev: 1
page: HOME
slot: architecture
order: 50
hash: 22fcb002e25e
reverse_engineered: true
refs: [A-GEN-002, A-GEN-004]
---

P1: provides: playback of sounds, music, speech and loops from the game's archives, placed in the world
  (`src/audio.rs`, `src/audio/`)
P2: provides: the sounds named on animation clips' timelines (`src/animation_events.rs`)
P3: provides: obstruction and early reflections computed from the map
U1: uses A-GEN-002 — sound files and definitions
U2: uses A-GEN-004 — what stands between a sound and the listener
K1: A run with `--no-audio` MUST play nothing.
