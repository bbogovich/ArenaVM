# Testing

Every automated check, the hooks that let a check drive the game without hands, and the gate that
runs what must pass. In the commands, `arenavm` is `target/release/arenavm` and `<discs>` is the
folder holding the player's EF2 data.

**Items.** Realizes the gate and boundary check of A-GEN-009; implements R-GEN-001 (C3).

**Known debt.** Some requirements are only checked by hand (#28). `vio health` prints the current code signals (large files, duplication, markers).

## The gate

`scripts/check.sh` is the project's one quality gate. A change is not done until it passes.

```mermaid
flowchart TD
    B["cargo build --release --all-targets"] --> P["run side by side,<br/>each with its own home and log"]
    P --> U["cargo test --release"]
    P --> N["tools/test_check_boundaries.py,<br/>then tools/check_boundaries.py"]
    P --> G["tools/test_check_names.py,<br/>then tools/check_names.py<br/>(data of all three games)"]
    P --> S["tools/test_check.py,<br/>tools/test_build_bundle.py"]
    P --> D["EF2 data (ARENAVM_EF2):<br/>--arena-check, --arena-save-check"]
    P --> F["EF2 data: ARENAVM_VISIT_FIGHT=1 --arena-visit-check<br/>ent-training1 to 4, m0-intro, credits<br/>last line must say 'reached its exit'"]
    P --> A["Alice data (ARENAVM_ALICE):<br/>--validate-all, last line starts PASS,<br/>and the quick headless checks (tools/alice_checks.py)"]
    P --> E["Elite Force data (ARENAVM_EF1):<br/>--arena-check, --arena-walk-check<br/>(all 104 maps),<br/>--arena-level-script-check<br/>(1918 of 1918 scripts,<br/>122 of 125 kinds of characters),<br/>tools/ef_level_order.py<br/>(45 levels in order)"]
    U --> K["all ok: checks: passed"]
    N --> K
    G --> K
    S --> K
    D --> K
    F --> K
    A --> K
    E --> K
```

```sh
sh scripts/check.sh
```

It looks for the games in `../games` beside the repository
([the default folders](build/setup.md#game-data-for-checks)). To use another copy, name its folder:

```sh
ARENAVM_ALICE="$HOME/Games/Alice/bin/base" sh scripts/check.sh
```

A default folder that isn't there is skipped with a line saying so. A named one that isn't there
fails the gate before it builds, with the variable and the folder in the message. A relative name is
taken from the folder you start the gate in. The script turns every data folder into a full path,
because each game check runs with `ARENAVM_HOME` set and the engine moves its working folder there
(`platform::init_working_dir`) before it opens the data. `tools/test_check.py` checks this in the
gate's `gate` part: it runs a copy of the script on a small stand-in engine and needs no game data.

Since `073fef4` the gate builds once and runs its checks side by side; before, it ran them one
after another. Each check has its own `ARENAVM_HOME` and a log in `target/check/`; a failed one
prints the end of its log. The Alice check runs by default since `1913af0` (`../games/Alice1/bin/base`), and the first Elite
Force's maps are checked since `8a9744c` (default `../games/EliteForce/gog/BaseEF`). Since issue #6 the
gate also walks them and fails unless all 104 give the player footing where the map begins
(R-EF-002; 101 until #48). Since issue #9 it also reads every compiled level script of the game and fails unless all
1,918 are read whole (R-EF-004). Since issue #45 `tools/ef_level_order.py` follows the campaign's exits in the data
from `borg1` and fails unless they lead, level by level, to `voy20` (R-EF-009). The script
sets `ARENAVM_BACKGROUND=1`, so no game window comes up over your own.

`grep -rh '#\[test\]' src | wc -l` counts the unit tests. For what a change was checked with,
read its commit message on the code branch.

Elite Force's weapons have a census of the real tables, which the gate doesn't run:
`ARENAVM_EF_DATA=<BaseEF> cargo test real_tables -- --ignored`. The drive
`scripts/drives/ef/firing-range.drive` fires and restocks in play, and `armoury.drive` beside it
takes weapons off a rack by touch (R-EF-007, #43).

The level script check also makes every kind of character the maps place, once, from the game's lists, and names
what is missing (R-EF-006, #42): 122 of 125 are whole, and the other three hang a knife on a tag their legs don't have. Unit tests in `src/arena/script/figures.rs`, `src/games/ef1/people.rs` and
`level.rs` cover standing, walking round a wall, harm, the lists, and characters that are called, sent
somewhere and saved.

### Survey of Elite Force's scripts

`src/games/ef1/survey_tests.rs` opens every map, sets off its triggers and scripts one after another and writes down each command that
ran, how often and when first, and what still waits at the end (issue #104). It takes minutes, so the gate leaves it out:
`ARENAVM_SURVEY=<BaseEF> ARENAVM_SURVEY_OUT=<file> cargo test --release survey_of_scripts -- --ignored`. `ARENAVM_SURVEY_MAPS` names a few maps,
`ARENAVM_SURVEY_SEED` changes the random choices, `ARENAVM_SURVEY_APART=<seconds>` (8 by default) spaces the triggers so that a long scene is not cut into by the next, and `ARENAVM_SURVEY_SAVES=<seconds>` saves and loads every so often. Compare
the union of a few seeds before a change with the same after it. Since issue #107 the random choices of each step are begun anew from the seed and the
step's number, so one choice more or less changes nothing later, and a run with saves can be compared with one without. `ARENAVM_SURVEY_TWINS=<seconds>`
plays a copy, saved and read back every so often, beside the level, and writes only what the two do differently: `LOST` and `NEW` commands, and `STATE` for what
differs in the end. The survey isn't play: it cuts into long scenes, opens no doors, calls no lifts, and sets off by hand
those triggers too that aren't for the player. For issue #104, 131 maps and 3 seeds: 39,229 commands before, 39,169 after, and with the
triggers 120 s apart none lost in the four maps whose long scenes had been cut into. For issue #113, 104 maps and one seed: 39,491
lines before, 38,408 after. Most of what is gone was told to people nobody had called yet, which is lost in the game too: in play they are called first, but the
survey sets scripts off in its own order (in `forge3` Tuvok is told at 189 s and called at 209 s).

### Alice's checks and the `alice` stage

`tools/alice_checks.py` holds four lists of Alice checks: quick (83, headless, run with the everyday
gate, 30 to 50 s beside the other jobs), slow (29) and windowed (88), which only
`sh scripts/check.sh alice` runs, and known to fail on macOS (57), which neither stage runs. Both
stages print how many are known to fail. A word in a list is one check (a `--` flag without the
dashes); `+` chains steps that share one home folder, as a save written and then read does. Four run
at once, each with its own `ARENAVM_HOME` and a log in `target/check/alice/`, with a limit of 900 s.
The `alice` stage needs Alice's data and fails without it. The campaign route check is pinned at its
documented frontier with `--campaign-expect`. The last lines of every failing check are in
`docs/games/alice/VALIDATION.md` on the code branch.

Until issue #31 the list of failures held 14 checks that had passed before the fork. The 57 now in
it fail in the same way on a build of Looking Glass's last commit, which `VALIDATION.md` records. Two of
them, `jlair1-traversal-check` and `school-return-check`, passed only while Elite Force II's 0.001
allowance at a face reached Alice. When one of her checks starts to fail, run it on such a build
before calling it known.

```sh
sh scripts/check.sh alice
```

`tools/alice_hashes.py record|compare <arenavm> <data> <file>` keeps the `HASH` lines of
`--registry-check`, so that a move of code can be compared before and after (R-GEN-003). The file
comes from game data: keep it outside the repository.

## Shared code names no game

The gate's `boundaries` part (R-GEN-001, F-GEN-1) needs no game data. `tools/check_boundaries.py`
(Python standard library only) reads every Rust file of the crate outside `src/games/`: `build.rs`,
`src/`, and `tests/`, `examples/` or `benches/` if they appear. Comments and text do not count. A
naming is:

- a path into a game's package (`games::alice`, `super::games::ef2`), or a member of a
  `use games::{…}` group;
- a particular `GameId::` variant, compared, matched or imported;
- a file path into a package (`#[path = "games/alice/…"]`, `include_str!`);
- a renaming or glob import of `games` or `GameId`.

The packages are read from the folders and modules of `src/games/`, so a new game is covered when
it is added. The one exception is the entry point: `src/main.rs` may call `games::<game>::run(`.
`src/games/mod.rs`, where the profiles and `GameId` are declared, is inside `src/games/` and not
read.

No shared file is excused (since #4): any naming fails the gate and prints its lines. A check or
test that needs one game's data or types belongs in that game's package, where it may use the
shared modules freely.

`tools/test_check_boundaries.py` (standard `unittest`, fixtures made on the fly, and the
repository's own files) runs first in the same part.

### No name of one game's data

The gate's `game-names` part (R-GEN-001, C1 and C2; since issue #34) finds what the boundary check
cannot: shared code that names one game's level, model, weapon, menu or entity without naming the
game. `tools/check_names.py` (Python standard library only) takes the text literals of shared code,
outside `src/games/` and test code, and looks them up in the three games' `.pk3` files: file names
and paths, model aliases, and entity names and classnames of the maps. A name that only one game
has is a finding. A plain word counts only when it names a map, a model, a menu or a weapon folder,
because ordinary words turn up everywhere in game data.

- `ALLOWED` holds the few names that are not the game's (a linker option, the script entry function
  `main`), each with its reason.
- An entry that no longer matches anything fails the check. There is no list of names still to
  move (since #35): any new find fails at once.

The part needs all three games' data. With any of them missing the comparison is skipped and says
so; the list is still checked against the code. Plain words that name an animation or a value are
not found, so a review still has to look for those.
`tools/test_check_names.py` runs first in the same part, on made-up data.

## Running the game without its window

`ARENAVM_BACKGROUND=1` (`src/background.rs`, macOS) plays in a window that is never put on screen,
has no Dock icon and never takes the keyboard. `ARENAVM_BACKGROUND=behind` puts it behind the
others, to be looked at. Frames are paced to 120 a second.

A background run also leaves the pointer alone, on every system (R-GEN-008, since issue #36): holding
it disconnects the real mouse from its pointer for the whole Mac, window or no window, and a level
entered without `--frames` used to do that. `grab_pointer` and `show_pointer` in `src/background.rs`
are the only calls that reach the window library's pointer functions, and do nothing in the
background; `MouseLook::update` also leaves the view where it is, so only a drive, the keys or a
controller turn it. A unit test there fails when any other file under `src/` or `macos/` names a
pointer function of the window library or of macOS. Use it with `--no-audio` for any
automated or unattended run:

```sh
ARENAVM_BACKGROUND=1 ARENAVM_DRIVE=@scripts/drives/ef2/ent-training1.drive \
  arenavm --data <discs> --no-audio --map ent-training1 --frames 200000
```

## Gate history

The paragraphs below are kept as a record of how earlier commits were checked, up to `2fc2c6c`.
For later commits, the commit messages on the code branch say what was run.

At `2fc2c6c` the gate's `cargo test` step passed 864 tests. `36bdad3`, `e19ae80`, `1863f06` and
`4abea66` record a gate pass in their messages, and `b3e5bbc` a pass with documentation only;
`eaeb098`, `7a16948`, `3d8aa2a`, `aa96a4e`, `11c70b1` and `2fc2c6c` record no gate run. They were
also checked in the real game loop: `36bdad3` by `m1l1a` to its exit
with the new step, and both `m1l1a` and `m1l1b` to their exits without `ARENAVM_AIM` (fresh home
folder, alone and four at once); `e19ae80` by the same 400-unit walk past Chang taking 2.1 s, not
6.8, with no climbing; `1863f06` by a save made 3 s into `m4l1b`'s opening lift ride (z 1275)
loading at the top (z 2112); `4abea66` by `m1l1a` to `m1l2c` into `m1l3` as one game (two runs)
and `m1l3` and `m2l0` into `m2l1`; `eaeb098` by the `m1l1a` drive still reaching `m1l1b`, the
drones now resting in their alcoves; `3d8aa2a` and `aa96a4e` name no run in their messages, but `KNOWN_ISSUES.md` records what
watching the drives showed: `m1l1a`'s shots on target once aimed and kept aimed, and Chang and
Munro carried down by the lift at a live window's frame rate; `11c70b1` by mission 1 as one game into `m1l3`, training 3 into training 4 and
`m3l1a` through `m3l1b`'s end; `2fc2c6c` by `m1l1a`'s lift scene, whose camera now follows the
stand-in ([drive routes](features/drive-routes.md), [sight and the cone of fire](features/sight.md),
[the player's stand-in](features/player-stand-in.md)).

**Correction.** Until this revision this page said the `m1l1a` and `m1l1b` drives stopped part way
at `a74249e`, a regression under investigation. They didn't regress: the runs that stopped had
`ARENAVM_AIM=1` set, which turns the view to the nearest enemy and fires only with one in its
sights, so the shots these routes aimed with `face` never landed (`36bdad3`). Run without it, as
their headers now say, both reach their exits on 0.9.5. See [drive routes](#drive-routes).

At `a74249e` (0.9.5) the gate was likewise unchanged. The engine commits `5e4bff7`, `ad05f01`, `e99c0bd` and `31d1730` record a gate pass in
their messages; `cb55b46`, `6eead51`, `5fd1a84`, `37f91fa`, `83c54d7`, `9c18211`, `082c2ca` and
`2bf6b77` record unit tests or real-loop checks and no gate run, and were merged in `bbf1629`, `e7d5ef8` and
`46c4db7`; `44f2e2d` and `35fee47` changed only notes and a route, and `a74249e` only the version.
They were also checked in the real game loop: `5e4bff7` by the cubby lurker coming out from the
bay save and the bay drive reaching the east walkway with no teleport (8 of 8 runs past the first
grate after the sweep fix, about 1 in 3 stalled before) ([push triggers](features/push-triggers.md),
[character clips and bodies](features/character-clips.md)); `ad05f01` by riding the cart to the
derail from the cart-puzzle save, then drives through the barricade and the `jimmyjuicer` door
into the weapon dude's scene; `cb55b46` by the phaser going from 10 back to 400 between fights and
the player no longer stuck on the weapon dude, from the escort save; `e99c0bd` by the player dying
when the decompression's 35 s run out, and the stop panel stopping the countdown; `2bf6b77` by a
drive from the weapons-locker save printing `the player died during [5] go -250 9600` and ending;
`31d1730` by the decompression from the escort save still reaching the stop panel and the `m1l1a`
drive no longer climbing Chang; `83c54d7` by a hand walk round Chang in `m1l1a` (never within 30
units of the player, 528 of 1307 frames before; no moving clip without motion, 60 of 274 sampled
frames before); `9c18211` by `borg_1_11` playing `working_idle` for 5 s at a time and `borg_1_22`
walking its loop through `forcefield_blue1`; `082c2ca` by captures 37 s into `m1l1a` before (four
weapons floating over the pads) and after (none); and `35fee47` by the `m4l1a` drive as two runs,
from the bay save to the weapon dude's scene and from there into `m4l1b` ([AI movement](features/ai-movement.md),
[drive routes](features/drive-routes.md)). `5fd1a84` and `6eead51` name no real-loop run in their
messages beyond their unit tests and what they describe. (`35fee47` also recorded the `m1l1a`
and `m1l1b` drives stopping part way; see the correction above.)

At `9da9435` (0.9.4) the gate was likewise unchanged. Each of `9060cfa`, `ece5ff1`, `1380a29`, `3e10cb3` and `38f7dc8` passed it;
`9da9435` changed only the version. They were also checked in the real game loop: `9060cfa` by
using `m3l2`'s transporter console from a save made outside the room, which played `m3l2-trans`
to its end thread (`RescueCrew` done, `RescueChell` shown); `ece5ff1` by one run of the whole
`m3l2` drive from the level start with `ARENAVM_AIM`, no teleports or god mode, to
`ent-deck1_bridge` with about 107 s of the 180 s timer left; `3e10cb3` by one run of the visit 2
drive, which completed `IGM2GoToShuttleBay` and `IGM2RepairShuttle` (about 21 s of the 80 s
countdown used) and loaded `m4l1a` ([scripted turns](features/scripted-turns.md)); and `38f7dc8`
by the bay lurkers coming down and being shot, the brace loop running to 348.8, and a regression
run from `m3l2`'s start save through visit 2 into `m4l1a` without a teleport
([characters left in the air](features/falling-characters.md)). `1380a29` was checked by unit
tests only: reaching `m6-exterior`'s stage 2 needs its stage 1 played ([turrets](features/turrets.md)).
At `04bf04d` (0.9.3) the gate was likewise unchanged. `ee84af6`, `4fb4bb2`, `7eb72a5` and `7f46d71` each passed it; `23839b1`, `006d78a`
and `8f0a71b` changed only drive routes and level notes, and `04bf04d` only the version. They
were also checked in the real game loop: `ee84af6` by `m3l1a`'s drive jumping the turbolift shaft
from the south room (z 0) to the north ledge (z 192) ([level gravity](features/gravity.md));
`4fb4bb2` by the airlock staying open and its clip no longer blocking the doorway; `23839b1` by
the whole `m3l1a` drive from its arrival save to `m3l1b`'s load; `006d78a` by the whole `m3l1b`
drive with `ARENAVM_AIM` to `m3l2`'s load, no step given up; `7eb72a5` by the player leaving
`m3l2`'s turbolift and reaching Franklin's scene (that characters give way was not seen in a
run); `8f0a71b` by the `m3l2` drive from its arrival save to the bridge; and `7f46d71` in
`m6-exterior` with teleports and `ARENAVM_GOD`, a check rather than a play-through, to the player
locked in the turret at the start of stage 2 ([turrets](features/turrets.md)). At `d4db4b4`
(0.9.2) the gate was likewise unchanged. `22fdee4` and `c0ccc52` each passed it; `0af9468` changed only docs and `d4db4b4` only
the version. They were also checked in the real game loop: `22fdee4` by running the `m2l2` drive
chained into `ent-deck8` and the weapons lesson with no panic (the original crash did not
reproduce) and by `ARENAVM_CRASH_AT=3` on `ent-training1`, which wrote the report with a backtrace
and the state ([crash reports](features/crash-reports.md)); `c0ccc52` by `m2l2-sfa.drive`
followed by `ent-deck8-visit1.drive` in one run, no god mode, through the lesson, deck 7a and the
bridge into `m3l1a-forever` ([levels kept across level changes](features/kept-levels.md));
`0af9468` by three real-loop drives in `m3l1a` from its arrival save (`ARENAVM_LOAD`). At
`af83148` (0.9.1 plus three commits) the gate was likewise unchanged. Each of `5940b9d`, `574e002` and `af83148` passed it; `8b4af99`
changed only the version. They were also checked in the real game loop: the fire rate by counting
`npc shot` lines with `ARENAVM_TRACE_WEAPON` and `ARENAVM_GOD` (243 shots in 12 s before, 41
after, for `ent-training_weap1`'s engaged mercenary; about 9 shots a second before and 1.2 after
at `m2l2`'s barracks panel); the group and node changes with the lesson part of the visit 1 drive,
no god mode, to `ent-deck8` at 73 s; and `af83148` with the whole `m2l2` drive to `ent-deck8` at
454 s, no god mode ([enemy combat](features/enemy-combat.md)). At `f9a3fd6` the gate was likewise
unchanged. Each engine commit from `cda5733` to `c07ec7f` passed it (`ca64ba5` was
run with `2d3e1ae`'s change built in; `9b80be6`'s run noted the save check taking 37 s); the merge
`8f639c3` brings in `c07ec7f`, and `15e583d` and `f9a3fd6` changed only a route and docs. They
were also checked in the real game loop: lean, aim, holster and pause on `ent-training_weap1`
with `ARENAVM_PRESS`, captures and the weapon and feet traces; the turbolift, binding and
`waitforplayer` changes with the `m2l1`, `m2l2` and deck 8 drive routes; `level_ai` with
`ARENAVM_TRACE_SOUND` (no mercenary fire until 4.6 s, where there had been fire from 0 s); and the
expressions with a face trace of Chell in the `m1l1a` visit check and close-up captures of each
shape pinned with `ARENAVM_MORPH`. At `74c2911` (0.9.0) the gate was likewise unchanged.
Each of the engine commits from `3947729` to `bf08712` passed it (Alice included for `67f11ee`);
the merges `507db27` and `ff30b57` record that the gate passed on their branches. They were also
checked in the real game loop: the lift and teammate changes with the mission 1 drive routes
(`m1l1c`, `m1l1b`, `m1l2b`), night vision with captures in training 3's cave, the defaults with a
capture of the controls screen, the menu-model change with a capture. `b55f4df` and `a8a73cd`
changed only routes and docs, run in the real loop from `m1l1c` to `m2l1-sfa`; `74c2911`
changed only the version. At `0f63681` (0.8.9) the gate was likewise unchanged.
Each of `df6b579`, `8f87d91` and `8a7088c` passed it, Alice included; they were also checked in
the real game loop with the `m1l1a` and `m1l1b` drive routes, to their exits with no teleports and
no god mode. `2c72701` changed only docs and the `m1l1c` route (run to the top of the
end-of-hallway lift) and relied on the gate run at `8a7088c`; `0f63681` changed only the version.
Each of
`f8f4d3a` to `ce059f9` passed it (Alice included for `09d4e3d` and `3b6cc31`); they were also
checked in the real game loop with drive routes (training 1 and 3 with no teleport, the `m1l1a`
route with its `skip`) and, for `09d4e3d`, a capture of `ef2_minigame2`'s pickups. `9a95dae`
(`getstage`, `SnipeEnemy`) was checked only by the build and the gate: the script check's 90 s per
level reaches no stage change or sniper. `425d449` and `33c204b` each passed the gate too. `425d449` was also checked in the real game loop with the drive
routes below (training 1 to 3 to their next levels), a capture of `zoo1`'s captions, and the
visit check through mission 1; the gate runs none of these. The gate was likewise unchanged at `2419813` (0.8.8).
Each of `ff7879c` to `360c147` passed it (the save check included for `1bedc2a`); they were also
checked in the real game loop with the hooks below (`ARENAVM_TELEPORT`, `ARENAVM_USE`,
`ARENAVM_TRACE_SOUND`, `ARENAVM_WALK`, captures), which the gate doesn't run. Each of
`41bf7d0`, `17f8def`, `b03b4dd` and `ca3e78e` passed it; the weapon work was also checked in
the real game loop with the weapon hooks below, sound traces and captures. Each of the commits from `c5d0a79` to `0404192` passed it too;
the rendering changes were also checked by captures, and `8c969d5` and `daac0ba` by comparing
Alice skool1 captures before and after (byte-identical for the vendored macroquad change). Changes
under `vendor/macroquad` are built and tested by the gate like any other code, but nothing in it
measures speed: frame times are measured by hand with `ARENAVM_TRACE_FRAME`.

## Unit tests

```sh
cargo test --release
```

None of the unit tests needs game data.
Newer tests sit in the modules they test, so the table below names areas, not every test.

History up to `2fc2c6c` (864 passed then). The EF2 path (`src/arena`) had 154 of them
(at `2fc2c6c`: `e19ae80` added
`a_character_half_out_of_the_players_way_steps_clear_of_it`; `1863f06` added
`a_rider_is_carried_to_where_its_moving_platform_is_going` (gone since `73b7b3e`, which saves moves as they are); `eaeb098` added
`named_flags_come_from_every_command_that_sets_them` and
`the_cone_of_fire_is_five_degrees_either_side_within_its_range`; `7a16948` added
`volley_arguments_are_four_switches_in_order`, `pre_fire_comes_before_aiming_unless_only_aiming`
and `aiming_ends_only_with_a_clear_shot`; `aa96a4e` added
`a_character_placed_a_little_over_a_lift_rides_it_in_small_steps` and extended the work test (a
node with no wait worked for ever, `waitforanim` and the node threads); `2fc2c6c` added
`a_thing_that_requires_a_means_of_harm_ignores_the_rest`,
`the_field_of_view_is_75_degrees_either_side_flat` and
`a_statement_that_cant_be_read_is_left_out_and_the_rest_runs`, and extended a sight test with a
target behind, off to the side and too far; the others added none. At `a74249e`, 143 of 855: `5e4bff7` added `push_triggers_throw_toward_their_target_or_blow_along_their_angles`
and, outside `src/arena`, `player_clips_stop_the_player_and_monster_clips_stop_characters` and
`a_move_along_a_face_rounding_brings_closer_is_not_stopped` in `src/collision.rs`; `ad05f01` added
`a_bound_thing_turned_by_a_script_keeps_following_what_it_is_bound_to`; `6eead51` added
`a_frame_past_the_end_goes_off_as_the_clip_ends`, `a_clip_that_hands_on_to_itself_keeps_going_round`
and `a_puzzle_finds_its_item_by_kind_and_prefers_the_one_in_hand`; `5fd1a84` added
`a_widget_set_somewhere_moves_on_from_there`; `83c54d7` added
`a_follower_stops_at_the_player_rather_than_walking_into_them`,
`a_walker_held_up_stands_instead_of_walking_on_the_spot` and
`a_character_the_player_walks_into_steps_off_the_players_line`; `9c18211` added
`a_worker_plays_its_nodes_clip_there_and_a_patroller_does_not_stop_at_each_node` and, in
`src/collision.rs`, `a_player_clip_model_stops_the_player_and_lets_characters_through`; `082c2ca`
added `a_held_weapon_fades_with_its_holder_and_goes_with_it`; `cb55b46`, `e99c0bd`, `37f91fa`,
`2bf6b77`, `31d1730`, `35fee47` and `a74249e` added none. At `9da9435`, 132 of 841: `38f7dc8` added `a_character_left_in_the_air_falls_to_the_floor` and
`scripts_read_angles_from_0_to_360`; `3e10cb3` added `a_pitch_turn_is_about_the_entitys_own_axis`;
`1380a29` added `the_model_turns_to_where_the_view_looks` and
`a_vehicle_with_no_inventory_keeps_the_player_to_its_weapon`, and extended the vehicle-reading
test with `disableinventory`; `9060cfa`, `ece5ff1` and `9da9435` added none. At `04bf04d`, 127 of 836: `ee84af6` added `physicsvar_sets_the_players_gravity` and, outside `src/arena`,
`a_script_gravity_scales_the_jump` in `src/movement.rs`; `4fb4bb2` added
`a_toggle_door_stays_open_and_others_keep_their_wait` and
`map_keys_notsolid_and_hide_start_a_brush_that_way`; `7eb72a5` added
`firing_one_door_leaf_opens_the_others_of_its_name` (no test of pushing aside); `7f46d71` added
`a_stationary_vehicle_reads_its_limits_and_weapon`, `the_view_turns_only_as_far_as_the_vehicle_lets_it`
and `a_locked_vehicle_keeps_the_player_in_until_unlocked`. At `d4db4b4`, 120 of 828: `c0ccc52` added the setup-rule test `a_levels_setup_depends_on_the_game_variables_it_only_reads`
and extended the level-change test with the `map` command; `22fdee4` extended the turning test
with a negative and a NaN step. At `af83148`, 119: `5940b9d` added the hold test and `574e002` extended the helper-node test with node
ids; `af83148` added none. At `f9a3fd6`, 118: `75ee751` added the vector-component test and `c07ec7f` the spoken-expression
test; the other commits since `74c2911` added none, and are checked by the drive routes and
captures. At `74c2911`, 116: `3947729` added the lift-riding and repeated-`moveto` tests, `be65fb2` the call
volume and lift node tests, `e85bff1` the two default-binding tests, `bf08712` the step-aside
test, and `7d1539a` extended the save test with night vision. At `0f63681`, 109: `f8f4d3a` to
`0f63681` added none; the touch-trigger flags, damage
triggers with no health and ghost models are checked by the drive routes, not unit tests. At `33c204b`: `33c204b` added the skill-scale test and the save test for a waiting choice and the
view modes; `425d449` added none. At `2419813`, 107: `e26a6f3` added the energy terminal test, `1bedc2a` the secret item and widget
condition tests, `2c54ed7` the gameplay database test and `360c147` the loop and target name
test; at `ca3e78e` there were 102, and `vendor/macroquad` carries no tests).

| Area | File | What the tests pin down |
|---|---|---|
| VFS | `src/assets.rs` | Later pack wins; paths are case-insensitive; language packs don't change save identity |
| BSP | `src/bsp.rs` | Bad headers rejected, inline models moved to their origin with their own planes, terrain tiles, the entity lexer, patch basis |
| Materials | `src/materials.rs` | Stages, waves, `tcMod` order, sky and portals, `if`/`endif` selecting the single-texture path |
| DDS | `src/dds.rs` | DXT1/3/5 blocks |
| Skeletons | `src/skeletal.rs` | Checked readers, pose maths, clip looping (Alice versions 2 and 3) |
| Models of parts | `src/parts/tests.rs`, `src/light_grid.rs`, `src/games/ef1/placed.rs` | Small made-up MD3 and MDR files read, posed and blended; damaged files refused; three parts joined at their tags; skins, both forms of clip list; a map's light by cell and normal; which model an entity names, the item list, an item let down to the floor (since issue #8) |
| Fixtures | `src/arena/script/fixtures.rs`, `src/games/ef1/fixtures.rs`, `src/games/ef1/level.rs` | A made-up game's placed models stop a body and a shot, break once, change when used, go with a blast, and keep it all in a save; Elite Force's flags; its pain, death and use scripts and targets, once each, also after a save (issue #50) |
| Beams, arrivals and the use key (R-EF-006) | `src/arena/script/fx/beaming_tests.rs`, `src/games/ef1/beams_tests.rs`, `src/games/ef1/level/greeting_tests.rs`, `src/games/ef1/asked_tests.rs` | A glow at full strength and then gone, a body that appears and fades; each side's way of coming; scripts' events under both of their names, who is taken away by them, also after a save; the eye's beam as far as something solid; the height while crouched; the player's line and the use script after it (issue #105) |
| Faces, bearing, switched things, the scripts of the dead (R-EF-004) | `src/arena/script/faces.rs`, `src/games/ef1/faces.rs`, `src/arena/script/fx/tubes.rs`; in `src/games/ef1/level/`: `bearing_tests.rs`, `widening_tests.rs`, `frames_tests.rs`, `devices_tests.rs`, `ending_tests.rs`, `handing_tests.rs` | Looks that add up and are held for their time, a face that moves by itself; a head held down, a lean; growing once there is room; a model's frames to their end, round and back; a teleporter's glow and sparks, a beam at its target, a gun that needs its owner, all of it after a save; who is called and told in one step; whose scripts end at death and whose go on (issues #113, #115) |
| Fights of rigid figures (R-EF-008) | `src/arena/script/fighters_tests.rs`, `src/games/ef1/fighting_tests.rs`, `src/games/ef1/fights_tests.rs`, `src/games/ef1/by_skill_tests.rs`, `src/arena/script/cover_tests.rs`, `src/arena/script/spreading_tests.rs`, `src/arena/script/leaving.rs`, `src/games/ef1/leaders.rs` | Who sees, hears and attacks whom, and not their own side; coming by waypoints; shots, blows, pain and death; what each kind carries; a weapon given and taken away; the scripts of anger, pain and death; adaptation; a fight kept in a save; the figures at each skill; choosing, taking and leaving a place to fight from; coming from different sides; following a leader; going once out of sight |
| Collision, movement | `src/collision.rs`, `src/movement.rs` | No tunnelling, wall sliding, steps, slopes, ceilings, landing impact kept once for damage, frame-rate independence, a script's gravity scaling the jump (since `ee84af6`), player clips stopping only the player and monster clips only characters, a move along a tilted face not stopped by rounding (since `5e4bff7`), a player-clip inline model letting characters through (since `9c18211`), a round body at a curve's corners and edges (issue #37), a climber past two faces that nearly agree (`src/movement/ladder_tests.rs`, issue #85) |
| Script language | `src/arena/script/vm.rs` | Precedence, forward declarations, loops (`do … while` included), waits, threads, short-circuit, includes, runaway loops, `killthread`, a vector's components read as `v_x` (since `75ee751`), a statement that can't be read left out with the rest of its function run (since `2fc2c6c`) |
| Script world | `src/arena/script/world.rs`, `acting.rs`, `acting/*.rs`, `commands/*.rs` (tests modules) | Moves, binds, triggers (once, multiple, use), targets, looping target chains, camera paths, sound lengths, ladders, low gaps, fades, harm, group names, cinematics, variable scopes, spawn spots and arrival, a call volume waiting for everyone it names, a second `moveto` not overshooting, `followpath`, `triggerondeath` and `killtarget`, death and group death threads, `spawnnow`, `.blg` conversation choices and making a choice, a `loopsound` lasting until `stopsound` and `getTargetName`'s `$`, the skill level scaling harm but not falls, a script's `map` pointing a level change elsewhere and a level's setup depending on the `game.` variables it only reads, less the flags it clears (since `c0ccc52`), `physicsvar` setting the player's gravity (since `ee84af6`), brushes' `notsolid` and `hide` map keys (since `4fb4bb2`), one door leaf fired opening the others of its name unless spawnflag 4 (since `7eb72a5`), a locked vehicle keeping the player in (since `7f46d71`), weapon keys doing nothing in a vehicle with `disableinventory` (since `1380a29`), a pitch turn about the entity's own axis at three headings and `getAngles` from 0 to 360 (since `3e10cb3`, `38f7dc8`); push triggers throwing toward a target or blowing along their angles (since `5e4bff7`); a bound thing turned by a script still following its parent (since `ad05f01`); a rider carried to where its platform is going (since `1863f06`); a character placed 2 units over a lift riding it in small steps (since `aa96a4e`); only the required means of harm reaching an entity (since `2fc2c6c`); a brush with an origin breaks where it stands (issue #95) |
| Doors | `src/arena/movers.rs` | A toggle door (spawnflag 32) staying open, others keeping their `wait` or 3 s (since `4fb4bb2`) |
| Vehicles | `src/arena/script/vehicle.rs` | A stationary vehicle's limits, weapon and `disableinventory` read from its definition; the view held within them (since `7f46d71`); the model turned to where the view looks (since `1380a29`) |
| Saves | `src/arena/script/savestate.rs` | Round trip; game variables; saving blocked during a camera; a waiting choice, the view modes and night vision kept; deleting one save whole and nothing else, whatever its name says (since issue #33) |
| Menus and the list of saves | `src/arena/viewer/menus.rs`, `src/arena/rows.rs` | Enter pressing the current button and nothing on the menu it opens; the list's rows, clicks and buttons; deletion only once agreed to (since issue #33) |
| Arsenal | `src/arena/script/arsenal.rs` | Clips and pools, reload, armour first, rays, terminals heal until full, energy terminals give ammunition and don't heal, a secret item counted once by where it was, the tricorder stepping through the view modes it has and was given; a puzzle finding its item by kind, the one in hand first (since `6eead51`) |
| Gameplay database | `src/arena/gameplay.rs` | Objects, categories, child objects, `N/A` as none, case-insensitive names, later objects overriding |
| Effects and sounds | `src/arena/script/fx.rs` | A sound alias with no entry picks among its numbered ones; a path stays a path |
| Characters | `src/arena/actors/*.rs`, `brain.rs`, `acting.rs`, `acting/*.rs` | Turning taking no negative or NaN step (since `22fdee4`), a weapon's hold read from its archetype's `Hold` object (since `5940b9d`), helper nodes kept to a character's node id (since `574e002`), a character left in the air falling to the floor (since `38f7dc8`), clip events, morph files (untouched vertices marked `-1` kept), a spoken expression replaced by the next whole one and cleared by `MORPH_Base` and the line's end (since `c07ec7f`), state-machine parsing, vision, friends, AI off, lift helper nodes by priority, a character riding a lift, a character in the player's way stepping aside; a frame past a clip's end going off at its end and a clip handing on to itself going round (since `6eead51`); a follower stopping at the player, a held-up walker standing, a pushed character stepping off the player's line (since `83c54d7`); a worker playing its node's clip and a patroller not stopping (since `9c18211`); a held weapon fading and going with its holder (since `082c2ca`); a character half out of the player's way stepping clear (since `e19ae80`); named flags from every command that sets them and the cone of fire's 5 degrees (since `eaeb098`); the volley's four arguments, pre-fire before aiming and aiming until a clear shot (since `7a16948`); a node with no wait worked for ever, `waitforanim` and node threads (since `aa96a4e`); the field of view's 75 degrees either side (since `2fc2c6c`); a walk ends on its goal at any frame rate, and an old save's scripted character goes the rest of the way to its node (issue #92) |
| Interface | `src/arena/ui.rs`, `bindings.rs` | Screens, quoted commands, string table, fonts, controller focus, Windows-1252 text, key moves, `cvarvisibility` and `cvarcheckdisable` tests, secrets counted once into `g_secretCount`, every controls-screen command bound with no key or pad button doing two things and no reserved key used, an old `bindings.cfg` keeping its keys over a new default; a widget placed by `mwc_setposition` moving on from there (since `5fd1a84`) |
| Drive | `src/arena/drive.rs` | Loops ending on an objective, stepping out of a shot's way (since 0.9.7) |
| Game rules | `src/games/ef2/` | EF2's adaptive armour, controls, kinds of harm that dissolve or draw blood |
| A game without a rule | `acting/harm.rs`, `acting/spawning.rs`, `remains.rs` | No stand-in, blood or dissolving for a game that declares none |
| World systems | `src/arena/script/noise.rs`, `talk.rs`, `quake.rs`, `weather.rs`, `lights.rs`, `remains.rs`, `platforms.rs`, `flare.rs`, `ground.rs` | See each [feature page](features/index.md) |
| Extractor | `src/arena/extract.rs`, `gltf.rs` | GLB container, Z-up inches to Y-up metres, bind-pose recovery |

## Checks with game data

Each runs with no window unless stated, and prints a summary. All are dispatched from
`arena::command` in `src/arena/mod.rs`.

| Check | Command | What it does | Passing looks like |
|---|---|---|---|
| Load everything | `arenavm --data <discs> --arena-check` | Parses every map and builds its collision, resolves every material it names to an image, then loads every TIKI model (`models::census`). | `85 maps, 0 failed`. Exits non-zero if any map fails. |
| GPU sweep | `arenavm --data <discs> --arena-sweep <folder>` | Opens a window; loads each map, runs its script for one second, draws it from the start point and writes `<folder>/<map>.png`. | `85 maps drawn, 0 failed`; captures inspected by eye. |
| Walk | `arenavm --data <discs> --arena-walk-check` | Stands a player at each map's start (where the game has a rule for where a map begins, as the first Elite Force does, at that place; it then also fails a map where the player comes to rest aside of it or drops through a part of the map that isn't solid), lets them land, walks them forward, then checks they are on ground. Tests every door that slides more than 16 units: blocking closed, clear open. | `N of 85 maps: player stands and walks`, with problems listed. 83 of 85 at 0.5.0. |
| Scripts | `arenavm --data <discs> --arena-script-check` | Compiles every `.scr`, then runs each level's script for 90 s at 20 steps a second with the player standing at the start. | Counts of scripts compiled, levels run, threads waiting, runaway loops, and **the worklist**: commands not implemented, most used first, and commands left for later phases. |
| Script trace | `ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | The same, for one map, printing what each character is doing every 5 s. | Read the trace. |
| Saves (R-GEN-004) | `arenavm --data <discs> --arena-save-check` | For each level: run 400 steps, save, write JSON, read it back, restore into a fresh level, compare everything a save holds with what is drawn, solid and held (`savestate::differences`, `empty_hands`), run 200 steps more. | `N levels saved and restored; 0 differ`, exit code 0. Each difference is named and any makes it exit 1. Until issue #14 it compared thread counts and where moves would end, ignored its own count and reported 11 of 84 levels in every gate since at least 25 December 2026. The gate runs it with the first Elite Force's data too: 104 levels, 0 differ, on 2026-12-29. |
| Fight | `arenavm --data <discs> --arena-fight-check <map>` | Gives the player the compression rifle (`models/weapons/worldmodel-compressionrifle.tik`), places the eye 80 units from the first live, mortal enemy, coming round from each of four sides in turn, and fires for 120 s or until the level changes. | A line with shots, hits, enemies dead, clip and player health; `level ends: <map>` if the fight's thread changes level. |
| Visit | `arenavm --data <discs> --arena-visit-check <map[$spot]>` | Arrives at the default start or the named one, then walks the player into each trigger in turn, nearest first (and doors and consoles a script hooked a use thread to), pressing Use every 2 s, holding puzzles, keeping health at 100; once all are visited, into the level's `trigger_changelevel`. Open puzzles are visited too (since `425d449`), and the exits are tried only after about 30 s with nothing new to visit and nothing left for the fight hook. Prints objectives and threads as they happen. A script's `map` or `disconnect` console command ends the level. Stops after 900 s, or 45 s with nothing new (240 s while a scene runs). | `<map>: reached its exit`; otherwise where it stopped and which threads wait. |
| Visit, following levels | `ARENAVM_VISIT_LEVELS=n arenavm --data <discs> --arena-visit-check <map>` | The same, then follows the next n level changes, carrying `game.` variables. | One `reached its exit` per level. |
| Visit, fighting | `ARENAVM_VISIT_FIGHT=1 arenavm --data <discs> --arena-visit-check <map>` | Also, once a second, kills the nearest live enemy within 2000 units (6000 once the triggers run out, since `425d449`) or shoots the nearest target once (a thing with an `ondamage` thread or `triggerondeath`). Prints `kills <name>`. | As for Visit; used by the gate. |
| Visit, choosing | `ARENAVM_CHOICE=n arenavm --data <discs> --arena-visit-check <map>` | Answers every conversation choice with option n (counting from 1; without the variable, option 1). | `<time> s  chooses n of <name>: <thread>`, then the visit goes on. |
| Face trace | `ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | Each step, that character's face as shown. | `face <time> <name> at <origin> draw <bool> mesh z <lo>..<hi> lip <row>/<rows> shapes in rig <n> shown <shape=weight …>`. |
| Shape report | `ARENAVM_TRACE_SHAPES=1 ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | Also, after each face line, where each of the rig's shapes moves the face at full weight (since `c07ec7f`; [lip-sync](features/lip-sync.md)). `=vertices` adds every vertex. | `shape <name>: <n> vertices, mean move …, largest …, around …`, then the raw mean offset, the moves above and below the middle and the bones. |
| Path | `arenavm --data <discs> --arena-path-check "map x y z dx dy walk\|crouch\|jump [at]"` | Runs the real player physics along a line for 4 s: walk, crouch, or jump once `at` units along. `climb <seconds>` pushes forward on a ladder, then lets go for two. | How far it went, where it ended, the highest point, the hardest landing and its damage. |
| Floor map | `arenavm --data <discs> --arena-floor-map "map x0 y0 x1 y1 cell ztop"` | Runs the level's script for 5 s, then sweeps down from `ztop` at each cell of the area, doors and solid script entities included (since `425d449`). | A header, then one row per y: the floor's depth below `ztop` in 32-unit steps (`0`–`9`, `a`–`z`), `#` inside something, `.` nothing within 1200 units. |
| Sight | `arenavm --data <discs> --arena-sight-check "map x y z radius [hx hy hz] [cell]"` | Runs the level's script for 5 s, then, over a grid of `cell` units (16 by default) within `radius` (512 by default) of the point, finds each floor a crouched body fits on and tests a shot (`shot_sweep`) from the standing eye, or the crouched one where standing doesn't fit, to the point or to aim points toward the corners of a box of half size `hx hy hz` (since `df6b579`). | `<n> of <floors> places to stand have a clear shot at <point> within <radius>`, then the nearest 40 (`ARENAVM_SIGHT_LIST=n` for more) as `x y z  <d> away`, with `, crouched` where only a crouched body fits. None: the target is in sight of no place to stand. |
| Route | `arenavm --data <discs> --arena-route-check "map x0 y0 z0 x1 y1 z1"` | Runs the level's script for 5 s, builds the collision with doors and solid script entities, then finds the path-node route a character would walk between the two points (`Nav::route`, since `463cf5b`). | `route from <a> to <b>, <n> steps:` then one `go x y  (z …)` line per node, ready to paste into a drive; or `no route from … over the path nodes`. |
| Model | `arenavm --data <discs> --arena-model <path.tik>` | Explains how one TIKI definition loads: skeleton, scale, clips, surfaces. | Read the output. |
| List | `arenavm --data <discs> --list` | Prints the map names. | — |
| Alice | `arenavm --data <alice base> --validate-all` | Looking Glass's check: every Alice map parsed, collision built, every patch triangulated, every `.ftx` image decoded, every material read. | A last line starting `PASS:`. |

`ARENAVM_TRACE=volumes` with `--arena-path-check` lists every ladder and trigger volume with its
thread, and every dispenser, to choose a starting point.

## Hooks for hands-free runs

Environment variables read by the game loop (`Checks`, `src/arena/viewer/checks.rs`). They let a check
put the player somewhere and act without anyone at the keys. Combine them with `--map` and
`--frames`.

| Variable | Value | Effect |
|---|---|---|
| `ARENAVM_DRIVE` | steps separated by `;` or lines, or `@file` (a path from the folder the command is given in, since `af83148`; a `#` comment runs to the end of its line, `;` included) | Plays the level through the real loop as a player would: `go`, `face`, `climb`, `tp`, `use`, `hold`, `crouch`, `jump`, `fire` (`crouch` since `463cf5b`), `weapon`, `wait`, `skip` (since `e212c35`), `free`, `level`, `report [lines]` (the count since `3947729`), `save <name>` (since `c0ccc52`, for `ARENAVM_LOAD`); `go … scene` ends a walk when a scene takes the player (since `9b80be6`); with `ARENAVM_AIM`, `fire` pulls the trigger only while something is in its sights (since `af83148`). Prints each step, objective and scan; with `--frames`, ends 4 s after the last step (since `425d449`; [drive routes](features/drive-routes.md)), or, since `2bf6b77`, as soon as the player dies, printing `the player died during [<n>] <step>` |
| `ARENAVM_LOAD` | `auto`, `quick` or a slot name | Starts the run from that save rather than `--map` or the menu, with its kept levels and waiting threads (since `c0ccc52`; [saves](features/saves.md)) |
| `ARENAVM_CHOOSE` | a map's name or `new` | In a game that asks for the skill, shows the choice of skill for that row without the list (since #58; [skill levels](features/skill-levels.md#the-first-elite-force)) |
| `ARENAVM_SKILL` | 0, 1 or 2 | Sets the skill for this run only, not saved in the settings (since #58) |
| `ARENAVM_CRASH_AT` | seconds | Panics at that time of play, to check the crash report: `<home>/<game>/crash-<time>.txt` with the panic, a backtrace and the state (since `22fdee4`; [crash reports](features/crash-reports.md)) |
| `ARENAVM_PRESS` | `"seconds command [hold], …"` | Presses a bound command (`+aim`, `+leanleft`, `+leanright`, `+holster`, `pause`) at that many seconds of the run, held for the seconds given. Counted on the run's time, not play time, so a pause can be ended. Since issue #19 also the menus' keys, in the main menu too, where the clock starts: `Up`, `Down`, `Left`, `Right`, `Enter`, `Escape`, `PadA`, `PadB`; `capture` in the main menu saves `<capture stem>-menu-<seconds>.png` (since `cda5733`; [lean, holster and pause](features/lean-holster-pause.md), [aim and zoom](features/aim-zoom.md)) |
| `ARENAVM_MORPH` | `"<shape> <weight> …"` | Shows every character's face in those shapes only (a missing weight is 1), to look at them; with `ARENAVM_LOOK` and a small `ARENAVM_FOV` (since `c07ec7f`) |
| `ARENAVM_TRACE_SHAPES` | any; `vertices` | With `ARENAVM_TRACE_FACE`, also prints where each of the rig's shapes moves the face (since `c07ec7f`) |
| `ARENAVM_PROPS` | any | Prints `prop <id> <name> <path>: <min> to <max>` for each placed model given a solid box as the level loads (since 0.8.3); a `ghost` or `notsolid` definition gets none since `df6b579` |
| `ARENAVM_NIGHTVISION` | seconds | Switches night vision on at that time of play, once, as its key would (since `7d1539a`; [night vision](features/night-vision.md)) |
| `ARENAVM_TELEPORT` | `"seconds x y z"`, repeated | Puts the player's feet at each place when level time reaches each time |
| `ARENAVM_USE` | `seconds` | Presses Use once at that time |
| `ARENAVM_TRACE_FEET` | any | Prints `feet <time> x y z vz <ground\|air>` every frame; since `5e4bff7` ending ` frozen` or ` immobile` while a scene or the arsenal holds the player, and with a drive `drive: held up at <where>: <names>` when a `go` starts trying to get unstuck ([trace hooks](features/trace-hooks.md)) |
| `ARENAVM_TRACE_ACTORS` | seconds (0: every frame) | Prints `actors <time> player <feet>` and an `actor <time> …` line (place, clip, state, behaviour) for every character within 2000 units of the player that often (since `37f91fa`; [trace hooks](features/trace-hooks.md)) |
| `ARENAVM_TRACE_STATES` | targetname or `all` | Prints `state <time> <name> master\|package <state> at <x> <y> <z>` each time that character's state machine enters a state (since `37f91fa`) |
| `ARENAVM_GIVE` | TIKI paths, separated by commas | Starts with those weapons, the first in hand (a list since `41bf7d0`) |
| `ARENAVM_FIRE` | any; `2` | Holds the primary trigger; `2` holds the alternate fire (since `17f8def`) |
| `ARENAVM_FIRE_AT` | seconds | Holds the trigger only from that time of play (since `ca3e78e`) |
| `ARENAVM_SWITCH` | seconds | Changes to the next weapon at that time of play, once (since `41bf7d0`) |
| `ARENAVM_GOD` | any | The player takes no harm (health kept at 100), through scenes too, so a check can keep firing (since `41bf7d0`) |
| `ARENAVM_TRACE_WEAPON` | any | Prints `weapon <time> <hands> clip <clip> loaded <n> view mode <mode> of <available>` each time the hands start a clip (read in `arsenal::tick_view`; since `41bf7d0`, view modes since `ca3e78e`); since `5940b9d` also `npc shot <time> <id> <name> <weapon>` for each character's shot (`brain::fire`) |
| `ARENAVM_TRACE_PRINT` | any | Prints `script print <time> <text>` for what level scripts `print` (`print`, `printint`, `printfloat`, `printvector`), their own warnings and progress (since `af83148`; read in `Vm`) |
| `ARENAVM_TRACE_SOUND` | any | Prints `sound <time> <path> at <x> <y> <z>` for each effect sound played (since `17f8def`); `dialog <time> <path> at <x> <y> <z>` for each line spoken (since `051c2d7`); `loop <time> <path> at <x> <y> <z>` the first time a script loop of that sound starts in the run (since `360c147`); since `6eead51`, `loop` each time a loop (a script's or a clip's) starts and `loop end <time> <path>` when it ends |
| `ARENAVM_WALK` | `"seconds [degrees]"` | From that time of play, holds forward and, with a second number, turns that many degrees a second (since `bde9ede`; how the fixed-camera level was walked) |
| `ARENAVM_AIM` | any | Each frame, turns the view to the nearest live enemy or target in sight within 4096 units (`World::aim_point`); with `ARENAVM_FIRE` it plays shooting galleries |
| `ARENAVM_LOOK` | targetname | Each frame, turns the view to that entity's origin plus the eye height (`World::origin_of`) |
| `ARENAVM_FOV` | degrees | The player's vertical field of view (default 75); small values zoom in |
| `ARENAVM_CAPTURE_EVERY` | frames | With `--capture out.png`, also writes `out-<frame>.png` (six digits) every that many frames |
| `ARENAVM_CHOICE` | n, or a list such as `2,1` | Answers conversation choices with those options instead of showing the choice screen; prints `Choice n of <name>: <thread>` |
| `ARENAVM_BACKGROUND` | `1` or `behind` | No window on screen, or a window behind the others (see above) |
| `ARENAVM_SEED` | number | Fixes the random numbers, which are otherwise seeded at each level's start |
| `ARENAVM_PUZZLES` | `1` or `0` | Plays the tricorder minigames, or solves them by holding Use; a drive holds unless told to play |
| `ARENAVM_TRACE_HURT` | any; `all` | Prints each harm to the player, what and who; `all` for everyone else too |
| `ARENAVM_TRACE_WALK` | any | Prints what holds a walker up, once it has for a second |
| `ARENAVM_TRACE_THINGS` | start of a name | Prints where everything so named is, ten times a second |
| `ARENAVM_TRACE_FIRES` | any | Prints each trigger, door or relay as it goes off, and what set it off |
| `ARENAVM_TRACE_TALK` | any | Prints what characters used by the player do, and their remarks |
| `ARENAVM_TRACE_NOISE` | any | Prints each noise and how many heard it |
| `ARENAVM_TRACE_QUAKE` | any | Prints each earthquake as it starts |
| `ARENAVM_TRACE_FX` | any | As the run ends, prints the lasting effects near the player and what each is doing |
| `ARENAVM_TRACE_SWING` | any | Prints each swing of a weapon |
| `ARENAVM_SWEEP_PART` | `2/4` | With `--arena-sweep`, takes every fourth map from the second, to share the work |
| `ARENAVM_TRACE_VIEW` | any | Prints `view <time> at <position> yaw <deg> pitch <deg> fov <deg>` each frame a scene camera holds the view |
| `ARENAVM_TRACE_FRAME` | any | Prints `frame <n> <ms> ms  sim <ms>  world <ms>  ui <ms>  surfaces <drawn> of <batches>  tris <n>  draws <n>  cluster <Some(n)\|None>` every frame (since `c5d0a79`; [performance](features/performance.md)) |
| `ARENAVM_TRACE_FACE` | targetname | Prints that character's face line each frame (as in the face trace above; read in `acting::tick`, so it works in the loop and every check) |
| `ARENAVM_MENU` | screen name | Opens that `.urc` screen at start |
| `ARENAVM_HOME` | folder | Where saves, settings, bindings, dumps and (since `22fdee4`) crash reports go |
| `ARENAVM_PROBE` | `"px py ..."` | With **T** or at the last frame, names the material at those window fractions |

`--map name$spot` arrives at the named player start, as a level change with a spawn spot does.
With `--frames`, the last line reads `At the end: <map> at <t> s of play, <shots> shots, <hits>
hits, health <n>, armour <n>, ammunition {<pool>: <n>, …}, player at …, objectives …` (health and
armour since `ff7879c`, ammunition since `e26a6f3`); a run that disconnects to the menu prints
where it ended and stops.

With `--frames` and no `--map`, a game with a main menu goes to its first map. One without, such as the first Elite
Force, shows its list of maps for that many frames, saves `--capture`'s picture, prints `At the end: the list of
104 maps, no level loaded` and ends (since issue #6), which is how R-EF-001's TC-2 is checked unseen.

Example from `ARENAVM.md`: stand somewhere, press Use at 2 s, and print the feet every frame.

```sh
ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 ARENAVM_TRACE_FEET=1 \
  arenavm --data <discs> --map <map> --frames 1000
```

And play a shooting gallery in the real game loop, facing each target in turn:

```sh
ARENAVM_AIM=1 ARENAVM_FIRE=1 arenavm --data <discs> --map ent-training4 --frames N
```

Keep the view on a named character, zoomed in, with a capture every 400 frames (how lip-sync
and fades were checked):

```sh
ARENAVM_LOOK=<targetname> ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=400 \
  arenavm --data <discs> --map <map> --frames N --capture out.png
```

Print the scene camera each frame:

```sh
ARENAVM_TRACE_VIEW=1 arenavm --data <discs> --map <map> --frames N
```

Measure one view's frame time and draw counts (take the median of frames 60–160):

```sh
ARENAVM_TRACE_FRAME=1 arenavm --data <discs> --map <map> \
  --view-from "x y z yaw pitch" --frames 200
```

`--view-from` stands the view at a fixed place and facing, so runs before and after a change see
the same thing.

Arm the player with several weapons, hold fire, change weapon at 7 s and print each clip the hands
start (how the weapon animations were checked); add `ARENAVM_TRACE_SOUND=1` for the sounds, or
`ARENAVM_CAPTURE_EVERY` with `--capture` for the effects:

```sh
ARENAVM_GOD=1 ARENAVM_GIVE=<tiki>,<tiki> ARENAVM_SWITCH=7 ARENAVM_FIRE=1 ARENAVM_TRACE_WEAPON=1 \
  arenavm --data <discs> --map <map> --frames N
```

Use the tricorder's alternate fire from 4 s, to step into a view mode:

```sh
ARENAVM_GIVE=<tricorder tiki> ARENAVM_FIRE=2 ARENAVM_FIRE_AT=4 ARENAVM_TRACE_WEAPON=1 \
  arenavm --data <discs> --map ent-training3 --frames N
```

Walk through a level played from fixed cameras, turning, with a capture every 100 frames (how
`bde9ede` was checked on `ef2_minigame2`):

```sh
ARENAVM_WALK="2 30" ARENAVM_CAPTURE_EVERY=100 \
  arenavm --data <discs> --map ef2_minigame2 --frames N --capture out.png
```

Stand at a terminal or on pickups, use it, and read what was given from the last line (how
`ff7879c` and `e26a6f3` were checked); `ARENAVM_TRACE_SOUND=1` shows the pickup and terminal
sounds, the lines spoken and the loops started:

```sh
ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 ARENAVM_TRACE_SOUND=1 \
  arenavm --data <discs> --map <map> --frames N
```

Switch night vision on at 1 s and capture the view (how `7d1539a` was checked in training 3's
cave, with and without the variable):

```sh
ARENAVM_NIGHTVISION=1 arenavm --data <discs> --map ent-training3 --frames N --capture out.png
```

Hold aim from 1 s for 3 s, holster at 5 s, pause at 6 s and lean left at 7 s for 2 s, with a
capture (how `cda5733` was checked, one command at a time, on `ent-training_weap1`):

```sh
ARENAVM_PRESS="1 +aim 3, 5 +holster, 6 pause, 7 +leanleft 2" \
  arenavm --data <discs> --map <map> --frames N --capture out.png
```

Pin every face to two shapes and look closely at one character (how `c07ec7f`'s shapes were
checked):

```sh
ARENAVM_MORPH="morph_a-i 1 morph_brows-up 0.5" ARENAVM_LOOK=<targetname> ARENAVM_FOV=5 \
  arenavm --data <discs> --map <map> --frames N --capture out.png
```

Check the crash report (how `22fdee4` was checked), and start a run from the `auto` save a chained
drive left (how `m3l1a` was tried in `0af9468`):

```sh
ARENAVM_CRASH_AT=3 arenavm --data <discs> --map ent-training1 --frames N
ARENAVM_LOAD=auto ARENAVM_DRIVE=@<m3l1a steps> arenavm --data <discs> --frames N
```

To open the secret maps on the Secrets screen, put `g_secretcount<TAB>70` in
`<home>/ef2/settings.cfg` ([secrets](features/secrets.md)).

## Drive routes

The first Elite Force's are in `scripts/drives/ef/`; `opening-mission.drive` plays its first
three levels to the next mission, `etherian-mission.drive` the eight after them.

`scripts/drives/ef2/` holds 55 routes at `7f62fbd`: the four training levels, each Enterprise
visit and every level of missions 1 to 11. Each header says which level to start in, which hooks
to set and, where it was measured, how often a player who can die gets through. The counts are on
[implementation status](implementation-status.md#levels-that-reach-their-exit-without-hands); the
format and steps are on [drive routes](features/drive-routes.md).

```sh
ARENAVM_BACKGROUND=1 ARENAVM_DRIVE=@scripts/drives/ef2/ent-training1.drive \
  arenavm --data <discs> --no-audio --map ent-training1 --frames 200000
```

Beyond walking and pressing Use, the test player has steps for fighting:

| Step | Does |
|---|---|
| `wary [r]` | Stops on the way to shoot and dodge while a live enemy within r units has a clear line to the player; steps to a console when hurt or short |
| `dodge [r]` | While shooting, steps out of the way of shots and shells, without going over an edge |
| `fell name…` | Holds fire until all of those are dead or gone |
| `shoot name…` | Follows the named things with the view and fires while the shot would land |
| `fight name x y z` | Holds fire until that thing is at that place |
| `loop`, `again objective` | Repeats steps until the objective is done |

A route's result depends on the random numbers; `ARENAVM_SEED` fixes them.

Passing looks like an `objective … done` line for each lesson and a `drive … finished` line on
the next level; a step that can't be done prints `drive: gave up on '<step>'` and what is in the
way, and since `2bf6b77` a death prints `the player died during [<n>] <step>` and ends the run.
The routes are not in the gate, so a route that worked can stop later unseen until it is re-run;
re-run a route as its header says (with or without `ARENAVM_AIM` and `ARENAVM_GOD`), or a stop may be the run's
setup and not the engine, as the `m1l1a` and `m1l1b` stops recorded at `a74249e` were. Plan a new route's points with the floor map, at about 20
units a cell (50 steps over narrow walkways):

```sh
arenavm --data <discs> --arena-floor-map "<map> x0 y0 x1 y1 20 ztop"
```

Find the path-node route between two points as `go` lines with the route check (since `463cf5b`):

```sh
arenavm --data <discs> --arena-route-check "<map> x0 y0 z0 x1 y1 z1"
```

Find where to fire at a target from with the sight check (since `df6b579`; [workflows](workflows/index.md#finding-where-a-player-can-shoot-a-target-from)):

```sh
arenavm --data <discs> --arena-sight-check "<map> x y z 512 hx hy hz"
```

## Hand tests

Hand testing guides the priorities of Phases 5 to 7. In the app:

| Key | Use when testing |
|---|---|
| F1 | Developer mode: position and frame rate; backquote for the map list, `[` and `]` for the previous and next map, Return held to hurry a scene |
| Caps Lock | Developer overlay (if Game Options allows it); its first line has fps, frame time, surfaces, triangles, draw calls and cluster |
| F8 | Debug dump to a text file ([developer overlay and debug dump](features/developer-overlay.md)) |
| V | Fly at one and a half times the running speed; Q and E down and up, Shift five times the running speed |
| F2 | Toggle lighting (full bright) |
| N (d-pad up) | Night vision: full bright under the green screen ([night vision](features/night-vision.md)) |
| Mouse 3 or Z (hold) | Aim: the sniper rifle's scope ([aim and zoom](features/aim-zoom.md)) |
| Q, E (hold); H; P | Lean, holster, pause ([lean, holster and pause](features/lean-holster-pause.md)); while flying (V), Q and E move down and up instead |
| T | Print the materials in view |
| F6 | Export the current map to `~/Documents/ArenaVM Exports/<game>` |

Each phase's hand test is listed on its [plan page](implementation-plan/index.md).

Hand tests of 0.9.4 found the faults fixed in 0.9.5's branches: `m0-intro`'s prologue pages
drawn over each other and captioned (`5fd1a84`; [moving menu widgets](features/menu-widget-motion.md)),
and, in `m1l1a`, teammates walking on the spot and into the player, drones cycling their state
machines and walking into a forcefield, and weapons left floating after the beam-out
(`83c54d7`, `9c18211`, `082c2ca`; [AI movement](features/ai-movement.md)). They were found with
`ARENAVM_TRACE_ACTORS` and `ARENAVM_TRACE_STATES` while walking the player round Chang and the
drones, off the drive's route.

## Inherited Looking Glass checks

`src/main.rs` keeps Looking Glass's many Alice checks (`--registry-check`, `--campaign-route-check`,
`--save-check-write`/`--save-check-read`, `--physics-check`, `--audio-check` and others) and the
PowerShell scripts in `tools/alice/test_*.ps1`. They exercise Alice only and are documented in
Looking Glass's own `docs/games/alice/VALIDATION.md` on the code branch. The gate runs the checks
that pass on macOS through `tools/alice_checks.py` ([Alice's checks](#alices-checks-and-the-alice-stage));
the PowerShell scripts are not part of it.
