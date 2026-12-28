---
title: ArenaVM Specification
spec_version: 0.3.1
status: draft
updated: 2026-12-28
page_id: HOME
---

# ArenaVM Specification

What the engine must do, one requirement per item. Most of what is built is still described only by the
implementation pages; it is added here as it is touched.

### R-GEN-001 — Shared code names no game

**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a game's `run`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point's call of `run`.

**What counts as naming.** `tools/check_boundaries.py` reads every Rust file of the crate outside
`src/games/`, leaving comments and text aside. A naming is a path into a package (`games::alice`,
`super::games::ef2`, a member of a `use games::{…}` group), a particular `GameId::` variant, a file path
into a package (`#[path]`, `include_str!`), or a renaming or glob import of `games` or `GameId`, which
would hide the rest. A package is any folder or module of `src/games/` but `mod.rs`, where the game
profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. The
remaining namings are listed, per file, in `tools/boundary_offenders.py`.

---

### R-GEN-002 — Elite Force II's rules are its own package

**Requires:** R-GEN-001

**Requirement.** Rules, names and values that only Elite Force II has MUST live in `src/games/ef2/`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: with another game's data the loop uses an Elite Force II model, sound, weapon or armour rule.

---

### R-GEN-003 — Behaviour is unchanged by the separation

**Requires:** R-GEN-001

**Requirement.** Moving a rule into a game's package MUST NOT change how that game plays, looks or saves.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: the gate or a recorded route fails after a move that passed before it.

---

### R-GEN-004 — A restored level is as it was saved

**Requirement.** A level restored from a save MUST be as it was when it was saved, and the save check MUST fail when it isn't.

**Rationale.** It serves F-GEN-2. The check had counted 11 differing levels in every gate without failing it, and compared
only places and thread counts, so real losses in other levels went unseen (issue 14).

Some things start afresh on purpose: an upper-body clip, the blend between two clips, a character's drift, a weapon's
grown spread, and a character's state machine, which starts again from its first state. Held weapons and attached models are
made again on the next step. Nothing is saved during a scene, so a running scene camera is not covered.

The check sees what a save holds, what is drawn and what is solid. A kind of state that no save holds is not noticed by it.

**Verification.** It fails when: something in a level is moved, resized, stopped or lost by a load, or a loss leaves the check passing.

---

### R-EF-001 — An Elite Force app opens on its maps

**Requires:** R-GEN-001

**Requirement.** With Elite Force's data the app MUST open on a list of its maps and start the one chosen.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: the app opens a map unasked, or shares a folder with another game.

---

### R-EF-002 — Every Elite Force map gives the player footing

**Requires:** R-EF-001

**Requirement.** A player who starts a map MUST stand on its floor at a start the map provides.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: `--arena-walk-check` lists a map for lack of room at every start, or for leaving the map.

---

### R-EF-003 — Elite Force's models draw

**Requires:** R-EF-001

**Requirement.** MD3 models placed in a map MUST draw with their skins, at the frame the map asks for.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it.

---

### R-EF-004 — Elite Force's level scripts run

**Requires:** R-EF-003

**Requirement.** Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen.

---

### R-EF2-001 — Weak levels are survivable

**Requires:** R-GEN-003

**Requirement.** Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: a route's plays, on six seeds at a fair frame rate, finish fewer than four times.

---

### R-EF2-002 — Remaining Elite Force II gaps are closed

**Requires:** R-GEN-003

**Requirement.** `max_inactive_time`, puzzle `key` and `newline`, and m8l2a's `putawayweapon`, `disableuseweapon` and `turntowardsentity` MUST do what the original does, or be listed as known gaps with the reason.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: one of them is neither done nor listed.

## Revision history

| Version | Date | Change |
|---|---|---|
| 0.3.1 | 2026-12-28 | as built (#14): C4 names the levels the check can run |
| 0.2.1 | 2026-12-28 | as built (#1): the entry point exception is src/main.rs calling a game's run; C4, the listed counts may only shrink |
| 0.2.0 | 2026-12-28 | New R-EF-001: An Elite Force app opens on its maps; New R-GEN-002: Elite Force II's rules are its own package; New R-GEN-003: Behaviour is unchanged by the separation; New R-EF2-002: Remaining Elite Force II gaps are closed; New R-EF-002: Every Elite Force map gives the player footing; New R-EF-003: Elite Force's models draw; New R-EF-004: Elite Force's level scripts run; New R-EF2-001: Weak levels are survivable |
| 0.1.0 | 2026-01-01 | Initialized |
| 0.2.1 | 2026-12-28 | as built (#1): the entry point exception is src/main.rs calling a game's run; C4, the listed counts may only shrink |
| 0.2.0 | 2026-12-28 | New R-EF-001: An Elite Force app opens on its maps; New R-GEN-002: Elite Force II's rules are its own package; New R-GEN-003: Behaviour is unchanged by the separation; New R-EF2-002: Remaining Elite Force II gaps are closed; New R-EF-002: Every Elite Force map gives the player footing; New R-EF-003: Elite Force's models draw; New R-EF-004: Elite Force's level scripts run; New R-EF2-001: Weak levels are survivable |
| 0.1.0 | 2026-01-01 | Initialized |
