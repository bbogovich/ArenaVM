**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a game's `run`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point's call of `run`.

**What counts as naming.** `tools/check_boundaries.py` reads every Rust file of the crate outside
`src/games/`, leaving comments and text aside. A naming is a path into a package (`games::alice`,
`super::games::ef2`, a member of a `use games::{…}` group), a particular `GameId::` variant, a file path
into a package (`#[path]`, `include_str!`), or a renaming or glob import of `games` or `GameId`, which
would hide the rest. A package is any folder or module of `src/games/` but `mod.rs`, where the game
profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. The
remaining namings are listed, per file, in `tools/boundary_offenders.py`.
