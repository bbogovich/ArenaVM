# Mission 2 opening: Voyager's return (`m2l0-sfa`)

| | |
|---|---|
| Part of | Mission 2 (Starfleet Academy), level 1 of 3. See [Mission 2](mission-02.md) |
| Reached from | [`m1l3-borg_boss`](m1l3-borg_boss.md), at the end of mission 1 |
| Leads to | [`m2l1-sfa`](m2l1-sfa.md), when the closing cinematic ends |
| Script | `maps/m2l0-sfa.scr`, with `maps/global_scripts/global_cinematicFX.scr` |
| ArenaVM status | Played in the real loop to `m2l1-sfa` by skipping both scenes (`scripts/drives/ef2/m2l0-sfa.drive`, November 2026). |

## What happens

The level is a non-interactive cutscene in two parts. The player is never released.

**Space scene** (thread `cinematicMain`, about 79 seconds). Script cameras `cam1` to `cam4` cut
between shots:

1. A Borg transwarp conduit opens (`conduitPortal`, `fx/fx-portal-borgsphere.tik`).
2. Voyager fires on a large Borg scanner structure, which comes apart arm by arm
   (`scannerBlow`, the `brushScanner_Arm*` brushes and `spawnScanner_*` effects).
3. A Starfleet fleet arrives (`fleetFollowPaths`; Akira, Constitution, Galaxy, Nebula, Ambassador
   and Excelsior class models).
4. A Voyager in the conduit tunnel heads out, a Borg sphere flies in behind it, and Voyager's
   torpedo destroys the sphere (`starshipBorg_FlyIn`, `photonVoyagerTunnel_Fire`,
   `photonPullOut_Fire`, `blowBorgSphere_FlyVoyager`). The script suggests this is Voyager's
   return to the Alpha Quadrant.

**Academy scene** (`cinematicArm_Functionary_Start`). The sky switches to the Academy sky
(`skySFA`), and two armature cinematics play back to back, both from the `m2l1-opening` origin:
`cins/m2l1-sf_acadamy.cin`, then `cins/m2l1-sf_acadamy2.cin`. In them Stemmons, a Starfleet
functionary, debriefs the Hazard Team and splits it up, with Munro posted to teach at
the Academy. When the second part ends, `cinematicArm_Functionary_Skipthread` fades out and
spawns a `trigger_changelevel` to `m2l1-sfa`.

Pressing skip during the space scene jumps to the Academy scene (`cinematicMain_Skipthread`);
skipping the Academy scene goes straight to the level change.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Munro | `char/hazardteam_sf-munro.tik` | Academy cinematic only |
| Telsia, Chell, Chang | `char/hazardteam_sf-telsia.tik`, `-chell.tik`, `-chang.tik` | Academy cinematic only |
| Stemmons | `char/starfleet_functionary.tik` | Academy cinematic only |

The characters come from the `.cin` files; none are placed in the map. No enemies, no player
control.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematicArm_Functionary_Skipthread` | Spawns `trigger_endlevel` with map `m2l1-sfa` and fires it |
| Trigger | `trigger_once` at (7072, -864, -1248), thread `photonPullOut_Explosion` | Sets off a run of explosion effects in front of the camera. It appears to be placed in the torpedo's flight path rather than for the player |

No secrets or collectibles in the entity lump.

## ArenaVM status

- November 2026, real game loop (`scripts/drives/ef2/m2l0-sfa.drive`, entered from `m1l3`'s drive):
  skipping the space scene starts the Academy scene, and skipping that changes level to
  `m2l1-sfa`.
- `--arena-script-check` (90 s run, with `ARENAVM_TRACE`): the space scene runs and cues its
  cameras; the first Academy cinematic starts at 79 s with its five actors (`armmunro`,
  `armtelsia`, `armchell`, `armchang`, `armstemmons`) and is still playing at 90 s (its length is
  61 s). The level change was not reached in that time.
- `--arena-visit-check m2l0-sfa` (a staged check, not a play-through) stopped at 45 s with one
  trigger left (`photonPullOut_Explosion`) and `cinematicMain` still waiting on a timer. The check
  is not suited to a level with no player movement.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script, the `.cin`
files, and the dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
