//! The Tactical Eye Display's numbers and names, and the screens for what happens, worked out from
//! cgamex86.dll, gamex86.dll and EF2.exe without running them; which things show on the display,
//! and how, is in the game's `global/gameplay.gdb`.
use crate::arena::script::arsenal::Pickup;
use crate::arena::script::display::Display;
use crate::arena::script::notices::Screens;

pub const DISPLAY: Display = Display {
    sight: 3000.,
    range: 1200.,
    study: (600., 1.5),
    fade: 0.25,
    typing: 0.6,
    frame: "hud/identification",
    objective: "MissionObjective",
    radar: "radarhud",
    radar_on: "ui_radarmode",
    radar_view: "ui_radarviewmode",
    notices: Some(&NOTICES),
    bar: Some(&super::inventory::BAR),
};

const NOTICES: Screens = Screens {
    item: "itemtexthud",
    item_stats: ["itemicon", "itemtext"],
    item_seconds: 2.,
    item_words,
    ammo_picture: "sysimg/icons/items/ammo_",
    objective_sign: "objectivenotify",
    objective_words: "objectivenotifytext",
    objective_seconds: 2.,
    head: "headhud",
    head_words: "headtexthud",
    words_widget: "dialogconsole",
    speech_setting: "ui_dialogdisplaymode",
    levels: "global/leveldefs.txt",
    within_level: "sublevelLoading",
    targeted: "targetedhud",
};

/// What gamex86.dll says of a thing taken; the `$$Key$$`s are the game's strings.
fn item_words(pickup: &Pickup, name: &str) -> String {
    match pickup {
        Pickup::Ammo(_, amount) => format!("$$PickedUp$$ {amount} $$Ammo-{name}$$"),
        Pickup::Health(amount) => format!("$$PickedUp$$ {amount:.0} $$Item-health$$"),
        Pickup::Armor(amount) => format!("$$PickedUp$$ {amount:.0} $$Item-Armor$$"),
        Pickup::Weapon(_) | Pickup::Secret => format!("$$PickedUpThe$$ $$Weapon-{name}$$"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_taken_is_named_in_the_games_words() {
        assert_eq!(item_words(&Pickup::Ammo("plasma".into(), 10), "Plasma"), "$$PickedUp$$ 10 $$Ammo-Plasma$$");
        assert_eq!(item_words(&Pickup::Health(25.), ""), "$$PickedUp$$ 25 $$Item-health$$");
        assert_eq!(item_words(&Pickup::Armor(10.), "BasicArmor"), "$$PickedUp$$ 10 $$Item-Armor$$");
        assert_eq!(item_words(&Pickup::Weapon("w".into()), "CompressionRifle"), "$$PickedUpThe$$ $$Weapon-CompressionRifle$$");
    }
}
