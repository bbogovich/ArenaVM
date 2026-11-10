# American McGee's Alice

Alice is the game Looking Glass was written for. ArenaVM keeps it working through that code
unchanged: Alice uses Looking Glass's own game loop, and new ArenaVM work lives in `src/arena/`.
The Alice checks (`--validate-all` and a rendered capture) run at every ArenaVM phase.

The Alice documents stay in `docs/`, where Looking Glass keeps them, so pulls from upstream don't
conflict. This page indexes them by topic. Their titles and version numbers refer to Looking
Glass releases, not ArenaVM's.

## Campaign and story

| Document | About |
|---|---|
| [STORY.md](../../STORY.md) | Story scenes and dialogue |
| [CAMPAIGN.md](../../CAMPAIGN.md) | Campaign chain checks |
| [CAMPAIGN_PLAN.md](../../CAMPAIGN_PLAN.md) | Campaign completion plan |
| [CAMPAIGN_LEVEL_SPECS.md](../../CAMPAIGN_LEVEL_SPECS.md) | Specification for each level |
| [CAMPAIGN_RUN_AUDIT.md](../../CAMPAIGN_RUN_AUDIT.md) | Campaign replay audit |
| [CUTSCENE-AUDIT.md](../../CUTSCENE-AUDIT.md) | Scene audit |
| [LEVEL_REGISTRY.md](../../LEVEL_REGISTRY.md) | How a level's controller is registered |
| [DIALOGUE_REGISTRY.md](../../DIALOGUE_REGISTRY.md) | Dialogue registry |
| [SCENE_RUNNER.md](../../SCENE_RUNNER.md), [SCENE_NPC_HANDOFFS.md](../../SCENE_NPC_HANDOFFS.md) | Scene lifecycle and handoffs |
| [CINEMATICS.md](../../CINEMATICS.md) | Cinematics (Pandemonium) |
| [EASTER_EGGS.md](../../EASTER_EGGS.md) | Easter eggs and secrets |

## Levels

In campaign order, following `ROUTE` in `src/campaign.rs`. The map names are Alice's.

| Map | Document |
|---|---|
| `gvillage` | [VILLAGE.md](../../VILLAGE.md), [VILLAGE_CINEMATICS.md](../../VILLAGE_CINEMATICS.md) |
| `pandemonium` | [PANDEMONIUM.md](../../PANDEMONIUM.md) |
| `fortress1`, `fortress2` | [FORTRESS.md](../../FORTRESS.md), [BEYOND.md](../../BEYOND.md) |
| `skool1`, `skool2` | [SCHOOL.md](../../SCHOOL.md), [SCHOOL2.md](../../SCHOOL2.md), [SCHOOL-RETURN.md](../../SCHOOL-RETURN.md) |
| `potears1` | [POOL.md](../../POOL.md) |
| `potears2` | [HOLLOW_HIDEAWAY.md](../../HOLLOW_HIDEAWAY.md) |
| `potears3` | [DUCHESS.md](../../DUCHESS.md) |
| `utemple` | [UTEMPLE.md](../../UTEMPLE.md) |
| `garden1` to `garden4` | [GARDEN1.md](../../GARDEN1.md), [GARDEN2.md](../../GARDEN2.md), [GARDEN3.md](../../GARDEN3.md), [GARDEN4.md](../../GARDEN4.md) |
| `centipede1`, `centipede2` | [CENTIPEDE1.md](../../CENTIPEDE1.md), [CENTIPEDE2.md](../../CENTIPEDE2.md) |
| `wforest` (both visits) | [WFOREST.md](../../WFOREST.md) |
| `wchess1`, `wchess2` | [WCHESS1.md](../../WCHESS1.md), [WCHESS2.md](../../WCHESS2.md) |
| `rchess1` | [RCHESS1.md](../../RCHESS1.md) |
| `funhouse` | [FUNHOUSE.md](../../FUNHOUSE.md), [MIRRORS.md](../../MIRRORS.md) |
| `hatter1`, `hatter2` | [HATTER1.md](../../HATTER1.md), [HATTER2.md](../../HATTER2.md) |
| `jlair1` | [JLAIR1.md](../../JLAIR1.md) |
| `jlair2`, `grounds1` | [JABBERWOCK.md](../../JABBERWOCK.md) |
| `hedge1` to `hedge3` | [HEDGE1.md](../../HEDGE1.md), [HEDGE2.md](../../HEDGE2.md), [HEDGE3.md](../../HEDGE3.md) |
| `tower1` to `tower3` | [TOWER1.md](../../TOWER1.md), [TOWER2.md](../../TOWER2.md), [TOWER3.md](../../TOWER3.md) |
| `grounds2` | [GROUNDS2.md](../../GROUNDS2.md) |
| `facade` | [FACADE.md](../../FACADE.md) |
| `keep` | [KEEP.md](../../KEEP.md) |
| `qlair` | [QLAIR.md](../../QLAIR.md), [QLAIR_AUDIT.md](../../QLAIR_AUDIT.md) |
| Opening maps | [OPENING_MAP_AUDIT.md](../../OPENING_MAP_AUDIT.md) |

## Characters and enemies

