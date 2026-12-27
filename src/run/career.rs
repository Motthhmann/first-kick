//! What lasts longer than a run: what you did so far, the academy, the leagues you won,
//! and the season and the cup run you are in. It has a small file of its own.
use crate::academy::Academy;
use crate::cup::Cup;
use crate::season::Saved;
use crate::unlocks::{self, TASKS};
use crate::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Default, Debug)]
pub(crate) struct Career {
    /// How often things were done, by the names in `unlocks`.
    counts: BTreeMap<String, u32>,
    /// Prizes won since somebody last looked.
    pub(crate) news: Vec<&'static str>,
    pub(crate) coins: u32,
    pub(crate) academy: Academy,
    /// The season that is being played, as it was at the last stop.
    pub(crate) season: Option<Saved>,
    /// The same for the Moth Cup.
    pub(crate) cup: Option<Cup>,
    /// Testers can open everything. It is not kept.
    pub(crate) open_all: bool,
    /// The password was typed, so the test tools show in the main menu.
    pub(crate) tester: bool,
}

impl Career {
    pub(crate) fn count(&self, name: &str) -> u32 {
        self.counts.get(name).copied().unwrap_or(0)
    }

    pub(crate) fn set_count(&mut self, name: &str, times: u32) {
        self.counts.insert(name.to_owned(), times);
    }

    /// Adds up what was done. Returns the prizes that brought.
    pub(crate) fn record(&mut self, deeds: Vec<(String, u32)>) -> Vec<&'static str> {
        let open = |career: &Career| -> Vec<&'static str> {
            let done = TASKS.iter().filter(|t| t.progress(career) >= t.need);
            done.map(|t| t.prize.name()).collect()
        };
        let before = open(self);
        for (name, times) in deeds {
            *self.counts.entry(name).or_default() += times;
        }
        let mut fresh = open(self);
        fresh.retain(|name| !before.contains(name));
        self.news.extend(&fresh);
        fresh
    }

    /// Leagues are won one after another. The first is always open.
    pub(crate) fn league_open(&self, league: usize) -> bool {
        league == 0 || self.open_all || self.count(&format!("league {league}")) > 0
    }

    fn to_text(&self) -> String {
        let mut out = format!("coins={}\ntester={}\n", self.coins, self.tester);
        for (name, times) in &self.counts {
            out += &format!("count={name}|{times}\n");
        }
        for name in &self.news {
            out += &format!("news={name}\n");
        }
        out += &self.academy.to_lines();
        if let Some(season) = &self.season {
            out += &season.to_lines();
        }
        if let Some(cup) = &self.cup {
            out += &cup.to_lines();
        }
        out
    }

    // Lines that make no sense are left out.
    fn from_text(text: &str) -> Self {
        let mut career = Self::default();
        let mut season = Saved::default();
        let mut cup = Cup::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "coins" => career.coins = value.parse().unwrap_or(0),
                "tester" => career.tester = value == "true",
                "count" => {
                    let split = value.rsplit_once('|');
                    if let Some((name, times)) = split.and_then(|(n, t)| Some((n, t.parse().ok()?)))
                    {
                        career.counts.insert(name.to_owned(), times);
                    }
                }
                "news" => {
                    let known = TASKS.iter().map(|t| t.prize.name()).find(|n| *n == value);
                    career.news.extend(known);
                }
                _ => {
                    career.academy.read_line(key, value);
                    season.read_line(key, value);
                    cup.read_line(key, value);
                }
            }
        }
        career.academy.mend();
        career.season = season.usable(&career.academy);
        career.cup = cup.usable();
        career
    }

    pub(crate) fn load() -> Self {
        let text = file().and_then(|path| std::fs::read_to_string(path).ok());
        let career = Self::from_text(&text.unwrap_or_default());
        unlocks::apply(&career);
        career
    }

    /// A failed write is reported but never stops the game.
    pub(crate) fn save(&self) {
        let Some(path) = file() else {
            return;
        };
        let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
        // Written next to the old one first, so a power cut never leaves half a file.
        let draft = path.with_extension("new");
        let written = folder
            .and_then(|_| std::fs::write(&draft, self.to_text()))
            .and_then(|_| std::fs::rename(&draft, &path));
        if let Err(error) = written {
            eprintln!("could not write {}: {error}", path.display());
        }
    }
}

fn file() -> Option<PathBuf> {
    settings::file().map(|path| path.with_file_name("career.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::season::Season;

    #[test]
    fn a_career_survives_saving_and_a_damaged_file_starts_a_new_one() {
        let mut career = Career {
            coins: 77,
            tester: true,
            ..Career::default()
        };
        career.record(vec![
            ("tackles".to_owned(), 14),
            ("beat:Cloud Nine".to_owned(), 2),
        ]);
        career.academy.found("SEASON");
        let season = Season::draw(seed::Seed::typed("ROUTE").unwrap(), 1, 2);
        let mut game = Game::new();
        for (p, m) in game.players.iter_mut().zip(&career.academy.members) {
            p.id = m.id;
        }
        career.season = Some(Saved::of(&season, &game));
        // A file from before cup runs were kept.
        assert_eq!(Career::from_text(&career.to_text()), career);
        career.cup = Cup::of(&Game::new());
        assert!(career.cup.is_some());
        assert_eq!(Career::from_text(&career.to_text()), career);
        let broken = "coins=-4\ncount=|\ncount=x|y\nnews=Nothing\nmember=1|2\nseason=\ncup=|\ncup starter=1\n===\n\u{0}";
        let read = Career::from_text(broken);
        assert!(read.coins == 0 && read.news.is_empty() && read.season.is_none());
        assert!(read.cup.is_none());
        assert!(!read.academy.members.is_empty(), "there is always a squad");
    }

    #[test]
    fn leagues_open_one_after_another() {
        let mut career = Career::default();
        assert!(career.league_open(0) && !career.league_open(1));
        career.record(vec![("league 1".to_owned(), 1)]);
        assert!(career.league_open(1) && !career.league_open(2));
    }
}
