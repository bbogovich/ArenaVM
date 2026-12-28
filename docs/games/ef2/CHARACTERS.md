# Elite Force II: friendly and neutral characters

The cast who are not enemies: the Hazard Team, the Enterprise crew, and the allies and bystanders
met on missions. Enemies are in [ENEMIES.md](ENEMIES.md).

Names, ranks and specialties come from the tricorder scan strings in
`loc/Eng/stringresource/globalstrings.loc` (`<Name>Desc1..3`) and the level loading texts in the
same file. Story roles are summarised in our own words. TIKI paths are under `models/char/`.

"Levels" lists every level whose entity lump places the character, whose scripts (including
included `maps/igmN/` and mission folders) spawn or re-model it, or whose cinematics
(`createCinematic` / `beginCinematic` on a `.cin` in `cin/`) cast it. The `ent-deck*` maps are the
Enterprise between missions; which IGM visit a character belongs to is in the level notes under
[levels/](levels/). The test map `testMorph` is left out.

## How the data treats them

| Field | Hazard Team on missions | Hazard Team and crew on the Enterprise | Bystanders |
|---|---|---|---|
| `actortype` | `teammate` | `friend` | `friend` / `Friend` |
| Master state machine | `ai/Team/MS_Team.st` | `ai/StrFlt/MS_StrFlt.st` | `ai/NPC/MS_GenericNPC.st`, or a per-character one |
| Weapon (`useactorweapon`) | `compressionrifle`; some variants switch to `CompressionRifleEnhanced` or `FieldAssaultRifle` | none | none |
| TIKI `health` | Munro variants 100; others not set | not set | not set |
| `gameplay.gdb` health (by `archetype`) | 1000 for every `HazardTeam*` archetype | 1000 (team), 100 (Picard, Tuvok, Katarina) | 100 typical |

