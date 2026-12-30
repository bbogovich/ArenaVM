# Effects made by scripts, spawners and maps

## What

| Piece | What happens | Since |
|---|---|---|
| Scripted and spawned effects | `fx/*.tik` definitions (no skeleton) load as bodies that draw nothing and give off their effects, and go after one play if they are explosions or sent once. `originbeamspawn` is done | `9ba4c2a` |
| Map effects | About 900 steam, spark, fire and beam effects placed in maps now run; scripts hide and show them; those out of view rest | `ee077b4` |
| Chunks | Drawn as their models, tumbling, with their own emitters; `bouncedecal` leaves splats in the colour of what left them | `d43a6b2`, `5a2f58d` |
| Lens flares | Glows on Borg eyepieces, tripwires and scanners, from `global/lensflare1.txt`; walls hide them | `4631303` |
| A flat picture with no shader, of a kind that holds no alpha (`.jpg`) | Added to what is behind it as light (`render/effects.rs`, `is_light`; **assumed**): the fireflies of Elite Force's alien ship were black squares | #98 |
| Fades of brightening effects | Plasma balls and bursts fade though their blend ignores alpha | `ee1e605` |
| Attached models and blood | `attachmodel`, `removeattachedmodel`, `attachanim`, `attach`, `ghost`, `setbloodmodel` with `bloodmodel`, `playerviewangles` (T-28). `attachmodel`'s times and wall blood splashes aren't done | `f758b30` |
| Transporters and fades | `displayeffect` reads times, shader, sparkle and sound from the gameplay database; `FadeIn` and `FadeOut` work | `9d2d7e5` |

`ARENAVM_TRACE_FX` lists the effects near a free camera and what each is giving off; the frame
trace counts particles, beams and emitters.

## How

`src/arena/script/fx.rs` builds and runs the effects from their definitions; `flare.rs` projects
lens flares; `Attached` (`src/arena/actors/mod.rs`) fixes a model to a bone.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/fx.rs` | `display_effect`, `TransportBeam`, `Piece`, `lights`, `flares`, `near` |
| `src/arena/script/flare.rs` | `draws` |
| `src/arena/actors/mod.rs` | `Attached` |

## Why

A definition with no skeleton, only vertex clips read for length and tags, loaded as nothing, so
nothing the campaign spawns from them ever appeared.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_chunk_is_drawn_as_its_model_and_gives_off_its_spray`, `a_chunk_leaves_no_more_splats_than_it_may_where_it_bounces`, `a_lasting_effect_out_of_sight_or_hidden_gives_nothing_off`, `an_explosion_throws_out_its_beams_and_they_go`, `a_transporter_and_a_fade_take_the_times_their_data_gives` (`fx.rs`) | Pass |

Seen in `m2l0` (Voyager's phasers), `m3l2` and `m1l1b`. See also [transporter
beam](transporter-beam.md) and [weapon effects](weapon-effects.md).
