# Enterprise deck 8: transporter, armory, sick bay (`ent-deck8`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | `m2l2-sfa` (visit 1), `m4l2b-attrexian_station` (visit 3), `m8l1b`/`m8l2b-drull_ruins2` (visit 6), `m10l2b-romulan_installation` (visit 8); weapon lessons [`ent-training_weap1`](ent-training_weap1.md), [`weap3`](ent-training_weap3.md), [`weap4`](ent-training_weap4.md); the turbolift |
| Leads to | Other decks by turbolift; [`ent-deck7b`](ent-deck7b.md) directly (visit 6); the weapon lessons; [`m10l1-romulan_installation`](m10l1-romulan_installation.md) (end of visit 7) |
| Script | `maps/ent-deck8.scr`, with `maps/igm1..igm8/ent-deck8-mission<N>.scr`, `maps/igm1,4,6,7/holodeck_IGM<N>.scr`, `maps/igm_common/igm_turbolift.scr` and `maps/igm_common/ent_cin_igm168.scr` |
| ArenaVM status | Visit 1 played in the real loop from m2l2's end through the lesson, deck 7a and the bridge into `m3l1a-forever` (`scripts/drives/ent-deck8-visit1.drive`, November 2026). |

Deck 8 is the hub of the between-mission visits: four of the eight visits start here, and every
holodeck weapon lesson starts from its armory and holodeck. Rooms used by the script: transporter
room, armory (Korban), holodeck, sick bay (Stevenson, Kretar), brig, cargo bays.

## What happens

The deck script (`checkMissionNumber`) reads `game.globalMissionEnterprise` and starts that visit's
setup. If the number is unset it writes 1 and runs visit 1.

| Visit | On this deck |
|---|---|
| 1 (starts here) | Munro's model is set to `munro_sf` and the inventory cleared to the tricorder. A scripted exterior shot of the Enterprise at Earth (`Intro1`) is followed by the `igm1_intro` cutscene: Chell, Chang and Jurot beam aboard while Picard and Tuvok wait. Afterwards three objectives show (armory, briefing room, lockers) and the step counter is 1. Walking into the armory (`triggerArmory`) plays a scripted scene where Korban hands Munro the field assault rifle; it then sits on the holodeck weapon stand. Touching it starts [`ent-training_weap1`](ent-training_weap1.md). Coming back sets the holodeck objective done. Each of the five steps (arrival, armory, holodeck, plus Jurot and Chell on [deck 7a](ent-deck7a.md)) adds one to the counter; at 5 Picard calls Munro to the bridge |
| 3 (starts here) | Munro is held still while Picard calls him to sick bay. Walking up to the sick bay table plays `igm3-autopsy` (Picard, Tuvok and Stevenson over a dead lurker). Afterwards the library objective shows and the lift goes to [deck 11](ent-deck11.md) |
| 4 | After the distress-call scene on the bridge, Munro is sent to the armory. Talking to Korban places the grenade launcher on the holodeck stand; touching it starts [`ent-training_weap2`](ent-training_weap2.md), which returns to the bridge, not here |
| 6 (starts here) | Scripted exterior shot (`Intro6`: a Drull shuttle near the Enterprise), then `igm6_brig`: Picard and Barclay with Krindo in the brig. The cutscene's end changes level straight to [deck 7b](ent-deck7b.md). Later (step 4, from deck 7c), talking to Korban places the photon burst on the holodeck stand, which starts [`ent-training_weap3`](ent-training_weap3.md). Back from it, walking into the holodeck or armory again has Barclay call Munro to the shuttle bay (step 7), and the lift goes to deck 7b |
| 7 | Arriving from the bridge (step 1), walking into the brig (`triggerBrig`) starts the interrogation of Omag, a Ferengi prisoner: a chain of seven branching-dialogue choices. A wrong answer repeats the question; the final losing path fails the mission. Winning leads to a scene with Picard (step 2) and the armory objective. Talking to Korban then places the tetryon gatling gun on the holodeck stand, which starts [`ent-training_weap4`](ent-training_weap4.md). Back from it (step 3, then 4) the briefing-room objective shows and the lift goes to [deck 7a](ent-deck7a.md). After the briefing there (step 5), entering sick bay readies Stevenson; talking to her ends the visit and launches [`m10l1-romulan_installation`](m10l1-romulan_installation.md), setting the mission number to 8 |
| 8 (starts here) | Munro arrives in a Romulan uniform (`hazardteam_munro-rom-uniform`) carrying a Romulan datapad. Scripted exterior shot (`Intro8`: the Enterprise warps away from an ice planet). Walking into sick bay removes the implants: the inventory goes back to the tricorder, and the next objective is to meet Picard (the lift goes to the bridge). The secret room opens in this visit (see below) |
| 2, 5 | Nothing: the visit scripts are empty stubs |

**Weapon lesson returns.** Each lesson sets a game variable before loading this deck
(`game.holoDeckMissionIGM1Done`, `game.IGM6CompleteHoloMission` with step 5,
`game.IGM7HoloDeck` with step 3). On arrival `justLoadedDeckThread` sees it, takes the lesson
weapon back, restores health, unlocks the holodeck door and moves the visit on. The map has a second
start, `spawnSpotHoloDeck` at (-12488, -336, 0), inside the holodeck. While the lesson weapon is
held, `givePlayerAmmo` keeps plasma and Federation ammo topped up.

