//! The weapon selection bar: the groups of weapons in a row across the bottom, and above the one in
//! hand the others of its group. It is up for a while after the player changes weapon. Which
//! weapons there are, and their pictures, the game's data lists; the game gives the sizes.

#[derive(Debug)]
pub struct Bar {
    /// The file that lists the groups and their weapons.
    pub file: &'static str,
    /// The part of the 640 by 480 page it is drawn in, at the bottom in the middle.
    pub page: (f32, f32),
    /// The size of the weapon in hand, and of its group's number.
    pub item: (f32, f32),
    pub kind: (f32, f32),
    /// The space between two of the row, and between two of the column.
    pub gap: (f32, f32),
    /// How long it stays after a change.
    pub seconds: f32,
    /// The frames round the weapon in hand, with ammunition and without.
    pub frame: &'static str,
    pub dry_frame: &'static str,
    pub change_sound: &'static str,
}

#[derive(Debug, Default)]
pub struct Item {
    pub name: String,
    shader: String,
    selected: String,
    unavailable: String,
    no_ammo: String,
    /// Listed only when the player has it (`showonlyifvalid`, assumed to mean this).
    only_owned: bool,
}

#[derive(Debug, Default)]
pub struct Group {
    shader: String,
    selected: String,
    pub items: Vec<Item>,
}

/// A picture of the bar, by its shader, on the 640 by 480 page.
#[derive(Debug, PartialEq)]
pub struct Part {
    pub shader: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// What the player has of a weapon named in the list.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Has {
    Not,
    Loaded,
    Dry,
}

/// `typedef <n> { typeshader … item "<name>" itemshader … }`.
pub fn parse(text: &str) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or_default();
        let mut words = line.split_whitespace().map(|w| w.trim_matches('"'));
        let Some(key) = words.next() else { continue };
        let value = words.next().unwrap_or_default().to_owned();
        match key.to_ascii_lowercase().as_str() {
            "typedef" => {
                groups.push(Group::default());
                open = true;
            }
            "}" => open = false,
            _ => {
                let Some(group) = groups.last_mut().filter(|_| open) else { continue };
                match (key.to_ascii_lowercase().as_str(), group.items.last_mut()) {
                    ("typeshader", _) => group.shader = value,
                    ("typeselectedshader", _) => group.selected = value,
                    ("item", _) => group.items.push(Item { name: value.to_ascii_lowercase(), ..Item::default() }),
                    ("itemshader", Some(item)) => item.shader = value,
                    ("itemselectedshader", Some(item)) => item.selected = value,
                    ("itemnotavailableshader", Some(item)) => item.unavailable = value,
                    ("itemnoammoshader", Some(item)) => item.no_ammo = value,
                    ("showonlyifvalid", Some(item)) => item.only_owned = true,
                    _ => {}
                }
            }
        }
    }
    groups.retain(|g| !g.items.is_empty());
    groups
}

