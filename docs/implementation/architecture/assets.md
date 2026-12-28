# Asset VFS and pk3 mounting

Every file the engine reads comes through one read-only virtual file system over the player's
`.pk3` archives (ZIP files). Plan phase: [1 Disc and world](../implementation-plan/phase-1-disc-and-world.md).
File: `src/assets.rs` (inherited from Looking Glass, extended for raw disc layouts and localised
files).

**Items.** Realizes A-GEN-002; implements R-GEN-005 (C1 to C3); the remembered data folder is M-GEN-003.

## Architecture Overview

`Assets::open` takes a base folder. If it holds `.pk3` files directly, those are mounted.
Otherwise it walks up to five levels down and mounts every `.pk3` in any folder named `base`, so
EF2's `Disk 1/Setup/Data/base` and `Disk 2/Setup/Data/base` both count without unpacking.

Archives are sorted by file name, case-insensitively, and read in that order. Each file inside is
entered under a normalised name (backslashes to slashes, lower case); a later archive replaces an
earlier one's entry. A game that declares a language folder (`Files::language`; Elite Force II's
is `loc/eng/`) has every file under it also answer to its plain name, unless a plain file of that
name already exists: `Assets::localise`, called once the game is activated (since #35).

### Data flow

```mermaid
flowchart LR
    F["--data folder"] --> O["Assets::open"]
    O -->|"*.pk3 here"| P["paths"]
    O -->|"none: discovered_packs<br/>walk 5 deep, folders named base"| P
    P --> S["sort by file name (lower case)"]
    S --> Z["ZipArchive per pack"]
    Z --> E["entries: BTreeMap<br/>normalised name → (pack, index)<br/>later pack wins"]
    E --> LC["localise, if the game declares a language folder:<br/>loc/eng/x → x (only if x is absent)"]
    LC --> R["Assets::read(name) → bytes<br/>≤ 128 MiB"]
```

### Logic flow: reading a file

```mermaid
flowchart TD
    A["read(name)"] --> B["normalize(name)"]
    B --> C{"in entries?"}
    C -->|no| D["error: Asset not found"]
    C -->|yes| E{"entry size > 128 MiB?"}
    E -->|yes| F["error: exceeds limit"]
    E -->|no| G["inflate, at most 128 MiB + 1"]
    G --> H{"expanded > 128 MiB?"}
    H -->|yes| F
    H -->|no| I["bytes"]
```

## Key Symbols

| Symbol | Role |
|---|---|
| `Assets` | The mount: open archives, their paths, the entry table, the base folder |
| `Assets::open` | Mount a folder (direct `.pk3` files, or discovered `base` folders) |
| `Assets::read` | Bytes of one file, bounded to `MAX_ENTRY` (128 MiB) |
| `Assets::names`, `contains`, `maps` | Listing and lookup; `maps` gives map names under `maps/` |
| `Assets::fingerprint` | SHA-256 of names, sizes and CRCs: the identity of the mounted data |
| `Assets::save_fingerprints` | Alice saves: data identity independent of language packs |
| `discovered_packs` | The bounded walk for raw disc layouts |
| `Assets::localise` | The declared language folder's aliases (English only for now) |
| `normalize` | Path normalisation |

## API Reference

```rust
impl Assets {
    pub fn open(base: &Path) -> Result<Self>;
    pub fn names(&self) -> impl Iterator<Item = &str>;
    pub fn contains(&self, name: &str) -> bool;
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>>;
    pub fn maps(&self) -> Vec<String>;
    pub fn pack_count(&self) -> usize;
    pub fn fingerprint(&mut self) -> Result<String>;
}
```

`read` takes `&mut self` because a ZIP entry is read through the archive's file handle.

## Debugging

| Symptom | Cause and check |
|---|---|
| "No PK3 archives found" | Nothing in the folder and no `base` folder within five levels. Point `--data` at the folder the discs were copied into. |
| A file comes from the wrong disc | Precedence is by archive file name only, not by folder. Compare the names of the two `.pk3` files. |
| A sound is missing in English | Only `loc/eng/` is aliased. The dialogue path rule is `world::sound_path`. |
| "Asset not found" for a file you can see | Names are matched lower case with forward slashes; check the path inside the archive (`unzip -l`). Don't list or read `code/` in EF2's `pak0.pk3`. |

Unit tests: `later_pack_wins_and_paths_are_case_insensitive`,
`language_switch_preserves_save_identity_and_alphabetical_precedence`.
