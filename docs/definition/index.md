---
title: ArenaVM Definition
def_version: 0.6.1
status: draft
updated: 2026-12-28
page_id: HOME
---

# ArenaVM Definition

ArenaVM is an open-source engine that plays Quake III-family games from the player's own copy of each game. What it is
for and what it does is here, one feature per item; how it is built is on the implementation pages. Features that were
written from what is already built are marked as reverse-engineered: they describe the engine and are not requests
anyone made.

### F-GEN-3 — A game is played from the player's own copy

**Problem.** The games were written for old systems, and their content belongs to their rights holders.

**Change.** An open engine that brings the program, while the player brings the game. Alice and Elite Force II are
played this way. The first Elite Force's maps load and draw but it can't be played yet (F-EF-1, F-EF-2). An app built
with a game inside is never to be shared.

### F-GEN-5 — Setup says where to get every game

**Requires:** F-GEN-3

**Problem.** Setup was made for Alice alone. Someone with no game yet is told where to find hers, and nothing about the
others. A folder without a game in it is accepted and remembered.

**Change.** One setup window for all games, with the shop's page for each game that is on sale (SRC-3).

### F-GEN-1 — Supported games are kept apart

**Problem.** The engine was written for one game and then given a second. A case for one game left in shared code is a
rule a third game would run without having asked for it.

**Change.** Each game declares what differs, and shared code asks the active game. Elite Force II's rules are out of
the shared game loop (#5). The gate counts what is left and lets the count only go down: on 28 December 2026, 112
namings in 20 shared files (#2 to #4). The developer: "important to keep the supported games safely separated so not
optional" (SRC-2).

### F-GEN-2 — A saved game goes on as it was

**Requires:** F-GEN-3

**Problem.** A load that loses something breaks the level it is loaded into: a machine stands still, a character has the
wrong size, an item can't be taken.

**Change.** The state of play is saved as it is, running scripts included. Elite Force II has quick save and quick load,
the game's save and load screens, a save at every level change and "load last save" after death. The gate runs the
save check on every level. Alice's saves are the ones Looking Glass made for her.

### F-EF-1 — Elite Force maps can be explored

**Requires:** F-GEN-1, F-GEN-3

**Problem.** The maps load and draw, but the walk check gives the player no footing on 12 of the 104, and the game has
no profile of its own.

**Change.** A test app that opens on a list of maps (#6) and footing on the remaining maps (#7). No characters,
weapons, scripts, menus or game rules yet. Today the maps run under the general Quake 3 family profile.

### F-EF-2 — Elite Force can be played

**Requires:** F-EF-1

**Problem.** The game's rules shipped as a closed Windows program, and no open engine runs its campaign.

**Change.** Built in stages. First what makes the maps worth testing by hand: the player's own speed, models,
characters, weapons, and enemies who fight. Then the level scripts and the campaign, mission by mission.

### F-EF2-2 — Elite Force II has its own menus, controls and settings

**Requires:** F-GEN-3

**Problem.** A game is more than its levels: without its menus, HUD and controls it can't be picked up and played.

**Change.** ArenaVM draws the game's own screen files with the game's fonts and text, adds a controller, and lets every
command on the controls screen be rebound. Saves are F-GEN-2.

### F-EF2-1 — Elite Force II can be played to its end

**Requires:** F-GEN-1, F-EF2-2

**Problem.** Every level of missions 1 to 11 and every visit to the Enterprise has a recorded route to its exit, but
many of the routes are for a player who can't die, a few levels still kill too often, and some commands do nothing.

**Change.** The weak levels (#10, #11), small gaps (#12) and unplayed content (#13) are worked off one by one.

### F-ALICE-1 — American McGee's Alice is played as Looking Glass made it

**Requires:** F-GEN-3

**Problem.** ArenaVM is a fork of Looking Glass, which plays Alice. Work for other games must not cost the game it
started from.

**Change.** Alice's code stays Looking Glass's, moved into her own package. All of her gameplay is the Looking Glass
contributors' work. Shared files still hold some of her cases (F-GEN-1).

### F-GEN-4 — Maps and models can be taken into Blender and Godot

**Requires:** F-GEN-3

**Problem.** A game's maps and models are in formats that editing tools don't read.

**Change.** The engine exports them with its own readers, so an export matches what the engine draws. A Blender add-on
applies a map's lightmaps. What is exported is still the rights holders' content.

### F-GEN-6 — A test run leaves the developer's Mac alone

**Problem.** A run in the background kept its window off the screen but still held the mouse in a level, which
disconnects the real mouse from its pointer for the whole Mac.

**Change.** A background run never touches the pointer (SRC-4).

## Revision history

| Version | Date | Change |
|---|---|---|
| 0.6.1 | 2026-12-28 | The order of the stages (#8) |
| 0.6.0 | 2026-12-28 | Enemies, equipment and the campaign, as asked in SRC-5 (#8) |
| 0.5.0 | 2026-12-28 | New F-GEN-6: A test run leaves the developer's Mac alone |
| 0.4.0 | 2026-12-28 | New F-GEN-5: Setup says where to get every game |
| 0.3.1 | 2026-12-28 | Definition audit: what is built described, acceptance criteria made measurable (#15) |
| 0.1.0 | 2026-01-01 | Initialized |
| 0.5.0 | 2026-12-28 | New F-GEN-6: A test run leaves the developer's Mac alone |
| 0.4.0 | 2026-12-28 | New F-GEN-5: Setup says where to get every game |
| 0.3.1 | 2026-12-28 | Definition audit: what is built described, acceptance criteria made measurable (#15) |
| 0.1.0 | 2026-01-01 | Initialized |
