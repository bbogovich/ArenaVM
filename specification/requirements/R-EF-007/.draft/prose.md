**Requirement.** The player has the game's weapons and can restock.

**Rationale.** The user's test needs equipment for the player (SRC-5). `weapons.dat` and `items.dat` describe it.

**Verification.** It fails when a weapon can't be fired or restocked.

The times and distances of the seeking shot, and how fast and how far the scope closes, are read from the
game's program. That the seeking shot's sideways step is taken level is assumed.

Where a script's gift of health stops (C13) is read from the game's program. The doctor in voy6 gives 999, and the
player leaves with 100.
