# Starfleet Academy campus (`m2l1-sfa`)

| | |
|---|---|
| Part of | Mission 2 (Starfleet Academy), level 2 of 3. See [Mission 2](mission-02.md) |
| Reached from | [`m2l0-sfa`](m2l0-sfa.md), after its closing cinematic |
| Leads to | [`m2l2-sfa`](m2l2-sfa.md), after the Telsia scene at the end |
| Script | `maps/m2l1-sfa.scr`, with `maps/m2/m2l1_dialog.scr`, `maps/m2/m2_turbolift.scr` and `maps/m2/m2_objectiveFinder.scr` |
| ArenaVM status | Played in the real loop to `m2l2-sfa` (`scripts/drives/ef2/m2l1-sfa.drive`, November 2026). |

## What happens

A walking level with no combat. Munro, now an Academy instructor, moves between the main building,
the courtyard and the lecture hall building, running errands. Cadets, teachers and officials stand,
talk and use datapads around the campus, and a PA system (`computerPASystem`) plays random
announcements every 15 to 31 seconds while the player is outside.

The script runs the story in this order:

1. **Outside Stemmons' office.** The level opens on the top floor of the main building, next to the
   office of Stemmons. Telsia, Chell and Chang talk among themselves about the team being broken up
   (`conversationHazardTeam`).
2. **A visitor.** When the conversation ends, Telsia leaves in the `MainBuildingRight` lift and
   `computerHaveVisitor` runs: the computer pages Munro, that lift unlocks, and `MeetVisitor` is
   shown. If the player leaves first, one of the two `triggerRemoveHazardTeam` triggers on the
   ground floor cuts the conversation short, removes Chang and Chell, and runs the same page.
3. **Tuvok.** A `trigger_once` at the main entrance (-3328, 1248, 2) runs `cinematicMeetVisitor`, a
   scripted scene with Tuvok. Afterwards Tuvok leaves (`gameTuvokDeparts`) and the computer sends
   Munro to the headmaster (`GoToHeadmaster`).
4. **Broken turbolift.** Entering the lecture hall lift area fires `gameTurboLift_Blow`
   (-672, -4500, 66): the lift breaks and locks, and `RepairLift` is shown. Porter, a crew member,
   walks to the lift and asks for a phase inverter (`GetInverter`).
5. **Maintenance office.** The inverter is in a locked maintenance office. Trying its door shows
   `UnlockMaintenanceOffice`; using Harry, another crew member, unlocks it. The player picks up the
   inverter (`triggerGamePickupPhaseInverter`), takes it back, and uses Porter, who repairs the lift
   (`gamePorterFixLift`). `RepairLift` completes.
6. **Headmaster.** Upstairs in the lecture hall building, the trigger at (-832, 5674, 1248) runs
   `gameMeetHeadmaster`: a short exchange, and `GoToHeadmaster` completes.
7. **Telsia.** The next trigger (`triggerGameMeetTelsia`) has Telsia call Munro to the courtyard
   (`MeetTelsia`). Using her starts the `m2l1-telsia` cinematic, which ends in a three-way dialogue
   choice (`branchdialog munro_telsia_career`). Each choice plays its own short cinematic
   (`m2l1-telsia-t1` to `-t3`); the second also records a romance choice for Telsia
   (`globalCommon_LoveChoice_Telsia`), the third clears it (`globalCommon_LoveChoice_None`). All
   three end in `cinematicArm_MeetTelsia_ArmEnd`, which changes level to `m2l2-sfa`.

### Turbolifts and the objective marker

`m2_turbolift.scr` runs three lifts: `MainBuildingRight` (locked until the visitor page),
`MainBuildingLeft` and `MainLectureHall`. A `*_Call` trigger summons the cab and a `*_CabPanel`
use trigger sends it; the script moves the cab and warps the player with it to the other floor.

