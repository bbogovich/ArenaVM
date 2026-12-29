# AI movement: following, working and patrols

## What

Faults found by hand-testing `m1l1a-borg_sphere` on 0.9.4, walking the player round Chang and the
drones with the new [trace hooks](trace-hooks.md), were fixed in the `ai-movement` branch (merged
in `46c4db7`). None of them was on a drive's route.

- **Held-up walkers stand** (`83c54d7`). A walk held up (by a wall, a door, the 2 s before it
  gives up) kept its walking clip, and one that gave up, or that a new state with a standing
  behaviour left behind (`HoldPosition` after `MoveRandomDirection`), kept it for good: Chang stood
  7 to 10 s in `walk`. Now a held-up walker rests and walks again when it can; a new package state
  ends the machine's own walk (rest, unless the new behaviour walks); a failed walk rests. A walk
  a script gave goes on.
- **Walks stop short of the player** (`83c54d7`). A character's own walk ignored the player, so a
  helper node or follow goal at the player's feet took it into the player's body. Now it stops 40
  units from the player (**assumed**), and arrives if the player was where it was going; anyone
  else waits for the way to clear.
- **The rest of the way to a node** (#39, **assumed**). One the player kept off a node counted as
  arrived and stood short of it for good. In `m6-deck8` Tuvok, sent to the panel beside his door,
  stopped 16 to 24 units short, before the door's opening, and since he can't be pushed nobody could
  pass. Now it walks the rest of the way once the player is out of it, and stands turned as it stood.
- **A walk ends on its goal** (#92, R-EF2-010). A walk was over once the character was within a frame's step (or 4 units)
  of its goal, and it stood where it then was: up to 10 units short and more at a run in a slow frame. In
  `m6-deck8_redalert` Tuvok, at his node by the hatch, then left the player less than their 44 units between him and the
  open leaf, for good. Now the last step ends on the goal, or against what blocks it, and doesn't turn him.
- **Pushed teammates step sideways** (`83c54d7`). A teammate the player walked into was pushed
  straight on at walking speed, so in a corridor the player drove it 500 units ahead. Now it steps
  off the player's line, to its own side, at the player's speed, and straight on only when the side
  is blocked ([pushing characters aside](pushing-characters.md)).
- **Drones work at their nodes** (`9c18211`). `Work` went to its node and succeeded at once, so a
  drone's machine went CORE, PATROL, WORK every think (0.1 s), starting and stopping `walk` (277
  state entries in 39 s for one drone). Now `Work` faces the node's `angle` and plays its
  `setnodeanim` clip for the node's `wait`, 4 s with none (assumed then); `borg_1_11` plays
  `working_idle` for 5 s at a time. A walk to where the character already stands starts no clip.
- **Work ends as the game does** (`aa96a4e`). The game DLL's `Work` (`gamex86.dll` Evaluate
  `0x1005affc`, the at-node choice `0x1005b0c4`, read statically) never finishes at a node with
  no wait: the character works on until its state machine gives it something else. So the 4 s
  is gone: a node with `waitforanim` is done when its clip has played once, one with a `wait`
  after that time, and any other is worked for ever, its clip looping. The node's entry thread
  (`setnodeentrythread`) runs on arrival and its exit thread (`setnodeexitthread`) when the work
  is done (the DLL starts the exit thread at `0x102442fc`; the entry thread's place is
  **assumed**). Animation lists aren't read: no map node uses them. Before, workers (43 uses in
  the state machines, `m1l1a`'s drones among them) stopped after 4 s and took their success exits.
- **Patrols don't pause** (`9c18211`). A patrol stopped for a think at every node. Now, nearing
  each node, the way on to that node's target is added to the walk (**inferred**). At the chain's
  end (or a missing next node, as `t1919`'s target `t1920`) the drone stands there (**assumed**:
  nothing in the data says what the original does).
- **Player-clip forcefields pass characters** (`9c18211`): see [character clips and
  bodies](character-clips.md).
- **Carried weapons fade with their holder** (`082c2ca`). In `m1l1a`'s transporter room the
  team's weapons stayed, faint, after `TransportOut`: the weapon was given its holder's opacity in
  the fades list, but an entity is hidden only below 0.05 opacity of its own, which the weapon
  hadn't. It now takes its holder's opacity each frame and is removed with its holder.

In the same walk after the fixes, Chang never came within 30 units of the player (528 of 1307
frames before), and no sampled frame played a moving clip without moving (60 of 274 before).

Since later commits walkers also: use the body width their route was found for (`a5da6de`; before,
at a tight corner the same route was given again and again); take a way round things that stand
until broken (`3e88eb0`); stop at patrol nodes with a `wait` or a clip and `waitforanim`, and
look 512 for their first node (`693d296`); and `MoveRandomDirection` and `BackAwayFromEnemy` read
their mode and repeat flags and end 16 units short of what is clear (`693d296`, `b77ff80`). See
[character decisions](decision-rules.md) and [dodging](dodging-blocking.md).

## How

1. **Personal space.** `crowds(from, to, player)` (`src/arena/script/acting/pushing.rs`) says whether a
   step closes in to within `PERSONAL_SPACE` (40) of the player; only steps that close in count,
   so one already too near can step away. In `think`, a character's own walk that would crowd the
   player ends there, arriving when the goal was the player's spot. Places on the way are passed within a step (at
   least 4 units); the last one is walked to itself, the last step cut to what is left.
   A goal that is a node is kept in `Actor::short` (saved): `go_on` walks it there once the
   straight way is clear of the map and of the player's space, and the character is at rest where
   it stopped. Another walk, being moved, or dying ends it; a scripted clip only puts it off.