/// The pictures to draw, in order, with `held` in hand; none when the list doesn't have it.
pub fn layout(bar: &Bar, groups: &[Group], held: &str, has: impl Fn(&str) -> Has) -> Vec<Part> {
    let Some(current) = groups.iter().position(|g| g.items.iter().any(|i| i.name == held)) else { return Vec::new() };
    let part = |shader: &str, x: f32, y: f32, (w, h): (f32, f32)| Part { shader: shader.to_owned(), x, y, w, h };
    let left = (640. - bar.page.0) * 0.5;
    let (item_x, item_y) = (left + (bar.page.0 - bar.item.0) * 0.5, 480. - bar.item.1);
    // As many groups to each side as stay half the size or more and fit, each smaller by a quarter.
    let mut sizes = Vec::new();
    let (mut size, mut room) = (bar.kind, item_x - left);
    while sizes.len() * 2 + 2 < groups.len() {
        size = (size.0 * 0.75, size.1 * 0.75);
        room -= size.0 + bar.gap.0;
        if size.0 <= bar.kind.0 * 0.5 || room < 0. {
            break;
        }
        sizes.push(size);
    }
    let count = groups.len();
    let mut parts = Vec::new();
    let middle = |size: (f32, f32)| item_y + (bar.item.1 - size.1) * 0.5;
    let mut x = item_x;
    for (d, size) in sizes.iter().enumerate() {
        x -= size.0 + bar.gap.0;
        parts.push(part(&groups[(current + count - d - 1) % count].shader, x, middle(*size), *size));
    }
    parts.reverse();
    x = item_x + bar.item.0 + bar.gap.0;
    for (d, size) in sizes.iter().enumerate() {
        parts.push(part(&groups[(current + d + 1) % count].shader, x, middle(*size), *size));
        x += size.0 + bar.gap.0;
    }
    let small = (bar.item.0 * 0.5, bar.item.1 * 0.5);
    let listed: Vec<(&Item, Has)> = groups[current].items.iter().map(|i| (i, has(&i.name))).filter(|(i, has)| !i.only_owned || *has != Has::Not).collect();
    let mut y = item_y;
    for (item, has) in listed.iter().rev() {
        y -= small.1 + bar.gap.1;
        let in_hand = item.name == held;
        let shader = match has {
            _ if in_hand && *has != Has::Dry => &item.selected,
            Has::Not => &item.unavailable,
            Has::Dry => &item.no_ammo,
            Has::Loaded => &item.shader,
        };
        parts.push(part(shader, item_x + bar.item.0 * 0.5 - small.0 * 0.25, y, small));
        if in_hand {
            parts.push(part(if *has == Has::Dry { bar.dry_frame } else { bar.frame }, item_x, y, (bar.item.0, small.1)));
        }
    }
    if let Some((item, has)) = listed.iter().find(|(i, _)| i.name == held) {
        parts.push(part(if *has == Has::Dry { &item.no_ammo } else { &item.selected }, item_x, item_y, bar.item));
    }
    parts.push(part(&groups[current].selected, item_x, item_y, (bar.kind.0 * 0.5, bar.kind.1 * 0.5)));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: Bar = Bar { file: "", page: (250., 300.), item: (85., 42.), kind: (32., 32.), gap: (5., 2.), seconds: 2., frame: "frame", dry_frame: "dry", change_sound: "" };

    fn list() -> Vec<Group> {
        let mut text = String::new();
        for n in 1..=6 {
            text += &format!("typedef {n}\n{{\ntypeshader group-{n}\ntypeselectedshader lit-{n}\nitem \"W{n}a\"\nitemshader a{n}\nitemselectedshader A{n}\nitemnotavailableshader none\nitemnoammoshader dry{n}\nitem \"w{n}b\"\nitemshader b{n}\nitemselectedshader B{n}\nitemnotavailableshader none\nitem \"w{n}c\" // extra\nshowonlyifvalid w{n}c 1\nitemshader c{n}\n}}\n");
        }
        text += "// typedef 7\ntypedef 8\n{\ntypeshader empty\n}\n";
        parse(&text)
    }

    #[test]
    fn the_games_list_is_read_as_groups_of_weapons() {
        let groups = list();
        assert_eq!(groups.len(), 6);
        assert_eq!(groups[1].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["w2a", "w2b", "w2c"]);
    }

    #[test]
    fn the_weapons_of_the_group_in_hand_stand_over_it_and_the_groups_beside() {
        let groups = list();
        let has = |name: &str| if name.starts_with("w1") && name != "w1c" { Has::Loaded } else { Has::Not };
        let parts = layout(&BAR, &groups, "w1a", has);
        let shaders: Vec<&str> = parts.iter().map(|p| p.shader.as_str()).collect();
        // Two groups on each side, the nearest larger, round the ends of the list.
        assert_eq!(shaders, ["group-5", "group-6", "group-2", "group-3", "b1", "A1", "frame", "A1", "lit-1"]);
        assert_eq!((parts[0].w, parts[1].w, parts[2].w, parts[3].w), (18., 24., 24., 18.));
        assert_eq!((parts[0].x, parts[1].x, parts[2].x, parts[3].x), (225.5, 248.5, 367.5, 396.5));
        // The weapon in hand at the bottom in the middle, those of its group above, the first on top.
        assert_eq!((parts[7].x, parts[7].y, parts[7].w, parts[7].h), (277.5, 438., 85., 42.));
        assert!(parts[5].y < parts[4].y && parts[4].y == 415. && parts[5].y == 392.);
        // A weapon listed whatever is carried has its empty picture; one listed only when had has none.
        assert!(layout(&BAR, &groups, "w1a", |n| if n == "w1a" { Has::Loaded } else { Has::Not }).iter().any(|p| p.shader == "none"));
        assert!(layout(&BAR, &groups, "w1a", |_| Has::Loaded).iter().any(|p| p.shader == "c1"));
    }

    #[test]
    fn a_weapon_without_ammunition_is_marked_and_one_not_listed_shows_no_bar() {
        let groups = list();
        let parts = layout(&BAR, &groups, "w2a", |n| if n == "w2a" { Has::Dry } else { Has::Not });
        assert!(parts.iter().any(|p| p.shader == "dry") && parts.iter().filter(|p| p.shader == "dry2").count() == 2);
        assert!(layout(&BAR, &groups, "fists", |_| Has::Loaded).is_empty());
    }
}