**Optional conversations.** Most crew run `workUntilUsed`/`talkUntilDone` from
`maps/global_scripts/igm_dialog.scr`: using them plays the next line of their per-visit dialogue
function (`<name>Dialog<visit>_<n>`). Walking past some places starts a short overheard exchange
between two crew: Dorchev and Thompson at the transporter (visit 1), Russel and Waters by the
armory, Stratton and Johnson in a side hall, Katcherside and Jacobs by the turbolift (visit 3),
Chang and Law near the armory (visit 4), Alison and Dorchev in the transporter room (visit 6),
Law and Katcherside in the lower hall, Kretar and Stevenson in sick bay (visit 7).

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Picard | `char/starfleet_picard.tik` | 1, 3, 6, 7 (and in the secret room, 8) |
| Tuvok | `char/starfleet_tuvok.tik` | 1, 3, 7 |
| Korban | `char/hazardteam_sf-kourban.tik` | 1, 3, 4, 6, 7, 8; gives each lesson weapon |
| Chell, Chang, Jurot | `char/hazardteam_sf-chell.tik`, `-chang.tik`, `-jurot.tik` | Beam in during visit 1; around the deck in others |
| Stevenson (doctor) | `char/starfleet_crew-female3.tik` | Sick bay; ends visit 7 |
| Barclay | `char/starfleet_barclay.tik` | 6 |
| Krindo | `char/krindo-noweapon.tik`, an actor in the `igm6_brig` cutscene | 6 |
| Omag | `char/ferengi_oolpax.tik` | 7, in the brig |
| Munro stand-in | `char/hazardteam_sf-munro.tik` (`scriptmunro`) | Used in scripted scenes |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Turbolift | `turboLift` door, `elevatorButton` | See [ENTERPRISE.md](../ENTERPRISE.md#how-it-works). From here: visit 1 to deck 7a (steps 1 to 4) or the bridge (5); visit 3 to deck 11; visit 4 to the bridge (step 10); visit 6 to deck 7b (step 7); visit 7 to deck 7a (step 4); visit 8 to the bridge |
| Exit markers | Two `trigger_exit` named `triggerExit`, at (-10207, -2521, 84) and (-12216, -2240, 84) | Switched off at load and on when the script wants the player to leave |
| Level change | `triggerChangeLevel` | Its map is set by the turbolift script or by a scene's end thread |
| Holodeck door | `holoDeckDoors` | Locked while a lesson weapon is held |
| Secret room | `secretDoor` at (-9912, -346, 72), `secretTrigger` at (-9912, -344, 72) | Locked until visit 8. In visit 8 `setupSecretRoom` seats Picard opposite a Romulan commander at a chess table whose pieces are tiny alien creatures; entering spawns a golden starship (`secretSpawner`, `item/gs_akira.tik`) and counts a secret |

## ArenaVM status

- November 2026, real game loop, chained from m2l2's drive so the visit has m2l2's game
  variables (`scripts/drives/m2l2-sfa.drive` then `ent-deck8-visit1.drive`): the arrival, the
  armory, the lesson and back, then the lift to deck 7a, and from there the bridge. Back from the
  lesson the deck replayed its arrival scene: `setupMission1Deck8` runs from `main` on every load
  and resets the step counter to 0, so the visit could never reach 5 steps; only the player
  start's `justLoadedDeckThread` handles a return. A level the scripts leave is now kept and comes
  back as it was left (ARENAVM.md, known gaps), so the return runs `holoMissionIGM1Over`
  (Korban's line, the rifle taken back, the door unlocked, counter 3) and the lift goes to 7a.
  The holodeck door opens from its inside panel at (-12554, -624); the lift button answers within
  84 units of the player, so the drive stands at (-12240, -2272).
- November 2026, real game loop (`ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ent-deck8-visit1.drive`):
  the arrival scene (skipped), the walk to the armory and Korban's scene (skipped;
  `IGM1VisitArmory` completes, `IGM1HoloDeck` shows), the holodeck doors from their panel, and
  the field assault rifle on the stand, which changes level to `ent-training_weap1`. Touching
  the rifle needed touch threads (`ontouch`) on things with no trigger volume: the player now
  touches a scripted model by standing against its `setsize` box, or 16 units round it (assumed).
- November 2026: the deck's objectives didn't load. The player start's `justLoadedDeckThread`
  ran before `main` had read the visit number, so it loaded `IGM0`. `waitforplayer` now waits for
  the level's first frame, as the player appears after it, and visit 1 shows its three
  objectives after the arrival scene.
- `--arena-visit-check ent-deck8` runs visit 1 (mission number unset). It stopped at 45 s with 31
  triggers left and none visited, 34 threads waiting (turbolift button, crew idle animations,
  crew waiting to be used). The player is held by the arrival sequence the whole time, and the
  check gives up after 45 s with nothing new. In the `--arena-script-check` trace the scripted
  exterior shot runs until about 28 s, then `igm1_intro` (59 s long) starts and is still reported as
  playing at 85 s, so whether it ends and releases the player was not established.
- The steps after arrival (talking to Korban, the holodeck stand, the weapon lessons' return, the
  visit 7 interrogation) have not been checked. The interrogation is branching dialogue, which
  ArenaVM does not run yet ([ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt` and the cutscene files. No dialogue or script bodies are
copied here.
