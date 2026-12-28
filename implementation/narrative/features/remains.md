# What becomes of the dead

## What

Since `f97ebcf` bodies no longer lie for good. A killing shot of a `vaporize` kind, or a
`sniper` one, dissolves the body at once, unless it has the `cannotdisintegrate` flag. Any other
body lies 5 seconds after its death clip, then fades, sinks or plays its `deatheffect`, as its
definition says. One told none of these stays. That the 5 seconds count from the clip's end, and
how sinking looks, are **assumed**.

## How

`remains.rs` follows each dead body; the means of death that dissolve, and the effect for each,
are Elite Force II's own (`dissolving` in `src/games/ef2/mod.rs`, declared as `Rules::dissolving`; a game
that declares none dissolves nobody). Rules from `gamex86.dll`
`0x102f0522` and `0x100dceac`.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/remains.rs` | `body`, `REST_UNTIL`, `GONE_AT`, `FADES`, `SINKS`, `DISSOLVES` |
| `src/games/ef2/mod.rs` | `dissolving` |

## Why

The original takes its dead away; leaving them also kept them in the way.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_vaporizing_shot_dissolves_whom_it_kills`, `a_body_lies_a_while_then_goes_as_its_kind_does` (`remains.rs`) | Pass |
