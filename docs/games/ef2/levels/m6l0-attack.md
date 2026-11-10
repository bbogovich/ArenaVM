# Mission 6 opening: the attack on the Enterprise (`m6l0-attack`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 1 of 5. See [Mission 6](mission-06.md) |
| Reached from | The fourth Enterprise visit (IGM 4): the bridge script `maps/igm4/ent-deck1_bridge-mission4.scr` changes level to `m6l0-attack` after its closing cutscene |
| Leads to | [`m6-deck8_redalert`](m6-deck8_redalert.md), when the cinematic ends or is skipped |
| Script | `maps/m6l0-attack.scr`, with `global_common`, `global_math` and `global_cinematicFX` |
| ArenaVM status | Runs as a cinematic. The level change to `m6-deck8_redalert` has not been observed by a check. |

## How the mission is entered

`maps/igm4/holodeck_IGM4.scr` names `m6-deck1_bridge`, but only inside a block that is commented
out; no pak has a map of that name. What runs instead is in `maps/igm4/ent-deck1_bridge-mission4.scr`
(included by `ent-deck1_bridge.scr`): when the IGM 4 room counter `game.checkEntMission4RoomsVisited`
reaches 10, the bridge plays `cinematicPreludeToAttackIGM4` (armature cinematic `m6l1_idcap`, an
Idryll captain on the viewscreen). Its end thread sets `game.globalMissionEnterprise` to 6 and fires
a spawned `trigger_changelevel` (`triggerDeck8RedAlert`) whose map is `m6l0-attack`.

## What happens

The level is a non-interactive cutscene (thread `cinematicMain`). The player is hidden for its
whole length. Two script cameras, `cam1` and `cam2`, cut between about 35 shots:

1. In the transporter room the Hazard Team (Korban, Chang, Jurot, Munro) steps onto the pad and the
   technician lowers the shields to beam them out.
2. An Idryll capital ship closes in and fires torpedoes while the shields are down
   (`cinematicMain_FireTorpedo*`, `_Torpedo*Path*`, `_ImpactTorpedo1..5`).
3. Hits shake the transporter room, the bridge and main engineering. Armature cinematics
   `m6l0-transporter`, `m6l0-bridge-A`, `m6l0-bridge-B` and `m6l0-engineering` play the crew's
   reactions; the hallway swaps to its damaged version (`hallwayPostRedAlert`); the Enterprise
   drifts (`cinematicMain_EnterpriseDrift`); Barclay runs through an exploding engineering.
4. On the bridge, the crew reports engines and weapons out. Krindo, the Idryll leader, hails the
   ship, says he is taking revenge for an earlier loss, and announces a boarding party.
5. Picard orders Munro to the bridge and asks him to bring a rifle.

`cinematicMain` ends by starting `cinematicMain_Skipthread`, which spawns a `trigger_changelevel`
(`trigger_endlevel`) to `m6-deck8_redalert` and fires it. Skipping jumps to the same thread.

The waits in `cinematicMain` add up to about 101 seconds, plus 13 waits for dialogue, so the scene
runs close to two minutes.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Munro, Korban, Chang, Jurot | `char/hazardteam_munro.tik`, `_kourban`, `_chang`, `_jurot` | On the transporter pad |
| Picard, Tuvok | `char/starfleet_picard.tik`, `char/starfleet_tuvok.tik` | Bridge |
| Bridge and transporter crew | `char/starfleet_crew-*.tik` (`ops`, `ops2`, `johnson`, `jacobs`, `manaan`, `dorchev`) | Bridge, transporter room |
| Barclay | `barclay` (`char/starfleet_crew-male.tik`) | Engineering shots |
| Krindo | `char/krindo-noweapon.tik` | Placed in the map for the viewscreen shots |

No enemies, no player control.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematicMain_Skipthread` | Spawns `trigger_endlevel` with map `m6-deck8_redalert` and fires it |

No triggers, secrets or collectibles in the entity lump.

## ArenaVM status

- `--arena-script-check` (90 s run): the cinematic starts and cues its cameras; the first armature
  cinematic plays at about 40 s with the bridge crew's `cin-m6l0-bridge-a-*` clips.
- `--arena-visit-check m6l0-attack` (a staged check, not a play-through) stopped at 45 s with no
  triggers and `cinematicMain` still waiting on a timer. The check gives up after 45 s without new
  progress, which is shorter than this scene, so the level change was not reached.
- `canshakecamera`, `locatecamera`, `target` and `watch` are counted as not implemented, so camera
  shake and some camera aiming are missing.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script, the IGM 4
scripts and the dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
