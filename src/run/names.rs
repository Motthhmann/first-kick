//! What your players are called. Mostly everyday names, with a famous footballer now
//! and then. `assets/names.txt` holds them: ordinary ones above the line of dashes,
//! famous ones below. Add as many as you like, up to 11 letters each.
use macroquad::rand::RandGenerator;
use std::sync::LazyLock;

static NAMES: LazyLock<[Vec<&str>; 2]> = LazyLock::new(|| {
    let text = include_str!("../../assets/names.txt");
    let (ordinary, famous) = text.split_once("---").unwrap_or((text, ""));
    [ordinary, famous].map(|part| part.split_whitespace().collect())
});

// How often a player is named after someone famous.
const FAMOUS_PERCENT: u32 = 22;

/// A name nobody in `taken` has.
pub(crate) fn draw(stream: &RandGenerator, taken: &[&str]) -> &'static str {
    loop {
        let famous = stream.gen_range(0, 100) < FAMOUS_PERCENT;
        let list = &NAMES[famous as usize];
        let name = list[stream.gen_range(0, list.len())];
        if !taken.contains(&name) {
            return name;
        }
    }
}

/// A name from the save file. One that is on none of the lists is kept, if it could be one.
pub(crate) fn known(name: &str) -> Option<&'static str> {
    if let Some(name) = NAMES.iter().flatten().find(|n| **n == name) {
        return Some(name);
    }
    let usable = !name.is_empty() && name.len() <= 12 && name.chars().all(char::is_alphanumeric);
    // Once per name when the game starts, and never again.
    usable.then(|| &*Box::leak(name.to_owned().into_boxed_str()))
}

/// The longest a team's name can be, so it fits next to the score.
pub(crate) const LONGEST_CLUB: usize = 18;

const FIRST: [&str; 40] = [
    "Muddy Knees",
    "Top Corner",
    "Half Time",
    "Wet Socks",
    "Sunday",
    "Back Garden",
    "Bus Stop",
    "Crossbar",
    "Night Shift",
    "Corner Shop",
    "Puddle Lane",
    "Loose Change",
    "Cold Tea",
    "Left Foot",
    "Jumpers",
    "Car Park",
    "Odd Socks",
    "Moonlight",
    "Lamp Post",
    "Dust Bowl",
    "Extra Time",
    "Toe Poke",
    "Gravel",
    "Rooftop",
    "Thunder",
    "Pigeon",
    "Biscuit",
    "Lucky Coin",
    "Paper Moon",
    "Old Mill",
    "Harbour",
    "Tin Roof",
    "Windmill",
    "Red Brick",
    "Low Tide",
    "Velcro",
    "Chimney",
    "Marmalade",
    "Lantern",
    "Kerbside",
];
const LAST: [&str; 10] = [
    "FC",
    "United",
    "Rovers",
    "City",
    "Town",
    "Athletic",
    "Albion",
    "Wanderers",
    "Rangers",
    "Five",
];

/// A name for the whole team, for whoever has not thought of one.
pub(crate) fn club(stream: &RandGenerator) -> String {
    loop {
        let first = FIRST[stream.gen_range(0, FIRST.len())];
        let last = LAST[stream.gen_range(0, LAST.len())];
        let name = format!("{first} {last}");
        if name.len() <= LONGEST_CLUB {
            return name;
        }
    }
}

/// Whether a letter can be part of a team's name: anything the typeface has.
pub(crate) fn fits_club(letter: char) -> bool {
    letter == ' ' || letter.is_ascii_graphic() || ('\u{c0}'..='\u{17f}').contains(&letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_always_founds_the_same_club() {
        let club = |n: usize| {
            super::club(
                &crate::seed::Seed::typed("TOPBINS")
                    .unwrap()
                    .stream("team", n),
            )
        };
        assert_eq!(club(0), club(0));
        let mut all: Vec<String> = (0..200).map(club).collect();
        assert!(all.iter().all(|name| name.chars().all(fits_club)));
        all.sort();
        all.dedup();
        assert!(all.len() > 100, "{}", all.len());
        assert!(!fits_club('\n') && fits_club('\u{e9}'));
    }

    #[test]
    fn the_name_list_is_large_and_every_name_fits_and_is_unique() {
        let mut all: Vec<&str> = NAMES.iter().flatten().copied().collect();
        assert!(
            NAMES[0].len() > 900 && NAMES[1].len() > 200,
            "{}",
            all.len()
        );
        for name in &all {
            assert!((2..=11).contains(&name.len()), "{name}");
            assert!(name.chars().all(|c| c.is_ascii_alphabetic()), "{name}");
        }
        let count = all.len();
        all.sort();
        for pair in all.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        assert_eq!(all.len(), count);
    }
}
