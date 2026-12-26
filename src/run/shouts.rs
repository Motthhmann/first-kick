//! What players shout, from `assets/shouts.txt`.
use macroquad::rand::gen_range;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mood {
    Goal,
    Chant,
    Concede,
    Win,
    Loss,
}

const HEADINGS: [&str; 5] = ["[goal]", "[chant]", "[concede]", "[win]", "[loss]"];

static POOLS: LazyLock<[Vec<&str>; 5]> = LazyLock::new(|| {
    let mut pools = [const { Vec::new() }; 5];
    let mut pool = 0;
    for line in include_str!("../../assets/shouts.txt").lines() {
        let line = line.trim();
        if let Some(n) = HEADINGS.iter().position(|h| *h == line) {
            pool = n;
        } else if !line.is_empty() && !line.starts_with('#') {
            pools[pool].push(line);
        }
    }
    pools
});

/// A line for this mood that is not among the last ones in `heard`.
pub(crate) fn pick(mood: Mood, name: &str, heard: &mut Vec<&'static str>) -> String {
    let pool = &POOLS[mood as usize];
    let mut line = pool[gen_range(0, pool.len())];
    for _ in 0..20 {
        if !heard.contains(&line) {
            break;
        }
        line = pool[gen_range(0, pool.len())];
    }
    heard.push(line);
    if heard.len() > 60 {
        heard.remove(0);
    }
    let line = line.replace("{name}", name);
    // Joy is loud. Sorrow is not.
    if matches!(mood, Mood::Concede | Mood::Loss) {
        line
    } else {
        line.to_uppercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_plenty_to_shout_and_it_fits() {
        for (pool, least) in POOLS.iter().zip([60, 35, 50, 25, 25]) {
            assert!(pool.len() >= least, "{}", pool.len());
            for (n, line) in pool.iter().enumerate() {
                assert!(line.len() <= 44 && line.is_ascii(), "{line}");
                assert!(!pool[..n].contains(line), "{line} is there twice");
            }
        }
    }

    #[test]
    fn a_line_names_the_scorer_and_does_not_come_back_soon() {
        let mut heard = Vec::new();
        let lines: Vec<String> = (0..30)
            .map(|_| pick(Mood::Goal, "Ada", &mut heard))
            .collect();
        for (n, line) in lines.iter().enumerate() {
            assert!(!line.contains('{') && *line == line.to_uppercase());
            assert!(!lines[..n].contains(line), "{line}");
        }
    }
}
