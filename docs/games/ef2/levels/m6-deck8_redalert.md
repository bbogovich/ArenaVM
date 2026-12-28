# Mission 6: Deck 8 under attack (`m6-deck8_redalert`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 2 of 5. See [Mission 6](mission-06.md) |
| Reached from | [`m6l0-attack`](m6l0-attack.md) |
| Leads to | [`m6-deck16_engineering`](m6-deck16_engineering.md), from the Jefferies tube behind sickbay |
| Script | `maps/m6-deck8_redalert.scr`, with `global_tricorderMod`, `global_archetype` and `maps/m6/m6-idrylldialog.scr` |
| ArenaVM status | Played from start to exit by a recorded route with a player who can die (4 of 4, 26 December 2026); it now stops at Tuvok's door. See below. |

## What happens

Munro starts in the transporter room. The Hazard Team runs out to separate posts (Korban is warped
to the cargo bay, Jurot to sickbay, Chang is removed) and the two transporter technicians take
cover with rifles. Objectives come from `m6-deck8`: **RepelInvaders**, then **AssistKorban**.
A computer voice keeps announcing breaches around the ship.

The deck has these set pieces, roughly in the order the layout suggests:

1. **First hallway.** Leaving the transporter room, panels explode (`explosion1_go`) and two Idryll
   beam in. Further on a hull breach opens (`explosion2_go`): a suction volume (`hallsucker`, then
   the lethal `deathsucker`) pulls toward space until a forcefield closes it
   (`explosion2_forcefieldOn`). Idryll caught behind it are killed.
2. **Tuvok's hallway** (`tuvokIntro`). Tuvok and a crewman are pinned down by two Idryll. Tuvok locks
   the door (`tuvokDoor`) and asks for help. Each of the two Idryll beams in a replacement when it
   dies; when both replacements are dead, Tuvok opens a Jefferies tube hatch and unlocks the door
   (`tuvokSeqDone`).
3. **Cargo bay with Korban** (`seqMainCargoBay_Start`). Korban fights at the floor; snipers beam onto
   the east and west catwalks; three more Idryll beam onto the floor one after another, then a group
   at the top of the ladder. When all are dead, Korban runs to a panel, raises forcefields around the
   catwalks, completes **AssistKorban** and opens his Jefferies tube (`korban_jtubedoor`). A
   tricorder modulation puzzle (`cargobayPanelGo`, `cargobayPanelPuzzle`) is defined but nothing
   calls it.
4. **Armoury and sickbay hallway** (`armoryEntry`). Jurot calls for help: **AssistJurot** gets a
   three-minute HUD timer (`m6-jurot-timer`); if it runs out the mission fails with `JurotKilled`.
   Entering sickbay stops the timer (`seqSickbay_wave2`). Three waves of two Idryll beam in;
   after the last, Jurot completes **AssistJurot**, Chell calls Munro to engineering
   (**GetToEngineering**), and Jurot opens the sickbay Jefferies tube door.
5. **Exit.** In the tube, the trigger for `seqSickbay_EndLevel` changes level.

Other hazards: a plasma leak in a Jefferies tube (`startBlinkyPlasma`, `blinkyplasma_trigger`), a
tube that blows out (`jtube_blowout`), and constant ambient shaking and impact sounds
(`ambientDamageLoop`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Korban | `char/hazardteam_kourban.tik` | Cargo bay fight |
| Jurot | `char/hazardteam_jurot.tik` | Sickbay fight; her death fails the mission |
| Tuvok | `char/starfleet_tuvok-m6-comprifle.tik` | Hallway, immortal |
| Chell | `char/hazardteam_chell.tik` | Speaks at the end of the sickbay fight |
| Transporter technicians | `char/starfleet_crew-male2.tik`, `-female2.tik` | Take cover in the transporter room |
| Red-shirt crew | `char/hazardteam_M6-redshirt-comprifle-*.tik` | Background |

Enemies: Idryll boarders, `char/idryll-m6-rebel-{rifle,pistol}-{shield,noshield}-*.tik` and
`char/idryll-m6-elite-rifle-shield-*.tik`. Most arrive by transporter from `func_spawn` spawners.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_once` at (-10798, -1432, 40), thread `seqSickbay_EndLevel` | Spawns a `trigger_changelevel` to `m6-deck16_engineering`. A `trigger_exit` at (-11016, -1452, 40) marks the area |
| Mission failure | `jurotTimer` | Three minutes from Jurot's second call; `missionfailed( "JurotKilled" )` |
| Secret 1 | `trigger_once` at (-11404, 1234, 50), thread `seqsecret1` | Shows golden starship `secret_star1` (`secret_goldenstarship_rom-warbird`) |
| Secret 2 | `trigger_use` `trigger_use_secret2` at (-12196, 128, 76), thread `seqsecret2` | Beams away a stack of crates and beams in golden starship `secret2_starshipshow` (`secret_goldenstarship_constitution`) |
| Locked doors | Several `trigger_use`, thread `inaccessible_sound` | Locked-door sound only |

## ArenaVM status

- `scripts/drives/ef2/m6-deck8_redalert.drive` plays the level from the transporter room to main engineering through the
  real loop, with a player who can die (26 December 2026, 4 of 4). All four
  objectives are shown, and **AssistKorban** and **AssistJurot** completed. It hasn't been played by hand.
- **What it takes to live.** Fight the cargo bay from the corridor before it, where neither catwalk sniper sees the
  player. Use the health and energy consoles on the catwalk, (-11053, 1920) and (-11101, 1920), and in Tuvok's
  hallway, (-12788, 34) and (-12788, -166). The assault rifle still runs dry by the sickbay: change to another gun, but not the hand phaser. The corridor there takes about 60 health.
- Every attacker in the sickbay hall must fall, the hall guard at (-11953, -874) too, or Jurot's door stays shut.
- Korban opens his tube, Tuvok his door and Jurot hers once their attackers are dead. The doors then need Use.
- One of Tuvok's second pair killed as he beams in, before the script has named his death thread, is counted all the
  same (see `KNOWN_ISSUES.md`).
- **Open:** the recorded route now stops in Tuvok's doorway after he has unlocked the door (see `KNOWN_ISSUES.md`).
- The plasma leak in Korban's tube, at (-11644, 485), costs a player who doesn't time it about 60 health. It starts
  as the player nears it and pulses: off for 1 s, 2 s, then 4 s. (-11640, 528) is clear of it, and the 4 s gap is
  long enough to drop through.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
