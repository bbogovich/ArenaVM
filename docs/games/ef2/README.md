# Star Trek: Elite Force II

Ritual Entertainment, 2003, on Ritual's Übertools branch of the Quake 3 engine. The first game
ArenaVM supports beyond Alice. Engine status, checks and the full list of known gaps are in
[ARENAVM.md](../../../ARENAVM.md); this folder describes the game as ArenaVM runs it.

Everything here was worked out from the player's own data (the level scripts, entity lumps, TIKI
files, state machines and interface files), from ArenaVM's checks, and from hand tests. Nothing is
copied from the game: story and levels are described in our own words. Ritual's source code on the
disc is never read, and the game's executables are never run. Since November 2026 the game logic
DLL is read statically (disassembled, never run, no code copied) to check how characters and
scripts behave; see [DLL_GAP_ANALYSIS.md](DLL_GAP_ANALYSIS.md).

## Documents

| Document | About |
|---|---|
| [Campaign](#campaign) (below) | The order of missions and visits to the Enterprise |
| [levels/](levels/) | One note per map, and one page per mission (`mission-01.md` to `mission-12.md`) |
| [ENTERPRISE.md](ENTERPRISE.md) | The eight visits to the Enterprise between missions |
| [CHARACTERS.md](CHARACTERS.md) | Crew, the Hazard Team and other friendly characters |
| [ENEMIES.md](ENEMIES.md) | Enemy factions, their state machines and ArenaVM's AI status |
| [WEAPONS.md](WEAPONS.md) | Player weapons, the tricorder and its view modes |
| [ITEMS.md](ITEMS.md) | Pickups, terminals, collectibles, secrets and puzzles |
| [CONTROLS.md](CONTROLS.md) | Keys, controller, rebinding, invert look, developer overlay and debug dump |
| [MENUS.md](MENUS.md) | The game's menu screens and what works |
| [SAVES.md](SAVES.md) | Saves, quick saves and what carries between levels |
| [KNOWN_ISSUES.md](KNOWN_ISSUES.md) | Gaps found while writing these documents, by what they block |
| [DLL_GAP_ANALYSIS.md](DLL_GAP_ANALYSIS.md) | Character and script gaps checked against the game DLL |
| [levels/OTHER_MAPS.md](levels/OTHER_MAPS.md) | Test and bonus maps |
| [MULTIPLAYER.md](MULTIPLAYER.md) | The multiplayer maps (not supported) |

## Campaign

Each mission ends by setting a visit number (`game.globalMissionEnterprise`) and loading the
Enterprise; each visit ends by starting the next mission. Missions 6 to 8 run back to back.

| Step | Maps | Notes |
|---|---|---|
| Training | [ent-training1](levels/ent-training1.md) → [2](levels/ent-training2.md) → [3](levels/ent-training3.md) → [4](levels/ent-training4.md) | Holodeck lessons with Tuvok |
| Prologue | [m0-intro](levels/m0-intro.md) | Scrolling text |
| [Mission 1](levels/mission-01.md) | m1l1a → m1l1b → m1l1c → m1l2a → m1l2b and m1l2c (either order) → m1l3 | Borg sphere |
| [Mission 2](levels/mission-02.md) | m2l0 → m2l1 → m2l2 | Starfleet Academy |
| Visit 1 | Enterprise, from deck 8; [weapon training 1](levels/ent-training_weap1.md) | Launches mission 3 |
| [Mission 3](levels/mission-03.md) | m3l1a → m3l1b → m3l2 | USS Dallas |
| Visit 2 | From the bridge | Launches mission 4 |
| [Mission 4](levels/mission-04.md) | m4l1a → m4l1b → m4l2b | Attrexian station |
| Visit 3 | From deck 8 | Launches mission 5 |
| [Mission 5](levels/mission-05.md) | m5l1a → m5l1b → m5l2a → m5l2b → m5l2a → m5l2c | Idryll ruins; m5l2a is visited twice |
| Visit 4 | From the bridge; [weapon training 2](levels/ent-training_weap2.md) | Launches mission 6 |
| [Mission 6](levels/mission-06.md) | m6l0-attack → m6-deck8_redalert → m6-deck16_engineering → m6-deck1_bridge_redalert → m6-exterior | Attack on the Enterprise |
| [Mission 7](levels/mission-07.md) | m7l1a → m7l1b → m7l2a → m7l2b → m7l2c | Attrexian colony |
| [Mission 8](levels/mission-08.md) | m8l1a → m8l1b → m8l2a → m8l2b | Idryll ruins again |
| Visit 6 | From deck 8; [weapon training 3](levels/ent-training_weap3.md) | Launches mission 9 |
| [Mission 9](levels/mission-09.md) | m9l1a → m9l1b → m9l2 | Klingon base |
| Visit 7 | From the bridge; [weapon training 4](levels/ent-training_weap4.md) | Launches mission 10 |
| [Mission 10](levels/mission-10.md) | m10l1 → m10l2a → m10l2b | Romulan installation |
| Visit 8 | From deck 8 | Launches mission 11 |
| [Mission 11](levels/mission-11.md) | m11l1a → m11l2a → m11l3a → m11l3b | Final ruins and boss |
| [Ending](levels/mission-12.md) | m12-end → credits | |

Visit 5 exists in the scripts but every deck's part of it is empty. The secret levels are reached
from the main menu's Secrets screen once enough secrets are found; see [ITEMS.md](ITEMS.md) and
the `secret1` to `secret3` notes.

## Status in short

**Every level of missions 1 to 11 can be played from its start to its exit** (25 December 2026), each by a recorded
route in `scripts/drives/`, and the ending runs on to the credits. Many of the routes are for a player who can't
die: a route's first lines and its level's page say which. The campaign hasn't been played in one go, and of the
visits to the Enterprise only 1 and 2 have been played through. [KNOWN_ISSUES.md](KNOWN_ISSUES.md) lists what
is still wrong or missing.
