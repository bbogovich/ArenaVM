# Talking characters

## What

Since `d3a2029` characters answer Use, turn to the player and call out in a fight (T-36). Scripts
and models give them lines (`alias`) in sets (`dialog`). Using one picks the first set whose
conditions hold (`depends`, `dependsnot`, `dependsint`, `random`) and says its next line, or any
of them (`randompick`). Lines marked `stop` are said once. The player's own greeting comes first
when one is registered. `settalkwatchmode` says whether the character turns, turns its head only,
or neither; it turns back once the player is 100 units off. State machines ask for remarks with
`incontext`, at most one in 15 s from each character, as often as `talkiness` says. What has been
said is kept in saves. Before, these commands were ignored and most characters said nothing.

Not done, because nothing uses them: `setdialogmode anxious`, `radiusdialog`,
`contextresponse`, and the talk clips of `settalkwatchmode`.

## How

`talk.rs` holds the sets and lines and picks an answer (`answers`, `choose`, `remark`, `tick`).
The player's Use reaches it through [use selection](use-selection.md). `ARENAVM_TRACE_TALK`
prints each answer and remark.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/talk.rs` | `Set`, `Line`, `Conversation`, `answers`, `command`, `from_model`, `remark`, `tick` |

## Why

The lines and their conditions are in the player's own data; the engine only has to run them.

## How to test

| Test | Expect |
|---|---|
| Unit tests `lines_go_in_order_and_those_said_once_are_not_said_again`, `a_set_is_used_only_when_its_conditions_hold`, `what_a_character_has_said_is_kept_in_a_save` (`talk.rs`) | Pass |
