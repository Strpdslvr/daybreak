//! What Daybreak offers, as data. The menu, search, saving and undo all read this table.
pub enum Kind {
    Toggle,
    /// One of a few words.
    Pick(&'static [&'static str]),
    Range { min: i16, max: i16, step: i16, unit: &'static str },
    Ink,
    /// One of `KEYS`.
    Key(usize),
    Presets,
    /// The list of waypoints.
    Spots,
    /// The last death.
    Death,
    /// Why it does nothing here: not the player's own world.
    Held,
}
impl Kind {
    /// Whether it is a number in the settings file.
    pub fn stored(&self) -> bool {
        !matches!(self, Self::Key(_) | Self::Presets | Self::Spots | Self::Death | Self::Held)
    }
}
/// Keys the player can change here or in Controls, which keeps them.
pub struct Key {
    pub id: &'static str,
    pub default: &'static str,
    /// Its name in Controls, as a translation key.
    pub label: &'static str,
}
pub const MENU_KEY: usize = 0;
pub const MARK_KEY: usize = 1;
pub const ZOOM_KEY: usize = 2;
pub const BRIGHT_KEY: usize = 3;
pub const LIGHT_KEY: usize = 4;
pub static KEYS: [Key; 5] = [
    Key { id: "menu", default: "key.keyboard.right.shift", label: "daybreak.key.menu" },
    Key { id: "mark", default: "key.keyboard.b", label: "daybreak.key.mark" },
    Key { id: "zoom", default: "key.keyboard.c", label: "daybreak.key.zoom" },
    Key { id: "bright", default: "key.keyboard.n", label: "daybreak.key.bright" },
    Key { id: "light", default: "key.keyboard.h", label: "daybreak.key.light" },
];
pub struct Opt {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub default: i16,
}
pub struct Feature {
    pub key: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
    /// Other words people may search for.
    pub words: &'static str,
    /// Has no switch.
    pub fixed: bool,
    pub on: bool,
    /// Distance from its corner: 0 left or top, 1 right or bottom.
    pub place: Place,
    pub opts: &'static [Opt],
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    /// 0, 0.5 or 1 across and down the screen.
    pub anchor: [f32; 2],
    pub offset: [f32; 2],
}
const fn at(ax: f32, ay: f32, x: f32, y: f32) -> Place {
    Place { anchor: [ax, ay], offset: [x, y] }
}
const fn toggle(key: &'static str, label: &'static str, on: bool) -> Opt {
    Opt { key, label, kind: Kind::Toggle, default: on as i16 }
}
const INK: Opt = Opt { key: "ink", label: "Color", kind: Kind::Ink, default: 0 };
const LOOK: Opt = Opt { key: "look", label: "Background", kind: Kind::Pick(&["Plate", "None"]), default: 0 };
const SIZE: Opt = Opt { key: "size", label: "Size", kind: Kind::Pick(&["Small", "Normal", "Big"]), default: 1 };

pub const COORDS: usize = 0;
pub const CLOCK: usize = 1;
pub const COMPASS: usize = 2;
pub const SPEED: usize = 3;
pub const GEAR: usize = 4;
pub const SUPPLIES: usize = 5;
pub const EFFECTS: usize = 6;
pub const PICKS: usize = 7;
pub const HUNGER: usize = 8;
pub const SPOTS: usize = 9;
pub const DEATH: usize = 10;
pub const LIGHT: usize = 11;
pub const ZOOM: usize = 12;
pub const BRIGHT: usize = 13;
pub const FIRE: usize = 14;
pub const SETTINGS: usize = 15;
pub const COUNT: usize = 16;
/// The first ones draw something the player can move.
pub const ELEMENTS: usize = 8;
/// New in 0.3. Someone who updates finds these switched off: their screen stays as they made it.
pub const LATER: [usize; 6] = [COMPASS, SUPPLIES, PICKS, LIGHT, BRIGHT, FIRE];
pub const MAX_OPTS: usize = 8;

