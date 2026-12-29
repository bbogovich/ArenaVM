//! The weapon selection bar: ui/inventoryhud.urc has its sizes, global/inventory.scr its weapons,
//! and EF2.exe the spacing and the two seconds it stays; the places are those it works out
//! (`0x4227dc` and `0x421360`).
use crate::arena::script::weapon_bar::Bar;

pub const BAR: Bar = Bar {
    file: "global/inventory.scr",
    page: (250., 300.),
    item: (85., 42.),
    kind: (32., 32.),
    gap: (5., 2.),
    seconds: 2.,
    frame: "inv-selection",
    dry_frame: "inv-selection-noAmmo",
    change_sound: "sound/misc/menu/change.wav",
};
