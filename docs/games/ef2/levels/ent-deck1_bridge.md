# Enterprise deck 1: bridge (`ent-deck1_bridge`)

| | |
|---|---|
| Part of | The Enterprise between missions; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | `m3l2-forever` (visit 2), `m5l2c-drull_ruins1` (visit 4), `m9l2-klingon_base` (visit 7), [`ent-training_weap2`](ent-training_weap2.md), [`ent-deck7b`](ent-deck7b.md) directly (visit 4), the turbolift |
| Leads to | [`m3l1a-forever`](m3l1a-forever.md) (end of visit 1), [`m6l0-attack`](m6l0-attack.md) (end of visit 4), [`ent-deck7b`](ent-deck7b.md) directly (visit 4), other decks by turbolift |
| Script | `maps/ent-deck1_bridge.scr`, with `maps/igm1..igm8/ent-deck1_bridge-mission<N>.scr`, `maps/igm_common/igm_turbolift.scr` and `maps/igm_common/ent_cin_igm247.scr` |
| ArenaVM status | Visits 1 and 2 played in the real loop (`scripts/drives/ent-deck8-visit1.drive`, `ent-deck1-visit2.drive`, November 2026): Picard's scene launches `m3l1a-forever`; visit 2's debrief and the lift to deck 7b. |

The bridge, Picard's ready room and the observation lounge. Visits 2, 4 and 7 start here, and visit 1
ends here.

## What happens

`checkMissionNumber` reads `game.globalMissionEnterprise`. If it is unset the script writes 1 but
runs visit **2** itself, an apparent developer leftover.

| Visit | On this deck |
|---|---|
| 1 | Reached by turbolift once all five deck 8 and 7a steps are done. Walking onto the bridge (`triggerBridge`) plays `igm1-picard` with Picard and Tuvok; its end thread launches [`m3l1a-forever`](m3l1a-forever.md) and sets the mission number to 2. The bridge crew's lines in this visit are developer placeholders (on-screen text, not speech) |
| 2 (starts here) | Munro is placed on the bridge with only the tricorder. `igm2_debrief`: Picard, Tuvok, Telsia and a character named Katarina debrief the previous mission. Afterwards the ready-room door unlocks, Chell calls Munro on the comm, and the shuttle bay objective shows. The lift goes to [deck 7b](ent-deck7b.md) |
| 4 (starts here) | The lift is locked during `igm4_brief`, a briefing with Picard, Tuvok, Telsia and the Drull guests Kleeya, Krindo and Inigor. Afterwards the objective is to talk with Kleeya and the lift goes to [deck 7c](ent-deck7c.md). Telsia offers an optional branching conversation. The bridge is visited three more times in this visit, each arrival playing the next scene: at step 4, `igm4_attrex` (an Attrexian commander on the viewscreen), whose end changes level straight to deck 7b; at step 6, an exterior shot of the damaged USS Dallas (`Interlude4b`) and `igm4_protect` with Chell, after which the armory objective shows and the lift goes to [deck 8](ent-deck8.md); at step 10 (back from the grenade launcher lesson), an exterior shot (`Interlude4`) and `m6l1_idcap` (an Idryll rebel on the viewscreen), whose end launches [`m6l0-attack`](m6l0-attack.md) and sets the mission number to 6. See the open question below |
| 7 (starts here) | Munro starts in the ready room. Exterior shot of starbase K-7 (`Intro7`), then `igm7_ready` with Picard, Tuvok and Chell. Afterwards the brig objective shows and the lift goes to [deck 8](ent-deck8.md) |
| 8 | Reached by turbolift after sick bay. Walking into the observation lounge (`triggerObservation1`/`2`) plays a scripted briefing with Picard, Tuvok, Telsia and Kleeya. Telsia then calls, and the objective is to meet Telsia or Kleeya. Using the lift opens a branching dialogue: one answer sends the lift to [deck 11](ent-deck11.md) (Kleeya), the other to [deck 7c](ent-deck7c.md) (Telsia); the lift waits until a choice is made |
| 3, 5, 6 | Nothing: the visit scripts are empty stubs |

