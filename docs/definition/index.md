---
title: ArenaVM Definition
def_version: 0.3.0
status: draft
updated: 2026-12-28
page_id: HOME
---

# ArenaVM Definition

What ArenaVM is for and what it does, one feature per item. Most of what is built is still described only by the
implementation pages; it is added here as it is touched.

### F-GEN-1 — Supported games are kept apart

**Problem.** Alice's code is still called from about 20 shared files, and the shared game loop calls Elite Force II's
rules directly, so a third game would run with rules that aren't its own.

**Change.** Each game declares what differs; shared code asks the active game. The developer: "important to keep the
supported games safely separated so not optional" (SRC-2).

### F-GEN-2 — A saved game goes on as it was

**Problem.** A load that loses something breaks the level it is loaded into: a machine stands still, a character has the
wrong size, an item can't be taken.

**Change.** The state of play is saved as it is, and every level is checked for losses at each gate.

### F-EF-1 — Elite Force maps can be explored

**Requires:** F-GEN-1

**Problem.** The maps load, but nobody has walked through them by hand, and 12 of 104 give the player no footing.

**Change.** A test app that opens on a list of maps. No characters, weapons, scripts, menus or sound rules yet.

### F-EF-2 — Elite Force can be played

**Requires:** F-EF-1

**Problem.** The game's rules shipped as a closed Windows program, and no open engine runs its campaign.

**Change.** Built in stages: models, then level scripts, then the rules. Only the first two are queued.

### F-EF2-1 — Elite Force II can be played to its end

**Requires:** F-GEN-1

**Problem.** Every level has a route, but a few still kill the player too often, and some commands do nothing.

**Change.** The remaining weak levels, unplayed content and small gaps are worked off one by one.

## Revision history

| Version | Date | Change |
|---|---|---|
| 0.3.0 | 2026-12-28 | New F-GEN-2: A saved game goes on as it was |
| 0.2.0 | 2026-12-28 | New F-EF-2: Elite Force can be played; New F-EF-1: Elite Force maps can be explored; New F-GEN-1: Supported games are kept apart; New F-EF2-1: Elite Force II can be played to its end |
| 0.1.0 | 2026-01-01 | Initialized |
| 0.2.0 | 2026-12-28 | New F-EF-2: Elite Force can be played; New F-EF-1: Elite Force maps can be explored; New F-GEN-1: Supported games are kept apart; New F-EF2-1: Elite Force II can be played to its end |
| 0.1.0 | 2026-01-01 | Initialized |
