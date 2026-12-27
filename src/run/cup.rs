//! The save of a Moth Cup run, as it stands between two matches. It goes into the career's
//! file, next to the season.
use crate::season::Crew;
use crate::seed::Seed;
use crate::settings::Settings;
use crate::upgrades::Deal;
use crate::*;

#[derive(Clone, PartialEq, Default, Debug)]
pub(crate) struct Cup {
    seed: String,
    stage: usize,
    /// That match was won, but nobody has picked a card for it.
    owed: bool,
    crew: Crew,
}

impl Cup {
    /// None once the run is over.
    pub(crate) fn of(game: &Game) -> Option<Self> {
        let owed = game.winner == Some(Side::Home);
        let over = game.phase == Phase::Summary
            || game.winner == Some(Side::Away)
            || (owed && game.is_final());
        (!over).then(|| Self {
            seed: game.seed.text().to_owned(),
            stage: game.stage,
            owed,
            crew: Crew::of(game),
        })
    }

    /// The run to go on with.
    pub(crate) fn game(&self, settings: &Settings) -> Option<Game> {
        let mut game = self.crew.game(settings, Seed::typed(&self.seed)?);
        game.stage = self.stage;
        if self.owed {
            game.deal = Deal::Win;
            game.phase = Phase::ChoosePlayer;
        }
        teams::line_up(&mut game);
        place_players(&mut game.players);
        Some(game)
    }

    pub(crate) fn to_lines(&self) -> String {
        let out = format!("cup={}|{}|{}\n", self.seed, self.stage, self.owed);
        out + &self.crew.to_lines("cup ")
    }

    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        let parts: Vec<&str> = value.split('|').collect();
        if let ("cup", [seed, stage, owed]) = (key, &parts[..]) {
            self.seed = (*seed).to_owned();
            self.stage = stage.parse().unwrap_or(0);
            self.owed = *owed == "true";
        } else if let Some(key) = key.strip_prefix("cup ") {
            self.crew.read_line(key, value);
        }
    }

    /// None if the file did not hold a whole run.
    pub(crate) fn usable(self) -> Option<Self> {
        // Nothing is owed after the final.
        let last = RUN_LENGTH - self.owed as usize;
        let whole = self.crew.is_whole()
            && (1..=last).contains(&self.stage)
            && Seed::typed(&self.seed).is_some();
        whole.then_some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Closes the game and opens it again.
    fn reopened(game: &Game) -> Game {
        let mut read = Cup::default();
        let saved = Cup::of(game).unwrap();
        for line in saved.to_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            read.read_line(key, value);
        }
        assert_eq!(read, saved);
        read.usable().unwrap().game(&Settings::default()).unwrap()
    }

    fn same(a: &Game, b: &Game) {
        assert!(a.phase == b.phase && a.stage == b.stage && a.deal == b.deal);
        assert!(a.seed == b.seed && a.fixtures == b.fixtures && a.season.is_none());
        assert!(a.results == b.results && a.team == b.team && a.picks == b.picks);
        assert_eq!(a.formations, b.formations);
        assert_eq!(a.players.len(), b.players.len());
        for (p, q) in a.players.iter().zip(&b.players) {
            let titles = |p: &Player| -> Vec<&str> { p.cards.iter().map(|c| c.title).collect() };
            assert!(p.name == q.name && p.role == q.role && p.person == q.person);
            assert!(titles(p) == titles(q) && p.bench == q.bench && p.run == q.run);
            assert_eq!(p.waited, q.waited);
            assert_eq!(p.stats.field_list(), q.stats.field_list());
            assert_eq!(p.stats.goal_list(), q.stats.goal_list());
        }
    }

    #[test]
    fn a_cup_run_goes_on_at_the_same_step_until_it_is_over() {
        let seed = Seed::typed("MOTHCUP").unwrap();
        let mut five = squad::Loadout::default();
        five.draw_people(&seed);
        five.name_team("Moth | = Eaten");
        five.formation = 3;
        let mut game = Game::start(&five, &Settings::default(), seed);
        for stage in 1..=RUN_LENGTH {
            // On the team sheet.
            assert_eq!(game.stage, stage);
            let back = reopened(&game);
            same(&back, &game);
            // From here on it is the run that was closed.
            game = back;
            game.kick_off();
            game.score = [2, 1];
            game.players[0].record.goals = 2;
            game.winner = Some(Side::Home);
            game.deal = Deal::Win;
            record::close_match(&mut game);
            if stage == RUN_LENGTH {
                break;
            }
            // Before the winners' card is picked: it is still owed, and the same three.
            let mut back = reopened(&game);
            game.phase = Phase::ChoosePlayer;
            same(&back, &game);
            for game in [&mut game, &mut back] {
                upgrades::upgrade_target(game, stage % 5);
                let card = game.cards[0];
                upgrades::take(&mut game.players[stage % 5], card);
                upgrades::next_match(game);
            }
            same(&back, &game);
        }
        assert!(Cup::of(&game).is_none(), "the cup is won");
    }

    #[test]
    fn a_lost_or_ended_run_and_a_damaged_save_are_not_gone_on_with() {
        let mut game = Game::new();
        game.winner = Some(Side::Away);
        assert!(Cup::of(&game).is_none());
        game.winner = None;
        game.phase = Phase::Summary;
        assert!(Cup::of(&game).is_none());
        game.phase = Phase::TeamSheet;
        let good = Cup::of(&game).unwrap();
        assert!(good.clone().usable().is_some());
        for (stage, owed) in [(0, false), (RUN_LENGTH + 1, false), (RUN_LENGTH, true)] {
            let bad = Cup {
                stage,
                owed,
                ..good.clone()
            };
            assert!(bad.usable().is_none());
        }
        let bad = Cup {
            crew: Crew::default(),
            ..good
        };
        assert!(bad.usable().is_none());
    }
}
