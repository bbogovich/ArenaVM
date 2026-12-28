# Rain and snow

## What

Since `c36e9bd` `$world.weather` (in a dozen levels) makes rain or snow: drops fall round the
view as the game's client module makes them, each traced to what stops it, so roofs keep it off,
with splashes and the scripts' wind (`wind_direction`, `wind_intensity`). A change of wind is
instant, and switching kinds starts afresh (both **assumed**). `wind_gust` isn't done (no script
uses it).

## How

`weather.rs`, from `cgamex86.dll` (`0x3004b89c` each frame, `0x3004a720` a drop, `0x3004b4a0`
splashes); looks come from `global/emitters.scr`. Which two effects splash is the game's
`Rules::rain_splashes`; a game that names none has no splashes.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/weather.rs` | `tick`, `MAX_DROPS`, `TRACES_A_FRAME`, `look`, `fall` |

## Why

The command did nothing before.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_drop_falls_to_what_is_below_it_and_then_there_again`, `weather_is_known_by_name` (`weather.rs`) | Pass |
