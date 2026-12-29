# Films

## What

Where a level's script of the first Elite Force plays a film (`SET_VIDEO_PLAY`), it is shown: the level stands still, the film's
pictures and sound play, with a second's fade from or to black if the script asks for one, and the level goes on. Esc or a
controller's Start ends it. The films are in the Bink format, which ArenaVM reads with a decoder of its own.

Alice's two films (RoQ, with their sound in a file beside them) are shown by the same player, with her own skip, pause and hints.

Items: R-EF-004 (C21 to C23), SCR-EF-03.

## How

### Playing

1. **The script.** `SET_VIDEO_PLAY` sets `Stage::film` to `video/<name>.bik`; `SET_VIDEO_FADE_IN` and `SET_VIDEO_FADE_OUT` set
   `Stage::film_fades`. The script does not wait: the whole game does.
2. **The loop.** `Game::show_film` takes the film before the frame's step, so a fade set just after the film in the same step
   counts. It has a loop of its own until the film is over, so no time passes in the level. Input is dropped at both ends: the key
   that skips the film doesn't open the menu.
3. **The course.** `Course` holds the fades (1 s each, on the first and the last picture, without sound) and the 1.2 s before
   which no key skips.
4. **In step.** `Showing` goes by the sound's position while there is sound, else by the frames' time, and decodes up to the
   picture for that time. The picture is drawn as large as fits, in its own shape, on black.
5. **What can't be shown.** A film that is missing, cut off, damaged or of another version ends with one line in the log, and
   the level goes on. If only the sound can't be read, the pictures play without it.

The original reads the fades at the same moment, stands still the same way and has the same times: `efgamex86.dll` 0x200a526e (the
command), `stvoy.exe` 0x403cd0 (playing), 0x4037b5 and 0x403801 (fades), 0x4035c0 (the 1200 ms). Which key skips is assumed.

### The format

Only what the 42 files have is read: version `BIKi`, 512x384 and 256x192, 15 pictures a second, no transparency, stereo sound at
44100 Hz with the real transform. `st_04` has two sound tracks, of which the first is played (assumed). Anything else is refused.

- **File.** A header of 44 bytes, the tracks, and where each picture's data starts. A picture's data begins with its sound, for
  each track, then its three planes: brightness, then the two colours at half the size.
- **A plane** gives anew the 23 orderings of its prefix codes. Then each row of blocks refills nine lists (kinds, double-size kinds,
  colours, patterns, two of movement, two of mean values, runs), from which its blocks of 8x8 are built.
- **A block** is one of ten kinds: left as it is, double size, moved, runs of colours, moved and corrected, transformed, one
  colour, moved and transformed, two colours in a pattern, raw.
- **The transform** is in whole numbers with the original's rounding, since every picture builds on the one before.
- **Sound** comes in blocks of 4096 values, both sides in one row, each laid over the last 256 of the one before.

### Where each table and rule comes from