`m2_objectiveFinder.scr` decides where the objective blip on the tricorder points. The
`waypoint*` triggers record which area the player is in (main building, outside, lecture hall), and
when the objective is in another area the blip points at the way there instead.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Telsia | `char/hazardteam_sf-telsia.tik` | Talks at the start; the closing scene |
| Chell, Chang | `char/hazardteam_sf-chell.tik`, `char/hazardteam_sf-chang.tik` | Talk at the start, removed when the player leaves the floor |
| Stemmons | `char/starfleet_functionary.tik` | In his office |
| Tuvok | `char/starfleet_tuvok.tik` | The visitor |
| Headmaster | `char/starfleet_official-female3.tik` (`headmaster`) | Gives Munro his assignment |
| Porter | `char/starfleet_crew-male6.tik` (`porter`) | Repairs the lift |
| Harry | `char/starfleet_crew-male.tik` (`harry`) | Unlocks the maintenance office |
| Munro | `char/hazardteam_sf-munro.tik` | Placed for the Tuvok scene; the player model is set to `models/char/munro_sf.tik` |
| Campus crowd | `char/starfleet_cadet-*`, `starfleet_teacher-*`, `starfleet_official-*` | Ambient, some with +use dialogue from `m2l1_dialog.scr` |

No enemies. The loadout (`globalLoadout_AssignWeapons("m2l1_sfa")`) gives only the Voyager
tricorder and takes the Voyager weapons away.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematicArm_MeetTelsia_ArmEnd` | Spawns `trigger_endlevel` with map `m2l2-sfa`. Reached only through a dialogue choice in the Telsia scene |
| `trigger_exit` | `triggerExit` at (-2880, -3072, -60) | Made triggerable by `gameMeetTelsia`; it does not change level itself |
| Locked doors | Several `commonAccessDenied` triggers | Play a refusal sound |
| Maintenance office | `gameMaintenanceDoor_Open` use triggers | Locked until Harry opens it |

No `trigger_secret` or golden starship collectible in the entity lump.

## ArenaVM status

- November 2026, real game loop (`ARENAVM_CHOICE=1 ARENAVM_DRIVE=@scripts/drives/ef2/m2l1-sfa.drive`):
  the opening conversation, the visitor page, the right-hand lift down, the Tuvok scene
  (skipped), the lecture hall lift up, the headmaster, Telsia's call, the lift down, and
  Telsia in the courtyard; choice 1 runs `careerOption1` and the level changes to `m2l2-sfa`.
  The turbolifts needed four engine fixes: map `uservar` keys read by `getfloatvar`/
  `getstringvar` (the doors' directions), trigger volumes that follow a bound panel, vector
  components read as `vec_x`, and script origins that start at their map angles with bound
  cabs turning (and colliding) with them.
- The broken-turbolift errand (Porter, Harry, the phase inverter) is switched off by the
  script itself: `triggerGameTurboLift_Blow` and `triggerGamePickupPhaseInverter` are made
  untriggerable at load and nothing makes them triggerable again, so the lecture hall lift just
  works, as it does here.
- `--arena-visit-check m2l1-sfa` (a staged check that moves the player trigger to trigger, not a
  play-through, and not in story order) stopped at 69 s with 30 triggers left and 40 threads
  waiting. `MeetVisitor` and `MeetTelsia` were shown and `GoToHeadmaster` completed out of order.
  It stopped inside `cinematicMeetVisitor`, which was waiting for a line of dialogue to finish;
  the rest of the waiting threads are ambient animation loops.
- `--arena-script-check` with `ARENAVM_TRACE` (90 s, player standing): the opening conversation
  runs with walking and gestures, Telsia hides as scripted, nothing is aimed at absent entities.
  The +use conversations (`dialog`, `setdialogmode`) are left for later phases.
- **The exit is not checked yet.** `branchdialog` now runs (shown on `ent-deck11` and `m8l2a`), so
  the Telsia choice should call one of the three threads that lead to the level change. With
  `ARENAVM_CHOICE=2` the staged check still stopped at 144 s, before the Telsia scene, with 28
  triggers left.

## Sources

Read from the player's own data at run time: the map's entities, the level script and its
includes, the `.cin` files, and the dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