2. **Standing when held.** `think` puts a walker that didn't move this frame in its resting clip
   and back into its walking clip when it moves again. In `brain.rs`, a package state change ends
   the machine's walk unless the new behaviour walks, and a character left in the old walk's clip
   with nowhere to go stands.
3. **The push aside.** `push_aside` steps a pushable non-enemy off the player's line to its own
   side at the player's speed; straight on only when the side is blocked.
4. **Work.** `Context::work_at_node` (`brain.rs`) runs the node's entry thread, turns the
   character to the node's angle and plays the node's clip, looping unless the node waits for it
   to end (`Node::wait_for_anim`). `NodeWork::of` picks how the work ends: `ClipEnd`, `Until`
   (`Node::wait`) or `Forever`. When it ends the character rests, the node's exit thread runs and
   the behaviour succeeds. With no clip the character rests there under the same rule (before
   `aa96a4e`: done on arrival, and `WORK_TIME`, 4 s, for a node with no wait).
5. **Patrol.** `Context::extend_patrol` adds the next leg as the walker nears its node; at the
   chain's end the walk and the behaviour end.
6. **Held weapons.** `carry_weapon` gives the weapon its holder's opacity; `tick_all` removes the
   weapon with its holder.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting.rs`, `acting/pushing.rs`, `acting/carrying.rs`, `acting/moving_tests.rs` | `PERSONAL_SPACE` (40, assumed), `crowds`; the walk in `think`; `go_on`; `push_aside`; `carry_weapon`; tests `a_follower_stops_at_the_player_rather_than_walking_into_them`, `a_walker_held_up_stands_instead_of_walking_on_the_spot`, `a_character_the_player_walks_into_steps_off_the_players_line`, `a_worker_plays_its_nodes_clip_there_and_a_patroller_does_not_stop_at_each_node`, `a_held_weapon_fades_with_its_holder_and_goes_with_it` |
| `src/arena/script/brain.rs` | `NodeWork` (`ClipEnd`, `Until`, `Forever`; `WORK_TIME` removed in `aa96a4e`); `Context::work_at_node`, `Context::extend_patrol`; a state change ending the machine's walk; `Brain::behavior_name` (for traces) |
| `src/arena/actors/mod.rs`, `src/arena/script/savestate.rs` | `Short`, `Actor::short` and its saved field |
| `src/arena/actors/nav.rs` | `Node::wait`; `Node::wait_for_anim`, `entry_thread`, `exit_thread` (the node keys `waitforanim`, `setnodeentrythread`, `setnodeexitthread`, since `aa96a4e`) |
| `src/collision.rs` | `Collider::player_clip_only` ([character clips and bodies](character-clips.md)) |

## Why

- **Seen, not guessed.** Each fault was found with `ARENAVM_TRACE_ACTORS` and
  `ARENAVM_TRACE_STATES` showing a clip with no motion, or a state machine cycling every think.
- **A distance, not a collision.** Making the player solid to characters' walks would hold both;
  stopping a walk 40 units off keeps them apart and still lets a follower arrive. The figure is
  the two half widths as they then were (15 and 12; the player's is now 22) and some room, ArenaVM's choice.
- **Work and patrol nodes.** The nodes carry `setnodeanim` clips and `wait` values that only make
  sense if a worker stays and plays them; a patrol that stops at each node hitches, which the
  levels don't show. What the original does at a chain's end isn't in the data. How long a worker
  stays is in the game DLL, read since `aa96a4e` (`DLL_TASKS.md` T-04).
- **The weapon's own opacity.** Fading the weapon through the fades list never hid it, since
  hiding reads the entity's own opacity; copying the holder's each frame hides both together.

## How to test

| Test | Expect |
|---|---|
| The five unit tests above (`src/arena/script/acting/moving_tests.rs`, `acting/pushing.rs`, `acting/carrying.rs`) | Pass |
| `a_character_the_player_kept_off_its_node_goes_there_once_they_have_moved`, `a_character_kept_off_its_node_does_not_leave_a_scripts_clip_or_a_place_it_was_put`, `a_follower_does_not_go_on_to_where_the_player_stood` (`acting/moving_tests.rs`) | It reaches the node after the player leaves, and only from rest where it stopped |
| `ARENAVM_TRACE_ACTORS=0.1 ARENAVM_TRACE_STATES=all`, walking the player into and round Chang in `m1l1a` | Chang keeps more than 30 units from the player; no moving clip without motion |
| `ARENAVM_TRACE_STATES=borg_1_11` in `m1l1a` | `working_idle` for about 5 s at a time, not WORK every 0.1 s (at `9c18211`; since `aa96a4e` a node with no `wait` is worked until the state machine moves on) |
| The work test in `brain.rs`, extended in `aa96a4e` | A node with no wait still worked after 30 s; a `waitforanim` node done when its clip ends, its entry and exit threads run in that order |
| A capture 37 s into `m1l1a` | No weapons left floating over the empty transporter pads |
| `scripts/check.sh` | Should pass; the commits (`83c54d7`, `9c18211`, `082c2ca`) record unit tests and real-loop checks, not a gate run |

Known gaps: the 40-unit space is assumed (no 40 was found in the DLL's follow code); what a patrol
does at its chain's end is assumed; the work time is the DLL's since `aa96a4e`. These fixes were
checked by hand-walking, not by the `m1l1a` drive (whose stop recorded at `a74249e` was a run with
`ARENAVM_AIM`; see [drive routes](drive-routes.md)). See
[actors](../architecture/actors.md#walking-working-and-patrols).