pub static FEATURES: [Feature; COUNT] = [
    Feature {
        key: "coords", group: "On screen", name: "Coordinates", icon: "item/map", fixed: false, on: true,
        desc: "Where you are, which way you face, and the biome.",
        words: "xyz position where am i location direction facing biome nether", place: at(0., 0., 6., 6.),
        opts: &[toggle("biome", "Biome and direction", true), toggle("nether", "Nether position", false), INK, LOOK, SIZE],
    },
    Feature {
        key: "clock", group: "On screen", name: "Clock", icon: "item/clock_20", fixed: false, on: true,
        desc: "The time in your world, so you know when to head home.",
        words: "time day night", place: at(1., 0., 6., 6.),
        opts: &[toggle("h24", "24-hour clock", false), toggle("day", "Day number", true), INK, LOOK, SIZE],
    },
    Feature {
        key: "compass", group: "On screen", name: "Compass", icon: "item/compass_20", fixed: false, on: false,
        desc: "Which way you look, with your waypoints and last death on it.",
        words: "direction north south east west heading bearing navigation", place: at(0.5, 0., 0., 6.),
        opts: &[toggle("marks", "Waypoints and last death", true), INK, LOOK, SIZE],
    },
    Feature {
        key: "speed", group: "On screen", name: "Speed", icon: "item/comparator", fixed: false, on: false,
        desc: "Frames per second, and the delay to the server.",
        words: "fps ping lag latency performance ms frames", place: at(0., 0., 6., 37.),
        opts: &[toggle("ping", "Ping", true), INK, LOOK, SIZE],
    },
    Feature {
        key: "gear", group: "On screen", name: "Armor and tools", icon: "item/diamond_chestplate", fixed: false, on: true,
        desc: "How much use is left in what you wear and hold.",
        words: "durability gear equipment pickaxe sword health", place: at(1., 1., 6., 6.),
        opts: &[
            Opt { key: "show", label: "Show", kind: Kind::Pick(&["Uses", "Percent"]), default: 0 },
            Opt { key: "warn", label: "Warn below", kind: Kind::Range { min: 0, max: 50, step: 5, unit: "%" }, default: 10 },
            INK, LOOK, SIZE,
        ],
    },
    Feature {
        key: "supplies", group: "On screen", name: "Supplies", icon: "item/bundle", fixed: false, on: false,
        desc: "How many you have left of what you hold and what you need on the way.",
        words: "inventory count arrows torches rockets totems blocks items slots free space total bag", place: at(1., 1., 6., 7.),
        opts: &[toggle("held", "What you hold", true), toggle("kit", "Arrows, torches and such", true), toggle("free", "Free slots", true), INK, LOOK, SIZE],
    },
    Feature {
        key: "effects", group: "On screen", name: "Effects", icon: "item/potion", fixed: false, on: true,
        desc: "Active potion effects and the time they have left.",
        words: "potion beacon timer speed strength buff", place: at(1., 0., 6., 26.),
        opts: &[Opt { key: "soon", label: "Blink before it ends", kind: Kind::Range { min: 0, max: 30, step: 5, unit: " s" }, default: 10 }, INK, LOOK, SIZE],
    },
    Feature {
        key: "picks", group: "On screen", name: "Pickups", icon: "item/hopper", fixed: false, on: true,
        desc: "What you just picked up, added together.",
        words: "items collected loot log feed inventory", place: at(0., 0.5, 6., 0.),
        opts: &[toggle("names", "Names", true), Opt { key: "stay", label: "Show for", kind: Kind::Range { min: 2, max: 8, step: 1, unit: " s" }, default: 4 }, INK, LOOK, SIZE],
    },
    Feature {
        key: "hunger", group: "On screen", name: "Hidden hunger", icon: "item/golden_carrot", fixed: false, on: true,
        desc: "A thin bar above your food shows saturation, which runs out first.",
        words: "saturation food hunger eat appleskin", place: at(0., 0., 0., 0.),
        opts: &[toggle("preview", "Preview what food gives", true)],
    },
    Feature {
        key: "spots", group: "In the world", name: "Waypoints", icon: "item/ender_eye", fixed: false, on: true,
        desc: "Mark a spot and find your way back to it. Click a name to change it.",
        words: "waypoint marker home base map location spot", place: at(0., 0., 0., 0.),
        opts: &[
            Opt { key: "list", label: "", kind: Kind::Spots, default: 0 },
            Opt { key: "names", label: "Show name", kind: Kind::Pick(&["Looking", "Always"]), default: 0 },
            Opt { key: "key", label: "Shortcut", kind: Kind::Key(MARK_KEY), default: 0 },
        ],
    },
    Feature {
        key: "death", group: "In the world", name: "Last death", icon: "item/recovery_compass_16", fixed: false, on: true,
        desc: "Marks where you died until you get your things back.",
        words: "die died grave items lost death", place: at(0., 0., 0., 0.),
        opts: &[Opt { key: "where", label: "", kind: Kind::Death, default: 0 }, toggle("clear", "Remove when I get there", true)],
    },
    Feature {
        key: "light", group: "In the world", name: "Safe light", icon: "item/lantern", fixed: false, on: false,
        desc: "Marks where monsters can appear. Red is always, blue is only at night.",
        words: "light level overlay spawn mobs monsters torch dark f7", place: at(0., 0., 0., 0.),
        opts: &[
            Opt { key: "key", label: "On and off", kind: Kind::Key(LIGHT_KEY), default: 0 },
            Opt { key: "far", label: "How far", kind: Kind::Range { min: 8, max: 24, step: 4, unit: " m" }, default: 16 },
            toggle("night", "Night spots too", true),
        ],
    },
    Feature {
        key: "zoom", group: "View", name: "Zoom", icon: "item/spyglass", fixed: false, on: true,
        desc: "Hold a key to look closer. Scroll to change how close.",
        words: "optifine fov spyglass magnify", place: at(0., 0., 0., 0.),
        opts: &[
            Opt { key: "key", label: "Hold to zoom", kind: Kind::Key(ZOOM_KEY), default: 0 },
            Opt { key: "by", label: "How close", kind: Kind::Range { min: 2, max: 10, step: 1, unit: "x" }, default: 4 },
            toggle("smooth", "Smooth", true),
        ],
    },
    Feature {
        key: "bright", group: "View", name: "Fullbright", icon: "item/glowstone_dust", fixed: false, on: false,
        desc: "See in the dark, as if every corner had a torch.",
        words: "gamma brightness night vision dark cave light", place: at(0., 0., 0., 0.),
        opts: &[
            Opt { key: "own", label: "", kind: Kind::Held, default: 0 },
            Opt { key: "key", label: "On and off", kind: Kind::Key(BRIGHT_KEY), default: 0 },
            Opt { key: "by", label: "Strength", kind: Kind::Range { min: 20, max: 100, step: 10, unit: "%" }, default: 100 },
        ],
    },
    Feature {
        key: "fire", group: "View", name: "Low fire", icon: "item/fire_charge", fixed: false, on: true,
        desc: "Flames cover less of your view when you burn.",
        words: "burning lava overlay flames", place: at(0., 0., 0., 0.),
        opts: &[Opt { key: "how", label: "Flames", kind: Kind::Pick(&["Low", "Hidden"]), default: 0 }],
    },
    Feature {
        key: "menu", group: "Daybreak", name: "Settings", icon: "block/sunflower_front", fixed: true, on: true,
        desc: "How the menu itself looks and sounds.",
        words: "daybreak preset minimal survival everything sound motion animation blur key menu", place: at(0., 0., 0., 0.),
        opts: &[
            Opt { key: "presets", label: "Start again from", kind: Kind::Presets, default: 0 },
            toggle("sounds", "Menu sounds", true),
            Opt { key: "motion", label: "Motion", kind: Kind::Pick(&["Full", "Less"]), default: 0 },
            Opt { key: "blur", label: "Blur", kind: Kind::Range { min: 0, max: 10, step: 1, unit: "" }, default: 5 },
            Opt { key: "key", label: "Open the menu", kind: Kind::Key(MENU_KEY), default: 0 },
        ],
    },
];

