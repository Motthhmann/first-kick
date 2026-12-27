//! Seeds. A short code decides everything about a run that is not down to play: the
//! opponents and their order, your players' names, your team's name unless you gave it one,
//! and which cards are dealt. The same
//! seed with the same choices always gives the same run.
use crate::luck::gen_range;
use macroquad::rand::RandGenerator;

pub(crate) const LONGEST: usize = 12;
// Nothing that is easily mistaken for something else, such as 0 and O.
const LETTERS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Seed(String);

impl Seed {
    pub(crate) fn random() -> Self {
        let letter = |_| LETTERS[gen_range(0, LETTERS.len())] as char;
        Self((0..6).map(letter).collect())
    }

    /// Any word works, so friends can share one. None if nothing usable was typed.
    pub(crate) fn typed(text: &str) -> Option<Self> {
        let usable = text.chars().filter(char::is_ascii_alphanumeric);
        let text: String = usable.take(LONGEST).collect();
        (!text.is_empty()).then(|| Self(text.to_ascii_uppercase()))
    }

    pub(crate) fn text(&self) -> &str {
        &self.0
    }

    /// Random numbers for one purpose. Each purpose has its own, so using more of
    /// one never changes another.
    pub(crate) fn stream(&self, purpose: &str, number: usize) -> RandGenerator {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let number = number.to_le_bytes();
        for byte in self.0.bytes().chain(purpose.bytes()).chain(number) {
            hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
        // Similar seeds must not give similar numbers.
        hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let out = RandGenerator::new();
        out.srand(hash ^ (hash >> 31));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_repeats_itself_and_ignores_case_and_punctuation() {
        let draw = |text: &str, purpose: &str, n: usize| -> Vec<u32> {
            let stream = Seed::typed(text).unwrap().stream(purpose, n);
            (0..8).map(|_| stream.gen_range(0, 1000)).collect()
        };
        assert_eq!(draw("Top Bins!", "cards", 3), draw("TOPBINS", "cards", 3));
        for other in [
            draw("TOPBIN", "cards", 3),
            draw("TOPBINS", "names", 3),
            draw("TOPBINS", "cards", 4),
        ] {
            assert_ne!(draw("TOPBINS", "cards", 3), other);
        }
        assert!(Seed::typed(" -!").is_none());
        assert_eq!(
            Seed::typed("abcdefghijklmnop").unwrap().text().len(),
            LONGEST
        );
        assert_eq!(Seed::typed(Seed::random().text()).unwrap().text().len(), 6);
    }
}
