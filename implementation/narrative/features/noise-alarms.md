# Hearing, alarms and attack orders

## What

Since `0bac2d0` shots, pain, deaths and projectile hits are heard up to 1,500 units through open
doors (map areas). `NOISE_HEARD`, `Investigate`, `UseAlarm` and `Hibernate` run, `CHECK_VAR`
compares words, and scripts' `attack` (used over 150 times) makes characters go for who or what
they are told to, also after a load. The alarm was watched in `m10l2a`: a wounded guard runs to
the panel, pulls it, and reinforcements come. Hibernating was not watched.

Since `8a5f722` the player's team fires from its combat nodes: `WatchEntity` with a time of 0
watches without end (it was taken as over at once), and a shot at a thing is clear once it gets to
the thing's box. Since `ac83675` the aim hook tries an enemy's head when its chest is behind
cover.

## How

`noise.rs` keeps the noises and which map areas join (a closed door keeps a noise out).
`Context::think_of_noise`, `investigate`, `use_alarm` and `hibernate` (`brain.rs`) act on them.
`ARENAVM_TRACE_NOISE` prints each noise and how many heard it or were shut out.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/noise.rs` | `joined`, `SHOT_EVERY` |
| `src/arena/script/brain.rs` | `think_of_noise`, `start_investigating`, `investigate`, `use_alarm`, `hibernate` |

## Why

Mission 10's guards are written to raise an alarm; without hearing and word comparison they went
straight to combat. The radius is from `gamex86.dll` `0x10218118`.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_noise_passes_only_an_open_door`, `shots_are_heard_at_most_so_often` (`noise.rs`) | Pass |
| Unit tests `a_shot_out_of_sight_is_heard_and_brings_an_enemy`, `investigating_goes_to_the_noise_and_searches_there`, `an_alarm_and_an_alcove_are_nodes_of_their_own_kinds`, `a_script_sets_one_character_on_another`, `watching_for_no_time_goes_on`, `a_shot_at_a_thing_is_clear_when_it_gets_to_its_box` | Pass |

Known gap (`0bac2d0`): in `m5l2a` the team goes for the turrets but found no clear shot at that
commit; `8a5f722` has them shooting.
