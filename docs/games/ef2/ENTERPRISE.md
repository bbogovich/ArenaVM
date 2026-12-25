# The Enterprise between missions

Between most missions Munro returns to the USS Enterprise and walks its decks. The game's scripts
call these visits "IGMs" (in-game missions). There are eight numbered visits; seven have content
and one (IGM5) is empty. Each visit is a short chain of conversations, cutscenes and one holodeck
weapon lesson, and ends by launching the next mission.

## How it works

- **Seven deck maps**, one per area of the ship: [`ent-deck1_bridge`](levels/ent-deck1_bridge.md),
  [`ent-deck7a`](levels/ent-deck7a.md), [`ent-deck7b`](levels/ent-deck7b.md),
  [`ent-deck7c`](levels/ent-deck7c.md), [`ent-deck8`](levels/ent-deck8.md),
  [`ent-deck11`](levels/ent-deck11.md) and [`ent-deck16_engineering`](levels/ent-deck16_engineering.md).
  Each deck's script includes eight per-visit scripts, `maps/igm1/<deck>-mission1.scr` to
  `maps/igm8/<deck>-mission8.scr`, and runs the one that matches the mission number.
  [`ent-deck`](levels/ent-deck.md) is a separate developer map for jumping to any visit.
- **The mission number** is the game variable `game.globalMissionEnterprise`. The last level of each
  mission sets it just before changing level to the Enterprise, and the visit's own closing scene
  sets it one higher just before launching the next mission. Each deck's `checkMissionNumber()`
  reads it, starts `setupMission<N>Deck<deck>` and plays `music/igm<N>.mus`. If the variable is 0
  (never set), every deck writes 1 back, but three decks then run a different visit locally:
  the bridge and deck 7b run visit 2, deck 11 runs visit 3. The others run visit 1. These look like
  developer leftovers; they only matter when a deck is loaded directly.
- **Progress inside a visit** is kept in `game.checkEntMission<N>RoomsVisited` (a step counter) and
  in one game variable per objective (0 hidden, 1 shown, 2 done). Objectives come from the `IGM1` to
  `IGM8` sets in `global/objectiveslist.txt`; visits 4 and 6 have an `alt` set used when Munro
  chooses to see Telsia.
- **The turbolift** (`maps/igm_common/igm_turbolift.scr`) does not let the player pick a deck. Using
  its button within 84 units calls the visit's `checkForDeckChangeIGM<N>()`, which picks the next
  deck from the step counter. If the answer is the current deck, it plays an error beep and stays.
  Otherwise it closes the doors, sets `game.globalTurboliftRide` (so the next deck plays the arrival
  sounds and opens the doors), and points the deck's `triggerChangeLevel` at the new map. Deck
  numbers: 1, 71 (7a), 72 (7b), 73 (7c), 8, 11, 16. No visit ever sends the lift to deck 16.
- Some steps skip the turbolift and change level directly from a cutscene's end thread.
- **Holodeck weapon lessons.** In visits 1, 4, 6 and 7, Korban in the deck 8 armory hands over a new
  weapon on a stand in the holodeck. Touching it starts the lesson map; the lesson sets a game
  variable and returns to deck 8 (deck 1 for lesson 2), whose script then marks the step done.
- **Love interest.** Visits 3, 4, 6 and 8 record a choice between Telsia, Kleeya or neither through
  `globalCommon_LoveChoice_*`. Several of these choices are branching dialogues.

## The visits in order

