# The ending (`m12-end`)

| | |
|---|---|
| Part of | [Mission 12](mission-12.md), the ending, 1 of 2 |
| Reached from | [`m11l3b-drull_ruins3_boss`](m11l3b-drull_ruins3_boss.md), after the final boss |
| Leads to | [`credits`](credits.md), through the console command `map credits` sent by the script (`stuffcmd`), not a `trigger_changelevel` |
| Script | `maps/m12-end.scr`, with `global_common.scr`, `global_math.scr`, `global_acceleratedMovement.scr` |
| ArenaVM status | The first scene plays; the staged check stops part way through it. Viewscreens showing another camera stay black. Not watched through by hand. |

## What happens

No play: the level is a chain of scenes on the Enterprise (the map appears to be built from the bridge deck, with its triggers left in)
and outside it. The player is frozen throughout.

1. `.cin` `m12-end` (about 96 s): Munro, Picard, Tuvok and bridge crew; a Romulan commander
   (`armRomgeneral`, scaled 5×) appears for the viewscreen.
2. Exterior shots: two warbirds turn away and fade out, then the Enterprise departs
   (`m12_Depart_Shot1/2`).
3. `.cin` `m12-end-2nd`: a larger cast, including the Hazard Team (Chang, Chell, Jurot, Korban),
   Katarina, Picard and Tuvok.
4. One of two closing scenes, chosen by the relationship scores the game kept since mission 2:
   `end_kleeya` if `game.globalKleeyaChoice` is at least `game.globalTelsiaChoice`, otherwise
   `end_telsia`. A tie, including neither ever being scored, gives Kleeya's. A "none" score
   (`game.globalNoneChoice`) is read but its ending is commented out.
5. A last exterior shot: the Enterprise jumps to warp. Seven copies of the ship with falling alpha
   (`enterprise1..7`) move off in sequence to draw the stretch, and a warp flash fires.
6. The script sends `map credits`.

Skipping the first scene jumps straight to the warp shot (step 5), so the Kleeya/Telsia scene is
skipped too.

The scores are added to by `globalCommon_LoveChoice_Kleeya/Telsia/None`, called from
conversation choices in `m2l1-sfa` and the Enterprise visits (`igm3`, `igm4`, `igm6`, `igm8`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Munro, Picard, Tuvok, crew | `char/hazardteam_sf-munro.tik`, `char/starfleet_picard.tik`, `char/starfleet_tuvok.tik`, `starfleet_crew-male3/4` | `.cin` actors |
| Romulan commander | `char/romulan_stx-commander.tik` | `.cin` actor `armRomgeneral`; also placed as `romulanCommander` |
| Hazard Team, Katarina | `hazardteam_sf-*`, `starfleet_katarina.tik` | `m12-end-2nd` actors |
| Kleeya or Telsia | `char/kleeya-noweapon.tik`, `char/hazardteam_telsia.tik` | Closing scene, one of the two |
| Krindo, Kleeya | placed (`krindo` scaled 5×, `kleeya`) | Left over from the bridge map's viewscreen set; not used by this script |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `cinematicArm_EndChoice_ArmEnd` | `stuffcmd("map credits")`. A commented-out `trigger_changelevel` to `credits` is left in the script |
| Viewscreen | `portal_surface` `portalViewscreen`, target `portalCam_Krindo` | A portal camera view, left from the bridge deck |
| Leftovers | `triggerObservation2/3`, holodeck door triggers, `triggerLockedDoor0` | From the bridge deck. `threadLockedDoor` is not defined in this script |

No secrets.

## ArenaVM status

- `--arena-visit-check m12-end` (a staged check that moves the player trigger to trigger, not a
  play-through): walks into one leftover trigger at 0.1 s, then stops at 45 s with 4 triggers
  left and no threads waiting. The first scene is 96 s long and ends through its end thread, so
  nothing is waiting; the check's 45 s limit ran out mid-scene.
- Script-check trace: the `m12-end` `.cin` plays from about 1 s and is at 85 s of 96 when the
  90 s run ends. In that trace the placed `romulanCommander` actor goes into a combat state
  (`COMBAT/MELEE_COMBAT_RETREAT`) with an enemy set. It should probably be inert; this was not
  looked into.
- Viewscreens that show another camera stay black (see
  [ARENAVM.md](../../../../ARENAVM.md#known-gaps)), so the viewscreen here won't show its view.
- The visit check doesn't act on `stuffcmd`, so it can't show the move to `credits`. The game
  window does: it runs `map <name>` from a script's `stuffcmd` (read from ArenaVM's source,
  `src/arena/viewer.rs`); not watched through.
- ArenaVM doesn't run branching dialogue, so the relationship scores are probably never added
  to, and the Kleeya scene would play. Inferred from the scripts; not run.

## Sources

Read from the player's own data at run time: the map's entities, the level script, the `.cin`
files' cast lists, and the dialogue text under `loc/eng/`. No dialogue or script bodies are
copied here.
