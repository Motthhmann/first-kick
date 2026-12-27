//! What each player did: counted during a match, added up over a run, and turned
//! into a match rating out of 10.
use crate::*;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(crate) struct Record {
    pub(crate) matches: u32,
    pub(crate) goals: u32,
    /// Those from further out than most would shoot.
    pub(crate) long_goals: u32,
    pub(crate) own_goals: u32,
    pub(crate) assists: u32,
    pub(crate) shots: u32,
    pub(crate) on_target: u32,
    pub(crate) passes: u32,
    pub(crate) passes_done: u32,
    /// Passes through the air.
    pub(crate) high: u32,
    pub(crate) high_done: u32,
    pub(crate) crosses_done: u32,
    /// Passes that a teammate took a shot from.
    pub(crate) key_passes: u32,
    /// Balls won off an opponent, by a slide or by pressure.
    pub(crate) tackles: u32,
    pub(crate) interceptions: u32,
    /// Defenders beaten with a skill move.
    pub(crate) dribbles: u32,
    pub(crate) lost: u32,
    /// High balls met in the air.
    pub(crate) headers: u32,
    pub(crate) saves: u32,
    pub(crate) held: u32,
    pub(crate) conceded: u32,
    pub(crate) wins: u32,
    // Sum of match ratings, so the average can be worked out.
    ratings: f32,
}

impl Record {
    // Everything that adds up, always in this order.
    fn counts(&mut self) -> [&mut u32; 21] {
        [
            &mut self.goals,
            &mut self.long_goals,
            &mut self.own_goals,
            &mut self.assists,
            &mut self.shots,
            &mut self.on_target,
            &mut self.passes,
            &mut self.passes_done,
            &mut self.high,
            &mut self.high_done,
            &mut self.crosses_done,
            &mut self.key_passes,
            &mut self.tackles,
            &mut self.interceptions,
            &mut self.dribbles,
            &mut self.lost,
            &mut self.headers,
            &mut self.saves,
            &mut self.held,
            &mut self.conceded,
            &mut self.wins,
        ]
    }

    /// Adds a finished match to a run.
    pub(crate) fn add(&mut self, m: &Record, rating: f32) {
        self.matches += 1;
        self.ratings += rating;
        let mut one = *m;
        for (total, value) in self.counts().into_iter().zip(one.counts()) {
            *total += *value;
        }
    }

    /// A run in one line, for the save file.
    pub(crate) fn to_text(self) -> String {
        let mut own = self;
        let counts: Vec<String> = own.counts().iter().map(|n| n.to_string()).collect();
        format!("{},{},{}", self.matches, self.ratings, counts.join(","))
    }

    pub(crate) fn from_text(text: &str) -> Self {
        let mut run = Self::default();
        let mut parts = text.split(',');
        run.matches = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        let ratings: Option<f32> = parts.next().and_then(|n| n.parse().ok());
        run.ratings = ratings.filter(|r| r.is_finite()).unwrap_or(0.0);
        for (slot, value) in run.counts().into_iter().zip(parts) {
            *slot = value.parse().unwrap_or(0);
        }
        run
    }

    /// The average rating over a run.
    pub(crate) fn average(&self) -> f32 {
        self.ratings / self.matches.max(1) as f32
    }

    /// Out of 10, starting from a plain 6 as football ratings do. `result` is 1 for
    /// a win, -1 for a defeat and 0 while the match is still going.
    pub(crate) fn rating(&self, keeper: bool, result: f32) -> f32 {
        let n = |count: u32| count as f32;
        let missed = n(self.shots.saturating_sub(self.on_target));
        // Accuracy counts for more the more passes there were.
        let accuracy = n(self.passes_done) / n(self.passes.max(1)) - 0.75;
        let passing = accuracy * 1.2 * (n(self.passes) / 8.0).min(1.0)
            + (0.05 * n(self.passes_done)).min(0.6)
            + 0.05 * n(self.high_done)
            + 0.10 * n(self.crosses_done)
            + 0.15 * n(self.key_passes);
        let attack = 0.90 * n(self.goals)
            + 0.65 * n(self.assists)
            + 0.10 * n(self.on_target.saturating_sub(self.goals))
            - 0.08 * missed
            + 0.10 * n(self.dribbles);
        let defence = 0.28 * n(self.tackles) + 0.22 * n(self.interceptions) - 0.10 * n(self.lost);
        let mut total = 6.0 + passing + attack + defence - 1.0 * n(self.own_goals) + 0.3 * result;
        if keeper {
            total += 0.32 * n(self.saves) + 0.10 * n(self.held) - 0.40 * n(self.conceded);
            if self.conceded == 0 && result > 0.0 {
                total += 0.6;
            }
        }
        total.clamp(3.0, 10.0)
    }
}

/// How the match ended for this side: 1 won, -1 lost, 0 not over yet.
pub(crate) fn result_for(game: &Game, side: Side) -> f32 {
    match game.winner {
        Some(winner) if winner == side => 1.0,
        Some(_) => -1.0,
        None => 0.0,
    }
}

pub(crate) fn rating_of(game: &Game, i: usize) -> f32 {
    let p = &game.players[i];
    p.record.rating(p.keeper, result_for(game, p.side))
}

/// Whoever had the best match, on either side.
pub(crate) fn best_player(game: &Game) -> usize {
    (0..game.players.len())
        .max_by(|a, b| rating_of(game, *a).total_cmp(&rating_of(game, *b)))
        .unwrap_or(0)
}

/// Adds the finished match to every home player's run.
pub(crate) fn close_match(game: &mut Game) {
    let won = (game.winner == Some(Side::Home)) as u32;
    for i in 0..5 {
        let rating = rating_of(game, i);
        let p = &mut game.players[i];
        p.record.wins = won;
        p.run.add(&p.record, rating);
    }
    game.results.push(game.score);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratings_reward_what_a_player_did() {
        let quiet = Record::default().rating(false, 0.0);
        assert_eq!(quiet, 6.0);
        let rate = |r: Record| r.rating(false, 0.0);
        let scorer = rate(Record {
            goals: 1,
            shots: 1,
            on_target: 1,
            ..Default::default()
        });
        let hat_trick = rate(Record {
            goals: 3,
            shots: 3,
            on_target: 3,
            assists: 1,
            ..Default::default()
        });
        let wasteful = rate(Record {
            shots: 5,
            passes: 8,
            passes_done: 3,
            lost: 3,
            ..Default::default()
        });
        let tidy = rate(Record {
            passes: 8,
            passes_done: 8,
            tackles: 2,
            ..Default::default()
        });
        assert!(wasteful < quiet && quiet < scorer && scorer < hat_trick);
        assert!(tidy > quiet && hat_trick <= 10.0);
        let keeper = Record {
            saves: 4,
            ..Default::default()
        };
        let beaten = Record {
            conceded: 3,
            ..Default::default()
        };
        assert!(keeper.rating(true, 1.0) > 7.5 && beaten.rating(true, -1.0) < 5.5);
    }

    #[test]
    fn a_run_adds_up_its_matches() {
        let mut run = Record::default();
        let m = Record {
            goals: 2,
            passes: 5,
            ..Default::default()
        };
        run.add(&m, 8.0);
        run.add(&m, 6.0);
        assert!(run.matches == 2 && run.goals == 4 && run.passes == 10);
        assert_eq!(run.average(), 7.0);
        assert_eq!(Record::from_text(&run.to_text()), run);
        assert_eq!(Record::from_text("nonsense"), Record::default());
    }
}
