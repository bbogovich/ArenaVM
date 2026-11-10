# Phase 6 — Actors

Version 0.7.0, app `ArenaVM-ef2-0.7.0`. **First pass done.**

## Delivers

`.st` state machines, `.ai`, actor movement and combat, TIKI events, dialogue with lip-sync.

## Hand test

Crew talk and walk; enemies fight.

## As built

| Item | Where |
|---|---|
| Live skeletons: clips with events, crossfades, walking at each clip's travel speed | `src/arena/actors/mod.rs`, `rig.rs` ([actors](../architecture/actors.md)) |
| Facial morphs, lip-sync, blinking, head turns | `src/arena/actors/mod.rs` |
| `.cin` cinematics with cast, cameras, cuts and fades | `src/arena/actors/cin.rs`, `src/arena/script/acting.rs` |
| State machines: parse and run | `src/arena/actors/fsm.rs`, `src/arena/script/brain.rs` |
| Path-node navigation | `src/arena/actors/nav.rs` |
| Subtitles | `src/arena/viewer.rs` (`Subtitles`) |
| After 0.8.6: morph files with untouched vertices read, so lip-sync works (`62df245`); characters fade by opacity (`1473278`); characters follow node paths (`578ec73`) | `src/arena/actors/rig.rs`, `src/render.rs`, `src/arena/script/acting.rs` ([lip-sync](../features/lip-sync.md), [fading](../features/fading.md), [actors](../architecture/actors.md#paths)) |
| After 0.8.6: the transporter beam drawn over characters beaming in and out (`e24fcb9`) | `src/arena/script/world.rs`, `src/render.rs` ([transporter beam](../features/transporter-beam.md)) |

Result: 1,054 characters across the levels have a state machine; enemies patrol, notice,
approach and fire. Until `62df245` no character's morph file loaded, so no mouth moved; the developer has since
confirmed lip-sync by hand. Gaps: many behaviours hold position; conditions about unimplemented things are
false; all shots are instant lines; effects on clips don't run.