Teammates also carry `deathEffect TransportOut-FederationNoAnim` (Munro's TIKI) and an
`archetype` that names their scan text. Each named character's TIKI swaps in its own head mesh
with `replacesurface` lines (count in the tables below).

## Munro (the player)

| | |
|---|---|
| Role | Lt. Alexander Munro, Hazard Team commander (`MunroDesc3`); the player character. |
| Player models | `munro_voyager.tik` (training, M1), `munro_sf.tik` (Academy and Enterprise), `munro_evosuit.tik` (M3, M6 exterior), `munro-romulan.tik` (M10, Romulan disguise). Set by scripts with `$player.model(...)`. |
| Script stand-ins | `hazardteam_munro.tik`, `-voyager`, `-assimilate`, `-rom-uniform`, `hazardteam_sf-munro.tik`, `hazardteam_evosuit-munro.tik`: used in scenes as `scriptmunro`, `munro`, `fakeMunro`. `-assimilate` uses `MS_StrFlt.st`, the rest `MS_Team.st`. |
| Head swap | 2 to 4 `replacesurface` lines per variant |
| Levels | Present in nearly every story level as player model or stand-in. |

## The Hazard Team

| Name (scan string) | Rank, species, specialty | Story role (own words) | Main TIKIs | `replacesurface` | Levels |
|---|---|---|---|---|---|
| Telsia Murphy | Ensign, human, sniper and scout | Long-standing team member; her relationship with Munro is one of the two endings' threads (`end_telsia.cin`). | `hazardteam_telsia.tik`, `-voyager`, `hazardteam_sf-telsia.tik` | 4–5 | m1l1a–m1l2c, m2l0, m2l1, m3l2, m5l1a–m5l2c, m6-deck16, m6-deck1, m6-exterior, m11l1a, m12-end; decks 1, 7a, 7b, 7c, 11 |
| Chell | Ensign, Bolian male, technician | Team engineer; in the scripts he works consoles and the tricorder while the team covers him. | `hazardteam_chell.tik`, `-voyager`, `-m11-cinematic`, `hazardteam_evosuit-chell.tik`, `hazardteam_sf-chell.tik` | 2 | m1l1a–m1l2c, m2l0–m2l2, m3l1a–m3l2, m4l1a–m4l2b, m5l1a–m5l2c, m6-deck8, m6-deck1, m6-exterior, m11l1a, m12-end; decks 1, 7a, 7b, 7c, 8, 11 |
| Austin Chang | Ensign, human male, demolitionist | Team member from the Voyager days; an `-assimilate` variant exists for M1. | `hazardteam_chang.tik`, `-voyager`, `-assimilate`, `-cinematic`, `hazardteam_sf-chang.tik` | 2–4 | m1l1a–m1l2c, m2l0, m2l1, m4l1a–m4l2b, m5l1b–m5l2c, m6l0, m6-deck8, m6-deck1, m6-exterior, m7l1a, m7l1b, m7l2c, m8l1a, m12-end; decks 1, 7a, 7b, 7c, 8 |
| Juliet Jurot | Ensign, Betazoid female, medical technician | Joins when the team is reunited for the Dallas mission. | `hazardteam_jurot.tik`, `-cinematic`, `hazardteam_evosuit-jurot.tik`, `hazardteam_sf-jurot.tik` | 3 | m3l1a–m3l2, m4l1a, m4l1b, m6l0, m6-deck8, m6-deck1, m6-exterior, m7l1a, m7l1b, m7l2c, m8l1a, m12-end; decks 1, 7a, 7b, 7c, 8 |
| Korban (TIKI spelling `kourban`) | Ensign, Klingon male, heavy weapons | Munro's Klingon student at the Academy; fights beside him on the Klingon starbase (m2l2) and joins the team afterwards. | `hazardteam_kourban.tik`, `-m2`, `-leadplayer`, `hazardteam_sf-kourban.tik` | 3 | m2l2, m5l1a–m5l2c, m6l0, m6-deck8, m7l1a, m7l1b, m7l2c, m8l1a, m11l1a, m12-end, ent-training_weap2; decks 1, 7a, 7c, 8 |
| Sydney Stockman | Ensign, human female, shuttle pilot | Pilot of the team's shuttle on later missions (M8 opens in a shuttle with her aboard, by the script's `$shuttlesydney`). | `hazardteam_sydney.tik`, `hazardteam_sf-sydney.tik` | 4 | m4l1a, m6-deck1, m6-exterior, m7l1a, m7l2c, m8l1a, m9l1a, m9l2; decks 7a, 7b, 8, 11 |
| Jack Franklin | Ensign, human male, Excelsior-class expert | Only on the derelict USS Dallas; the cinematic `franklin_attack.cin` appears to show his death (inferred from the name). | `hazardteam_franklin.tik`, `hazardteam_evosuit-franklin.tik` | 2 | m3l1a, m3l1b, m3l2 |
| Jorge Gonzalez (TIKI spelling `gonzales`) | Ensign, human male, infiltration specialist | Goes with Munro and Krindo to meet Omag (M9) and, disguised, into the Romulan outpost (M10), where he must be rescued. | `hazardteam_gonzales.tik`, `-M4`, `-rom-uniform`, `hazardteam_sf-gonzales.tik` | 2 | m4l2b, m9l1a, m10l2b; decks 7a, 7b, 7c |
| Redshirts | Hazard Team / security extras | Armed crew who fight beside Munro during the Idryll boarding (M6); unnamed `hazardteam_sf-redshirt*` models fill the decks with names from script targetnames (Law, Thompson, Mustaine, Stockman, Waters, Ketcherside, Jameson, de Valdenebro). | `hazardteam_M6-redshirt-comprifle-*.tik` (`ai/M6/MS_Redshirt.st`), `hazardteam_sf-redshirt*.tik` | 2–4 | m6-deck8; decks 7a, 7b, 7c, 8, 11 |

## Starfleet