pub struct Preset {
    pub name: &'static str,
    pub desc: &'static str,
    pub on: [bool; COUNT],
    pub icons: &'static [&'static str],
}
pub static PRESETS: [Preset; 3] = [
    // coords, clock, compass, speed, gear, supplies, effects, picks, hunger, spots, death, light, zoom, bright, fire, menu.
    // Safe light and fullbright are for moments, not for always, so no preset starts them.
    Preset { name: "Minimal", desc: "Just where and when", on: [true, true, false, false, false, false, false, false, false, false, false, false, true, false, false, true], icons: &["item/map", "item/clock_20"] },
    Preset { name: "Survival", desc: "Gear, food and the way home", on: [true, true, false, false, true, false, true, true, true, true, true, false, true, false, true, true], icons: &["item/map", "item/diamond_chestplate", "item/golden_carrot", "item/ender_eye"] },
    Preset { name: "Everything", desc: "All of it, trim later", on: [true, true, true, true, true, true, true, true, true, true, true, false, true, false, true, true], icons: &["item/compass_20", "item/comparator", "item/diamond_chestplate", "item/bundle", "item/spyglass"] },
];

/// How well `query` (lower case) finds a feature: lower is better, `None` is no match.
pub fn score(f: &Feature, query: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(0);
    }
    let name = f.name.to_lowercase();
    match name.find(query) {
        Some(0) => Some(0),
        Some(i) if name.as_bytes()[i - 1] == b' ' => Some(1),
        Some(_) => Some(2),
        None if f.words.split(' ').any(|w| w.starts_with(query)) || (query.len() > 2 && f.words.contains(query)) => Some(3),
        None => None,
    }
}
pub fn find(query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut hits: Vec<(u8, usize)> = FEATURES.iter().enumerate().filter_map(|(i, f)| Some((score(f, &query)?, i))).collect();
    hits.sort();
    hits.into_iter().map(|h| h.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn people_find_things_in_their_own_words() {
        assert_eq!(find("where am i"), [COORDS]);
        assert_eq!(find("XYZ"), [COORDS]);
        assert_eq!(find("fps"), [SPEED]);
        assert_eq!(find("dura"), [GEAR]);
        assert_eq!(find("tools"), [GEAR]);
        assert_eq!(find("saturation"), [HUNGER]);
        assert_eq!(find("home"), [SPOTS]);
        assert_eq!(find("died"), [DEATH]);
        assert_eq!(find("optifine"), [ZOOM]);
        assert_eq!(find("gamma"), [BRIGHT]);
        assert_eq!(find("north"), [COMPASS]);
        assert_eq!(find("spawn"), [LIGHT]);
        assert_eq!(find("torches"), [SUPPLIES]);
        assert_eq!(find("zzz"), [] as [usize; 0]);
        assert_eq!(find("").len(), COUNT);
    }
    #[test]
    fn a_name_beats_a_keyword() {
        // "speed" is also a word for Effects.
        assert_eq!(find("speed")[0], SPEED);
    }
    #[test]
    fn the_table_is_sound() {
        for f in &FEATURES {
            assert!(f.opts.len() <= MAX_OPTS);
            for o in f.opts {
                if let Kind::Range { min, max, step, .. } = o.kind {
                    assert!(min <= o.default && o.default <= max && (max - min) % step == 0);
                }
            }
        }
    }
}