**Open question (visit 4 to 5).** [`ent-training_weap2`](ent-training_weap2.md) sets the visit 4
step counter to 10 and then the mission number to 5 before loading the bridge. The step-10 scene is
in the visit 4 script, which only runs when the number is 4; with 5 the bridge runs the empty visit 5
setup. Read literally, the player would be left here with no way on. How the shipped game reaches
`m6l0-attack` was not established.

**Optional conversations.** Bridge crew (Jacobs, Manaan, Johnson, Stratton), Picard and Tuvok can
be talked to in most visits; each use plays the next line of their per-visit dialogue function.

## Characters

| Character | TIKI | Visits |
|---|---|---|
| Picard | `char/starfleet_picard.tik` | 1, 2, 4, 7, 8 |
| Tuvok | `char/starfleet_tuvok.tik` | 1, 2, 4, 7, 8 |
| Telsia | `char/hazardteam_sf-telsia.tik` | 2, 4, 8 |
| Katarina | `char/starfleet_katarina.tik` | 2 (debrief) |
| Chell | `char/hazardteam_sf-chell.tik` | 4, 7 |
| Kleeya, Krindo, Inigor | `char/kleeya-noweapon.tik`, `krindo-noweapon.tik`, `inigor-noweapon.tik` | 4 (briefing); Kleeya also 8 |
| Barclay | `char/starfleet_barclay.tik` | 4 |
| Bridge crew | `char/starfleet_crew-male.tik`, `-female.tik`, `-male3.tik`, `-male4.tik` | Jacobs, Manaan, Stratton, Johnson |
| Munro stand-in | `char/hazardteam_sf-munro.tik` (`scriptmunro`) | Used in scripted scenes |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (1512, -4753, 0) | Its `thread` key runs `justLoadedDeckThread`, which loads the visit's objectives and checks whether the player just rode the lift. Visits 2, 4 and 7 warp the player elsewhere |
| Turbolifts | Two button archetypes (`elevatorButtonArchetype`, `elevatorButtonArchetype0`) | Destination chosen by the visit; see [ENTERPRISE.md](../ENTERPRISE.md#how-it-works) |
| Exit markers | `trigger_exit` `triggerExit` at (1512, -4751, 84) and (2392, -4752, 84) | Off at load, on when the script wants the player to leave |
| Level change | `triggerChangeLevel` | Map set by the turbolift script or a scene's end thread |
| Ready room | `readyRoomDoor` | Locked at load; unlocked after the opening scene of visits 2, 4 and 7. Locked during the visit 4 step-4 scene |
| Viewscreen | `viewscreenImage_*`, `viewscreenBackground_*`, `viewscreenActor_Krindo`, `portalViewscreen` | Shows the Attrexian command and Idryll bridge backgrounds in visit 4 |

No secret on this deck.

## ArenaVM status

- November 2026, real game loop, visit 1 (`scripts/drives/ent-deck8-visit1.drive`, by the lift
  from deck 7a): walking out of the lift into `triggerBridge` starts `igm1-picard`; skipped, its
  end thread completes `IGM1GoToBridge`, sets the mission number to 2 and changes level to
  `m3l1a-forever`. The bridge is then kept as it was left; in visit 2 the mission number it read
  on arriving has changed, so it is set up afresh (see ARENAVM.md, levels come back as they were
  left).
- November 2026, real game loop, visit 2 (`scripts/drives/ent-deck1-visit2.drive`, arriving from
  `m3l2-forever`): the debrief (skipped), Chell's call showing `IGM2GoToShuttleBay`, and the east
  turbolift to deck 7b.
- `--arena-visit-check ent-deck1_bridge` runs visit 2 (mission number unset). It stopped at 45 s
  with 15 triggers left and none visited, 24 threads waiting (those listed are turbolift button
  waits). The `igm2_debrief` cutscene is 72 s long (per the `--arena-script-check` trace) and holds
  the player longer than the check's 45-second idle limit.
- Nothing after the opening scene has been checked. Visit 4's Telsia conversation and visit 8's
  deck choice are branching dialogue, which now runs but hasn't been checked here.
- Viewscreens show what their camera sees (fixed December 2026; seen in m12-end and m6l0-attack, not yet here).

## Sources

Read from the player's own data at run time: the map's entities, the deck script and its per-visit
includes, `global/objectiveslist.txt` and the cutscene files. No dialogue or script bodies are
copied here.