| Visit | Arrives from | Starts on | What happens | Launches |
|---|---|---|---|---|
| IGM1 | `m2l2-sfa` (sets 1) | Deck 8 | Munro reports aboard; the team beams in. Meet Korban in the armory (he gives the field assault rifle), Jurot at the lockers and Chell in the briefing room on deck 7a, and do the holodeck lesson ([`ent-training_weap1`](levels/ent-training_weap1.md)). After all five steps Picard calls Munro to the bridge | Bridge cutscene `igm1-picard`, then [`m3l1a-forever`](levels/m3l1a-forever.md), sets 2 |
| IGM2 | `m3l2-forever` (sets 2) | Bridge | Debrief cutscene `igm2_debrief`. Chell calls Munro to the shuttle bay (deck 7b), where a shuttle is leaking plasma: a timed tricorder puzzle, failed if the timer runs out | Shuttle departure cutscene on deck 7b, then [`m4l1a-attrexian_station`](levels/m4l1a-attrexian_station.md), sets 3 |
| IGM3 | `m4l2b-attrexian_station` (sets 3) | Deck 8 | Autopsy cutscene `igm3-autopsy` in sick bay. Research at the deck 11 library, with an optional branching talk with Telsia. Picard calls a briefing | Briefing cutscene `igm3_brief` on deck 7a, then [`m5l1a-drull_ruins1`](levels/m5l1a-drull_ruins1.md), sets 4 |
| IGM4 | `m5l2c-drull_ruins1` (sets 4) | Bridge | Briefing `igm4_brief` with the Drull guests. Branching scenes with Kleeya and Telsia on deck 7c (and deck 11 if Munro picks Kleeya). Bridge scene `igm4_attrex`, the Drull leave from deck 7b (`igm4_leave`), a distress-call scene `igm4_protect`. Korban gives the grenade launcher; holodeck lesson [`ent-training_weap2`](levels/ent-training_weap2.md), which returns to the bridge | Bridge scene `m6l1_idcap`, then [`m6l0-attack`](levels/m6l0-attack.md), sets 6 (but see below) |
| IGM5 | [`ent-training_weap2`](levels/ent-training_weap2.md) (sets 5) | Bridge | Nothing: every deck's visit-5 script is an empty stub | Nothing |
| IGM6 | `m8l1b-drull_ruins2` or `m8l2b-drull_ruins2` (sets 6) | Deck 8 | Brig scene `igm6_brig` with Krindo, then straight to deck 7b for a scene at the Drull shuttle. Telsia or Kleeya on deck 7c (cutscene or branching dialogue). Korban gives the photon burst; holodeck lesson [`ent-training_weap3`](levels/ent-training_weap3.md). Barclay calls Munro to the shuttle bay | Departure cutscene on deck 7b, then [`m9l1a-klingon_base`](levels/m9l1a-klingon_base.md), sets 7 |
| IGM7 | `m9l2-klingon_base` (sets 7) | Bridge | Ready-room scene `igm7_ready`. Interrogation of Omag in the deck 8 brig (a chain of branching choices; one losing path fails the mission). Korban gives the tetryon gatling gun; holodeck lesson [`ent-training_weap4`](levels/ent-training_weap4.md). Briefing `igm7_brief` on deck 7a, then sick bay on deck 8 | Talking to Stevenson in sick bay, then [`m10l1-romulan_installation`](levels/m10l1-romulan_installation.md), sets 8 |
| IGM8 | `m10l2b-romulan_installation` (sets 8) | Deck 8 | Munro arrives in Romulan disguise; sick bay removes the implants. Picard briefs Munro in the observation lounge. A branching choice in the turbolift sends Munro to Kleeya (deck 11) or Telsia (deck 7c); either scene then changes level to deck 7a. A secret room on deck 8 opens in this visit | Hazard team briefing on deck 7a (starts on arrival), then [`m11l1a-drull_ruins3`](levels/m11l1a-drull_ruins3.md), sets 9 |

Missions 6, 7 and 8 run back to back with no visit between them (`m6-exterior` leads to `m7l1a`,
`m7l2c` to `m8l1a`). The developer map `ent-deck` sends its IGM5 target to `m7l3-attrexian_colony`,
a map that does not exist, which suggests a visit between missions 6 and 7 was planned and cut.

### How visit 4 gets to mission 6

`ent-training_weap2.scr` sets the step counter `game.checkEntMission4RoomsVisited` to 10 and the
mission number to **5** before loading the bridge, whose visit-5 script is empty. The visit goes on
because the bridge isn't started again: it is come back to as it was left, and each deck's script
keeps the number it was set up with (`missionEnterprise`, still 4). Its arrival thread,
`justLoadedDeckThread`, goes by that number, finds step 10, and plays the Interlude cutscene and
`m6l1_idcap`, which launch `m6l0-attack`. Read from the scripts, and played that way in ArenaVM
(25 December 2026).

## ArenaVM status

All seven visits with content play through in the real loop, each to the mission it launches, by
recorded routes in `scripts/drives/` (visits 1 and 2 in November, the others on 25 December 2026):
`ent-deck8-visit1`, `ent-deck1-visit2`, `ent-deck8-visit3`, `ent-deck1-visit4` (Kleeya) and
`ent-deck1-visit4-telsia`, `ent-deck8-visit6`, `ent-deck1-visit7` and `ent-deck8-visit8`. From visit 3
on they start on the developers' map [`ent-deck`](levels/ent-deck.md), where shooting a visit's sign
loads that visit. Visits 3 and 8 were played with either answer to their choice. Visit 6 was only
played through Telsia's scene, and visit 7 only with the answers that get Omag to talk. In the
lessons of visits 4, 6 and 7 the routes' player can't die; one who could fell to the grenade lesson,
two tries of two.

Decks are kept as they were left until the visit ends (see
[ARENAVM.md](../../../ARENAVM.md#known-gaps)). Each deck has
also been run with `--arena-visit-check`, which starts the deck with
the mission number unset (0), so each deck runs its default visit: 1 on decks 7a, 7c, 8 and 16, 2
on the bridge and 7b, 3 on deck 11. The check moves the player from trigger to trigger; it is a
staged check, not a play-through, and does not follow a visit's steps (talking to the right
characters, then taking the lift). No deck reached a level change in it; results are in each
deck's note.

The tricorder minigames (visit 2's shuttle repair, the deck 7a lockers) have a stand-in: holding Use
on the puzzle. That is enough for visit 2's repair.

## Sources

Read from the player's own data: the deck scripts and their includes under `maps/igm1` to
`maps/igm8` and `maps/igm_common`, the weapon lesson scripts, the mission scripts that set the
mission number, the entity lumps, `global/objectiveslist.txt` and the cutscene files under `cins/`.
No dialogue or script bodies are copied here.