Descriptions, all read on 2026-12-29: the MultimediaWiki's [Bink Container](https://wiki.multimedia.cx/index.php/Bink_Container),
[Bink Video](https://wiki.multimedia.cx/index.php/Bink_Video) and [Bink Audio](https://wiki.multimedia.cx/index.php/Bink_Audio);
`multimedia.cx/bink-format.txt`; the posts on Bink at `codecs.multimedia.cx` (`?p=187`, `189`, `196`, `198`, and those of
February 2021 and October 2023). Addresses are in the game's own `binkw32.dll` (273,408 bytes, linked 2000-06-27), which was read,
never run. No other decoder's source was used.

| What | In the code | Source |
|---|---|---|
| Header, tracks, picture offsets, key flag | `bink/mod.rs` | Bink Container; the films |
| Bits lowest first, planes ending on a whole word | `bits.rs` | Bink Video; every film's planes end so |
| Lengths of the sixteen prefix codes | `trees.rs` `LENGTHS` | 0x10039030, longest 0x100369f8 |
| The codes from the lengths: 2 to 15 in the usual order, 0 and 1 by the lowest value still free | `trees.rs` `lookup` | worked out from the same tables |
| Orderings of a plane's codes | `trees.rs` `Tree::read` | 0x10003f00, merging 0x10004380 |
| The nine lists and their refilling | `video.rs` | sizes 0x10002905, refills 0x10002ac4 on: kinds 0x100044a0 (repeats 0x100369fc), colours 0x10004a30 and 0x10004740, patterns 0x10004f10, movement 0x10005100, means 0x10005360, runs 0x10004d10 |
| The ten kinds of block | `video.rs` | jump table 0x10003de8 |
| Paths of the runs | `video.rs` `PATHS` | 0x10036218 |
| Numbers of a transformed block, and their order | `video.rs`, `transform.rs` `ORDER` | 0x100295c0, 0x1003d7dc |
| Corrections of a moved block | `video.rs` | 0x10029f90, 0x1002a4d0 |
| Coarseness | `transform.rs` `ALONE`, `CORRECTING`, `STEPS` | worked out from 0x1003220c and 0x1003420c; the 20 numbers one off are listed beside them |
| The transform's rounding | `transform.rs` `inverse` | 0x10001930, 0x10001d50 (double size), 0x100021c0 (correcting) |
| Sound: bands, groups, scales | `audio.rs` `BANDS`, `GROUPS`, `SCALE_STEP` | Bink Audio; 0x1003d574, 0x1003d704, 0x10036d3c |
| Sound: block, overlap, transform, size | `audio.rs` | Bink Audio; 0x10028810, 0x10028a30, 0x10024160, 0x10036d68 |

### A file is not trusted

Reading past the end is an error, never a panic. A side is at most 2048 pixels and a film at most 1200 s long, so the memory
asked for is bounded; lists can't grow past the size of their row; a moved block must come from within the picture.

## Where

| Part | File |
|---|---|
| Bink: file, planes and blocks, codes, transform, sound | `src/bink/` (`mod.rs`, `video.rs`, `trees.rs`, `transform.rs`, `audio.rs`, `bits.rs`) |
| Either format, in step with its sound: `Pictures`, `Showing` | `src/cinema.rs` |
| RoQ | `src/movie.rs` |
| The film a script asks for | `src/arena/script/stage.rs`, `src/games/ef1/level.rs` |
| Showing it in a level | `src/arena/viewer/films.rs` |
| Alice's films | `src/games/alice/movies.rs` |

## Why

- **A decoder of our own.** The format's own library is closed and Windows only, the open decoders are under the LGPL or GPL, and
  the project takes no dependency it can do without.
- **A loop of its own**, rather than a paused level: nothing of the level can move, and nothing in it needs to know of films.
- **The sound decoded whole** as the film starts: the longest film is 109 s, about 19 MB.

## How to test

- `cargo test bink`, `cargo test cinema` and `cargo test films`: a made-up film (`bink/made.rs`, no game data) read to its last bit,
  cut at every length and damaged; the fades and the skip; a script going on after its film.
- `--map stasis1` begins with a film fading in, `--map voy6` with one fading out. `ARENAVM_PRESS="2.5 Escape"` skips it. The log
  says `Film video/….bik`, then `Film over at … s` or `Film skipped at … s`. `ARENAVM_CAPTURE_EVERY` captures a film's frames too.
- Measured on 2026-12-29: all 42 files read to the last picture (60 to 1636) with nothing left over and sound as long as the
  picture; a picture of 512x384 takes 1.0 to 1.4 ms, 2.6 at worst, of the 66.7 there are. 1,260 readings of damaged copies: no
  panic.

## Known gaps

The film the original shows as it starts (`eflogo`) is not played. Fades are not kept over a level change or a saved game. The
half-size copies (`_lo`) are not used.