| Document | About |
|---|---|
| [CHARACTER.md](../../CHARACTER.md) | Alice's model and animation |
| [NPCS.md](../../NPCS.md), [NPC_ROSTER.md](../../NPC_ROSTER.md), [FRIENDLY_NPCS.md](../../FRIENDLY_NPCS.md) | Characters |
| [CHESHIRE.md](../../CHESHIRE.md) | The Cheshire Cat |
| [ACTOR_PLACEMENT.md](../../ACTOR_PLACEMENT.md) | Placement and facing |
| [FACIAL.md](../../FACIAL.md), [ANIMATIONS.md](../../ANIMATIONS.md) | Faces and animation |
| [ANTS.md](../../ANTS.md), [ANTLIONS_LARVAE.md](../../ANTLIONS_LARVAE.md), [CARD_GUARDS.md](../../CARD_GUARDS.md), [CHESS_ENEMIES.md](../../CHESS_ENEMIES.md), [CLOCKWORK.md](../../CLOCKWORK.md), [FIRE_IMPS.md](../../FIRE_IMPS.md), [LADYBUGS.md](../../LADYBUGS.md), [MAGMA_MEN.md](../../MAGMA_MEN.md), [SNARKS.md](../../SNARKS.md), [RESIDENT_ENEMIES.md](../../RESIDENT_ENEMIES.md), [WILDLIFE.md](../../WILDLIFE.md) | Enemy families |
| [NPC_ATTACK_FX.md](../../NPC_ATTACK_FX.md) | Enemy attack effects |

## Weapons and items

| Document | About |
|---|---|
| [WEAPONS.md](../../WEAPONS.md), [WEAPON_ACTIONS.md](../../WEAPON_ACTIONS.md), [LOADOUTS.md](../../LOADOUTS.md), [TOY_AUDIT.md](../../TOY_AUDIT.md) | Weapons ("toys") |
| [BLADE_CARDS.md](../../BLADE_CARDS.md), [DICE.md](../../DICE.md), [DICE_WATCH.md](../../DICE_WATCH.md), [ICE_JACKS.md](../../ICE_JACKS.md), [MALLET_JACKBOMB.md](../../MALLET_JACKBOMB.md), [STAFF_BLUNDERBUSS.md](../../STAFF_BLUNDERBUSS.md) | Individual weapons |
| [ITEMS.md](../../ITEMS.md), [ITEM_FX_AUDIT.md](../../ITEM_FX_AUDIT.md), [POWER_PRESENTATION.md](../../POWER_PRESENTATION.md) | Power-ups and pickups |
| [COMBAT.md](../../COMBAT.md), [TARGETING.md](../../TARGETING.md) | Combat and aiming |

## Player, interface and saves

| Document | About |
|---|---|
| [CONTROLS.md](../../CONTROLS.md), [MENUS.md](../../MENUS.md), [HUD.md](../../HUD.md), [UI_FIDELITY.md](../../UI_FIDELITY.md), [CONSOLE.md](../../CONSOLE.md) | Controls, menus, HUD, console |
| [SAVES.md](../../SAVES.md) | Saves |
| [MOVEMENT.md](../../MOVEMENT.md), [TRAVERSAL.md](../../TRAVERSAL.md), [SWIMMING.md](../../SWIMMING.md), [LEDGES.md](../../LEDGES.md), [RECOVERY.md](../../RECOVERY.md), [CAMERA.md](../../CAMERA.md) | Movement and camera |

## World, rendering and audio

| Document | About |
|---|---|
| [WORLD.md](../../WORLD.md), [EVENTS.md](../../EVENTS.md), [DECORATIONS.md](../../DECORATIONS.md), [MINOR_DETAILS_AUDIT.md](../../MINOR_DETAILS_AUDIT.md) | World, shared entities, decorations |
| [RENDERING.md](../../RENDERING.md), [RENDER_FX.md](../../RENDER_FX.md), [MIRRORS.md](../../MIRRORS.md), [SKY_PERFORMANCE.md](../../SKY_PERFORMANCE.md), [MAP_PERFORMANCE.md](../../MAP_PERFORMANCE.md) | Rendering and performance |
| [AUDIO.md](../../AUDIO.md) | Audio |
| [FORMAT.md](../../FORMAT.md) | File formats |

## Testing and releases

| Document | About |
|---|---|
| [VALIDATION.md](../../VALIDATION.md), [VISIBILITY_TESTS.md](../../VISIBILITY_TESTS.md) | Verification records |
| [KNOWN_ISSUES.md](../../KNOWN_ISSUES.md) | Known limitations of the Looking Glass preview |
| [ROADMAP.md](../../ROADMAP.md), [RELEASE_PLAN.md](../../RELEASE_PLAN.md), [STEAM_GUIDE_PLAN.md](../../STEAM_GUIDE_PLAN.md) | Plans |
| [LEVEL_SWITCH_CRASH.md](../../LEVEL_SWITCH_CRASH.md) | A Windows crash investigation |

## About Looking Glass itself

[INSTALL.md](../../INSTALL.md), [CODE_SIGNING.md](../../CODE_SIGNING.md),
[WEBSITE.md](../../WEBSITE.md), [DEVELOPMENT_HISTORY.md](../../DEVELOPMENT_HISTORY.md) and
[media/gameplay](../../media/gameplay/README.md).