| Name | Role (own words) | Main TIKIs | State machine | Levels |
|---|---|---|---|---|
| Jean-Luc Picard | Captain of the Enterprise-E; briefs the team between missions. In the M6 bridge fight a combat variant with its own health fights beside the player. | `starfleet_picard.tik`; `starfleet_picard_bosshealth.tik` (TIKI health 400, `CompressionRifleEnhanced`, `ai/M6/MS_FakeCoverCombat.st`) | `MS_StrFlt.st` | m0-intro, m2l2, m3l1b, m3l2, m4l1b, m4l2b, m6l0, m6-deck1, m6-exterior, m7l1a, m7l2c, m8l1a, m9l2, m11l1a, m12-end, ent-training_weap2, credits; decks 1, 7a, 7b, 8, 11 |
| Tuvok | Vulcan Lt. Commander; leads the Voyager-era team in M1 and runs the holodeck training (`TrainingTuvokDesc3`: a hologram). Armed variant in M6. | `starfleet_tuvok.tik`, `-voyager`, `-training`, `-m6-comprifle` (`ai/M6/MS_Redshirt.st`) | `MS_StrFlt.st` | ent-training1–4, m1l1a–m1l3, m2l1, m4l2b, m6l0, m6-deck8, m6-deck1, m6-exterior, m12-end; decks 1, 7a, 7b, 7c, 8, 11 |
| Reginald Barclay | Chief engineer of the Enterprise (`BarclayDesc3`). An armed variant appears in M6 engineering. | `starfleet_barclay.tik`, `starfleet_barclay-M6.tik` (`MS_Team.st`) | `MS_StrFlt.st` | m6l0, m6-deck16, m6-exterior; decks 1, 7b, 8 |
| Katarina Scott | Chief engineer of the USS Dallas, descendant of Montgomery Scott; found aboard the Dallas and later on the Enterprise. | `starfleet_katarina.tik` (`teammate`) | `MS_Team.st` | m3l2, m12-end, deck 1 |
| Capt. John Galloway | Captain of the USS Dallas; found dead (`starfleet_dead-captain.tik`, spawned as `galloway`). | `starfleet_dead-captain.tik` | none | m3l2, deck 1 |
| Starfleet Functionary | Official who hands the team new orders at the Academy. | `starfleet_functionary.tik` | `MS_StrFlt.st` | m2l0, m2l1, m2l2 |
| Enterprise crew | Background crew; named by targetname in IGM scripts (Miyamoto, Dorchev, Jacobs, Johnson, Gray, Russel, Mann, Allison, Stevenson, Kretar, Stratton). | `starfleet_crew-*.tik` (14 variants) | `MS_StrFlt.st` | m1l1a, m2l1, m3l2, m6l0, m6-deck8, m6-deck16, m6-deck1, m11l1a, m12-end; all decks |
| Academy cadets, officials, teachers | Academy background. | `starfleet_cadet-*`, `starfleet_official-*`, `starfleet_teacher-*` | `MS_StrFlt.st` | m2l1 |
| Dallas dead | Bodies on the derelict. | `starfleet_dead-*.tik` | none | m3l1a, m3l1b, m3l2 |

## Idryll and other allies

| Name | Role (own words) | Main TIKIs | State machine | Levels |
|---|---|---|---|---|
| Krindo | Idryll; Inigor's son, described as a renegade. The team hunts him (M8), then he arranges the meeting with Omag (M9). Rides on the Enterprise between missions. | `krindo-noweapon.tik` | `ai/NPC/MS_Krindo.st` | m5l2c, m6l0, m6-deck1, m8l2a, m8l2b, m9l1a, m12-end; decks 1, 7b, 8 |
| Kleeya | Idryll female; met in the ruins and later aboard the Enterprise; the other ending thread (`end_kleeya.cin`). | `kleeya-noweapon.tik` | `ai/NPC/MS_Kleeya.st` | m5l2c, m12-end; decks 1, 7a, 7b, 7c, 11 |
| Inigor | Idryll scientist; gives the coordinates that lead to Krindo. | `inigor-noweapon.tik` | `ai/NPC/MS_Inigor.st` | m5l2c, m7l2c, m8l1a, m8l2a; decks 1, 7b |
| Idryll scientists | Researchers in the first ruins mission. | `drull_scientist-*.tik` | `MS_GenericNPC.st` | m5l1a, deck 1 |
| Omag | Ferengi who financed Krindo and sold the information on (TIKI name `ferengi_oolpax`). | `ferengi_oolpax.tik` | `MS_StrFlt.st` | m9l1a, m9l1b, m9l2, deck 8 |
| Romulan informant | Tal Shiar operative spying for the Federation (`RomulanInformantDesc3`), who leads Munro through the outpost in M10. A hostile `romulan_informant-boss.tik` is fought in m10l2b; see [ENEMIES.md](ENEMIES.md). | `romulan_informant.tik`, `romulan-m10-informant-noweapon.tik` | `MS_GenericNPC.st` | m10l1, m10l2a, m10l2b |
| Romulan outpost staff (M10) | Guards and commander who treat the disguised player as one of their own (`actortype Friend`). | `romulan-m10-instguard-*`, `-snowguard-*`, `-bossguard-*`, `-commander-pistol-m.tik` | `ai/RomM10/MS_RomM10_*` | m10l1, m10l2b (commander also m11l3b) |
| Attrexian colonists, engineers, security | People the team protects or follows on the station (M4) and colony (M7). `-leadplayer` and `-followplayer` variants guide or follow Munro. | `attrexian-m4-*`, `attrexian-m7-*` | `ai/AtxM4/*`, `ai/AtxM7/*`, one uses `MS_Team.st` | m4l1a, m4l1b, m4l2b, m7l1a, m7l1b, m7l2a, m7l2b |
| Attrexian commander | Attrexian official seen on the station and on the bridge in IGM 4. | `attrexian_command-female.tik` | `ai/AtxM4/MS_AtxM4_Merc_NoWeapon.st` | m4l1b, deck 1 |
| Neutral mercenaries (M9) | Mercenaries in the Klingon base who do not fight unless provoked (inferred from the `-neutral` / `Ntrl` names). | `*-m9-merc-*-neutral.tik`, `nausicaan-m9-merc-knife-m1.tik` | `ai/AndM9`, `HmnM9`, `KlnM9`, `NasM9` neutral maps | m9l1a, m10l2b, ent-training_weap2 |
| Dancer | Background dancer in the M9 base. | `dancer-m9-f1-neutral.tik` | none | m9l1a, m10l2a |
| IGM chess players | In the deck-8 secret room (IGM 8, `setupSecretRoom`), Picard plays a Romulan at a table with the alien creatures as chess pieces (`*-igm.tik` models). | `romulan-igm-commander-secret-m.tik`, alien `*-igm.tik` | none run (script models) | deck 8 |

