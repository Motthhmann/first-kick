//! The random numbers behind a match. In the game they come from Macroquad. Tests run side
//! by side, so each of them gets a source of its own: the same numbers every time, whatever
//! the others do.
#[cfg(not(test))]
pub(crate) use macroquad::rand::{gen_range, srand};

#[cfg(test)]
pub(crate) use own::{gen_range, srand};

#[cfg(test)]
mod own {
    use macroquad::rand::{RandGenerator, RandomRange};

    thread_local! {
        static SOURCE: RandGenerator = const { RandGenerator::new() };
    }

    pub(crate) fn srand(seed: u64) {
        SOURCE.with(|s| s.srand(seed));
    }

    pub(crate) fn gen_range<T: RandomRange>(low: T, high: T) -> T {
        SOURCE.with(|s| s.gen_range(low, high))
    }
}
