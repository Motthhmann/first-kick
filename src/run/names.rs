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

#[cfg(test)]
mod tests {
    use super::*;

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