### Data quirks

- Seven placed classnames have no TIKI (`QUAKED`) definition anywhere in the data:
  `char_drull_son` (m6-deck8, m8l1b), `char_drull_rebel-elite-male`, `char_drull_rebel-male` and
  `char_idryll_rebel-humanoid-male` (m8l1b), `char_drull_girlfriend` and
  `char_romulan_stx-commander` (m12-end), and `char_ferengi_oolpax` (m9l1a, m9l1b; the file
  `ferengi_oolpax.tik` exists but declares no classname). What the original spawns for them is not
  established; Omag still appears through script spawns.
- Scripts name `char/drull_father.tik` (`inigor`, m8l1a) and `char/drull_son-male.tik` (`krindo`,
  IGM 4); neither file exists in the data.

## ArenaVM status

From [ARENAVM.md](../../../ARENAVM.md) and the engine source (read only).

| Feature | Status |
|---|---|
| Head meshes | Named characters use their own heads through `replacesurface` (0.5.2). |
| Faces | Facial morphs, lip-sync, blinking and head turns run (Phase 6). Spoken lines show as subtitles. Speech is not positioned in the room. |
| Cinematics | `.cin` files play with their cast, cameras, cuts and fades. Viewscreens show the character on the other end (December 2026). |
| State machines | Run, including `MS_Team.st` follow and fight. Behaviours with no stand-in hold position; for these characters that is `movefromconeoffire` (getting out of the player's line of fire). `ANY_ENEMIES_NEARBY` is always false. `IN_PLAYER_CONE_OF_FIRE` and `OTHER_DIED` follow the game DLL's rules (November 2026, see [DLL_GAP_ANALYSIS.md](DLL_GAP_ANALYSIS.md)). |
| Teammate weapons | Shots are instant lines from about chest height at a fixed 50% accuracy; arms don't aim up or down. |
| Health | Taken from the TIKI `health` key or the map entity, else 100 (`actors/mod.rs`). The `gameplay.gdb` values (1000 for the Hazard Team) are not read, so teammates without a TIKI `health` have 100 in ArenaVM. Whether the original applies the gdb value is inferred from `processgameplaydata` in the aidata TIKIs, not checked. |
| Script commands | `--arena-script-check` lists teammate commands not implemented, among them `followcombatrange` (6 levels), `followcombatrangemin` (4), `addrosterteammate1` (3) and `ai command: immortal` (1). |
| Talking when used | Since December 2026 they answer with the lines their scripts register, after Munro's greeting where there is one, and turn to face the player as `settalkwatchmode` says. Checked in play in the Academy (m2l1). In a fight they call out on their own. |
| Branching dialogue | Runs: the game's choice screen, and the chosen option's thread. |
| Saves | A character's AI restarts from the start of its state machine on load. |

## Sources

- TIKIs `models/char/*.tik`, `models/aidata/**`, read through their `$include`s.
- `global/gameplay.gdb` (archetype health), `global/BehaviorPackages.txt`.
- Entity lumps `ef2data/ents/*.ent` (regenerated set), level scripts and includes, `cin/*.cin`.
- `loc/Eng/stringresource/globalstrings.loc` for names, ranks and loading texts (paraphrased).
- `engine/ARENAVM.md`; `engine/src/arena/actors/mod.rs`, `script/acting.rs` and `script/acting/`, `script/brain.rs`.
