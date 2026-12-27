//! Match statistics: collected in every match, shown with F3, saved to a CSV
//! file, and gathered without a window by `--diagnose N`.
use crate::*;
use std::fmt::Write as _;
use std::io::Write as _;

// One file per version, because new versions can add columns.
pub(crate) const CSV_FILE: &str = concat!("diagnostics-", env!("CARGO_PKG_VERSION"), ".csv");

#[derive(Clone, Copy, Default)]
pub(crate) struct TeamStats {
    pub(crate) goals: u32,
    pub(crate) central_goals: u32,
    pub(crate) shots: u32,
    pub(crate) central_shots: u32,
    pub(crate) passes: u32,
    pub(crate) passes_done: u32,
    pub(crate) crosses: u32,
    pub(crate) crosses_done: u32,
    pub(crate) throughs: u32,
    pub(crate) throughs_done: u32,
    pub(crate) intercepted: u32,
    pub(crate) curled: u32,
    pub(crate) on_target: u32,
    pub(crate) saves: u32,
    pub(crate) held: u32,
    pub(crate) knock_ons: u32,
    pub(crate) skill_moves: u32,
    pub(crate) beaten: u32,
    pub(crate) one_twos: u32,
    pub(crate) powers: u32,
    pub(crate) called_runs: u32,
    pub(crate) turnovers: u32,
    pub(crate) slides: u32,
    pub(crate) slides_won: u32,
    pub(crate) pressure_wins: u32,
    pub(crate) possession: f32,
    pub(crate) corner_time: f32,
    pub(crate) longest_hold: f32,
    // Sum over time of the average distance to the nearest teammate.
    spacing_time: f32,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct MatchStats {
    pub(crate) teams: [TeamStats; 2],
    pub(crate) seconds: f32,
    // Time with five or more of the eight outfield players close to the ball.
    pub(crate) crowded: f32,
}

// Every number in the report and the CSV comes from this one list.
type Metric = (&'static str, fn(&TeamStats, f32) -> f32);
const METRICS: [Metric; 30] = [
    ("goals", |t, _| t.goals as f32),
    ("central_goals", |t, _| t.central_goals as f32),
    ("shots", |t, _| t.shots as f32),
    ("central_shots", |t, _| t.central_shots as f32),
    ("on_target", |t, _| t.on_target as f32),
    ("saves", |t, _| t.saves as f32),
    ("saves_held", |t, _| t.held as f32),
    ("passes", |t, _| t.passes as f32),
    ("passes_done", |t, _| t.passes_done as f32),
    ("pass_pct", |t, _| {
        100.0 * t.passes_done as f32 / t.passes.max(1) as f32
    }),
    ("crosses", |t, _| t.crosses as f32),
    ("crosses_done", |t, _| t.crosses_done as f32),
    ("throughs", |t, _| t.throughs as f32),
    ("throughs_done", |t, _| t.throughs_done as f32),
    ("intercepted", |t, _| t.intercepted as f32),
    ("curled_kicks", |t, _| t.curled as f32),
    ("knock_ons", |t, _| t.knock_ons as f32),
    ("skill_moves", |t, _| t.skill_moves as f32),
    ("defenders_beaten", |t, _| t.beaten as f32),
    ("one_twos", |t, _| t.one_twos as f32),
    ("powers", |t, _| t.powers as f32),
    ("called_runs", |t, _| t.called_runs as f32),
    ("turnovers", |t, _| t.turnovers as f32),
    ("slides", |t, _| t.slides as f32),
    ("slides_won", |t, _| t.slides_won as f32),
    ("pressure_wins", |t, _| t.pressure_wins as f32),
    ("possession_pct", |t, s| 100.0 * t.possession / s),
    ("corner_seconds", |t, _| t.corner_time),
    ("longest_hold", |t, _| t.longest_hold),
    ("spacing_px", |t, s| t.spacing_time / s),
];

/// Central means in line with the penalty box, not out toward the touchline.
pub(crate) fn is_central(pos: Vec2) -> bool {
    (pos.y - H * 0.5).abs() < (H - 68.0) * 0.215
}

pub(crate) fn sample(game: &mut Game, dt: f32) {
    let near_ball = game
        .players
        .iter()
        .filter(|p| !p.keeper && p.pos.distance(game.ball.pos) < 150.0)
        .count();
    game.stats.seconds += dt;
    if near_ball >= 5 {
        game.stats.crowded += dt;
    }
    for side in [Side::Home, Side::Away] {
        let team: Vec<Vec2> = game
            .players
            .iter()
            .filter(|p| p.side == side && !p.keeper)
            .map(|p| p.pos)
            .collect();
        let nearest_total: f32 = (0..team.len())
            .map(|i| {
                (0..team.len())
                    .filter(|j| *j != i)
                    .map(|j| team[i].distance(team[j]))
                    .fold(f32::MAX, f32::min)
            })
            .sum();
        game.stats.teams[side.idx()].spacing_time += nearest_total / team.len() as f32 * dt;
    }
    if let Some(c) = game.ball.carrier {
        let team = &mut game.stats.teams[game.players[c].side.idx()];
        team.possession += dt;
        team.longest_hold = team.longest_hold.max(game.hold_time);
        if game.corner_time > 0.0 {
            team.corner_time += dt;
        }
    }
}

/// Averages per match: what is counted, and how much of it each side has.
pub(crate) fn averages(matches: &[MatchStats]) -> Vec<(&'static str, [f32; 2])> {
    let count = matches.len().max(1) as f32;
    let of = |metric: fn(&TeamStats, f32) -> f32, side: usize| {
        let each = matches
            .iter()
            .map(|m| metric(&m.teams[side], m.seconds.max(0.01)));
        each.sum::<f32>() / count
    };
    let all = METRICS.iter();
    all.map(|(name, metric)| (*name, [of(*metric, 0), of(*metric, 1)]))
        .collect()
}

/// The same as an aligned table.
pub(crate) fn report(matches: &[MatchStats]) -> String {
    let count = matches.len().max(1) as f32;
    let average =
        |value: &dyn Fn(&MatchStats) -> f32| matches.iter().map(value).sum::<f32>() / count;
    let mut out = format!("{:<16}{:>8}{:>8}\n", "per match", "HOME", "AWAY");
    for (name, [home, away]) in averages(matches) {
        let _ = writeln!(out, "{name:<16}{home:>8.1}{away:>8.1}");
    }
    let crowded = average(&|m| 100.0 * m.crowded / m.seconds.max(0.01));
    let _ = writeln!(
        out,
        "{:<16}{:>8.1}",
        "match_seconds",
        average(&|m| m.seconds)
    );
    let _ = writeln!(out, "{:<16}{:>8.1}", "crowded_pct", crowded);
    out
}

fn csv_header() -> String {
    let mut out = String::from("version,source,match_seconds,crowded_pct");
    for side in ["home", "away"] {
        for (name, _) in METRICS {
            let _ = write!(out, ",{side}_{name}");
        }
    }
    out
}

fn csv_row(source: &str, m: &MatchStats) -> String {
    let seconds = m.seconds.max(0.01);
    let mut out = format!(
        "{},{source},{:.1},{:.1}",
        env!("CARGO_PKG_VERSION"),
        m.seconds,
        100.0 * m.crowded / seconds
    );
    for team in &m.teams {
        for (_, metric) in METRICS {
            let _ = write!(out, ",{:.2}", metric(team, seconds));
        }
    }
    out
}

/// Adds one line per match. A failed write is reported but never stops the game.
pub(crate) fn save(source: &str, matches: &[MatchStats]) {
    // Matches you play are logged beside the save file, not beside the game.
    let path = match crate::settings::file() {
        Some(save) if source == "played" => save.with_file_name(CSV_FILE),
        _ => CSV_FILE.into(),
    };
    let write = || -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        if file.metadata()?.len() == 0 {
            writeln!(file, "{}", csv_header())?;
        }
        for m in matches {
            writeln!(file, "{}", csv_row(source, m))?;
        }
        Ok(())
    };
    if let Err(error) = write() {
        eprintln!("could not write {CSV_FILE}: {error}");
    }
}

/// Plays one computer-against-computer match with no upgrades and no window. The
/// sixteen teams take turns, all at their first-match strength.
pub(crate) fn play_match(seed: u64) -> MatchStats {
    crate::luck::srand(seed);
    let mut game = Game::new();
    game.fixtures[0] = seed as usize % teams::TEAMS.len();
    teams::line_up(&mut game);
    finish_match(game, seed).stats
}

/// The same two teams somewhere nobody sees them, both played by the computer. With `foe`
/// it is that team instead of the one that waits.
pub(crate) fn rematch(game: &Game, foe: Option<usize>, seed: u64) -> (Option<Side>, MatchStats) {
    crate::luck::srand(seed);
    let mut other = Game::new();
    other.settings = game.settings;
    other.settings.shouts = false;
    other.players = game.players.clone();
    other.stage = game.stage;
    other.fixtures = game.fixtures.clone();
    other.toughness = game.toughness;
    other.tilt = game.tilt;
    other.formations = game.formations;
    other.skill = game.skill;
    other.weights = game.weights;
    other.ground = grounds::Ground::at(game.ground.place);
    if let Some(foe) = foe {
        other.fixtures[game.stage - 1] = foe;
        teams::line_up(&mut other);
    }
    for p in &mut other.players {
        p.record = Default::default();
        p.snowball = 0.0;
    }
    other.autoplay = true;
    other.kick_off();
    let other = finish_match(other, seed);
    (other.winner, other.stats)
}

fn finish_match(mut game: Game, seed: u64) -> Game {
    game.autoplay = true;
    let first = if seed.is_multiple_of(2) {
        Side::Home
    } else {
        Side::Away
    };
    game.reset_kickoff(first);
    // The cap ends a sudden death that nobody wins.
    while game.finished.is_none() && game.stats.seconds < 600.0 {
        if game.phase == Phase::ChoosePlayer {
            game.phase = Phase::Playing;
            game.reset_kickoff(game.kick_side);
        }
        gameplay::update_game(&mut game, Vec2::ZERO, false, 0.66 / 60.0);
    }
    game
}

pub(crate) fn run(count: u64) {
    let matches: Vec<MatchStats> = (1..=count).map(play_match).collect();
    println!("{count} computer matches\n{}", report(&matches));
    save("auto", &matches);
    println!("saved to {CSV_FILE}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_computer_match_finishes_and_is_measured() {
        // The best of a few: one match can be over in three quick attacks.
        let matches = (1..=4).map(play_match);
        let passes = |m: &MatchStats| m.teams[0].passes + m.teams[1].passes;
        let stats = matches.max_by_key(passes).unwrap();
        let (home, away) = (stats.teams[0], stats.teams[1]);
        assert!(stats.seconds > 10.0 && stats.seconds < 600.0);
        assert!(home.passes + away.passes > 0);
        assert!(home.possession + away.possession <= stats.seconds);
        for team in [home, away] {
            assert!(team.passes_done <= team.passes && team.crosses_done <= team.crosses);
            assert!(team.slides_won <= team.slides && team.goals <= 3);
        }
        let columns = |line: String| line.split(',').count();
        assert_eq!(columns(csv_header()), columns(csv_row("auto", &stats)));
    }

    #[test]
    fn what_players_did_adds_up_to_what_their_team_did() {
        for seed in 1..=6 {
            crate::luck::srand(seed);
            let game = finish_match(Game::new(), seed);
            for side in 0..2 {
                let (team, five) = (game.stats.teams[side], &game.players[side * 5..][..5]);
                let sum = |value: fn(&record::Record) -> u32| -> u32 {
                    five.iter().map(|p| value(&p.record)).sum()
                };
                assert_eq!(sum(|r| r.passes), team.passes);
                assert_eq!(sum(|r| r.passes_done), team.passes_done);
                assert_eq!(sum(|r| r.saves), team.saves);
                assert_eq!(sum(|r| r.tackles), team.slides_won + team.pressure_wins);
                let theirs = &game.players[5 - side * 5..][..5];
                let gifts: u32 = theirs.iter().map(|p| p.record.own_goals).sum();
                assert!(sum(|r| r.goals) + gifts <= team.goals);
                let sane = |r: &record::Record| {
                    r.passes_done <= r.passes
                        && r.high_done <= r.high
                        && r.goals <= r.on_target
                        && r.on_target <= r.shots
                };
                assert!(five.iter().all(|p| sane(&p.record)));
            }
        }
    }

    #[test]
    fn every_card_works_on_both_teams_at_once() {
        let (mut passes, mut powers) = (0, 0);
        for seed in 0..22 {
            crate::luck::srand(seed);
            let mut game = Game::new();
            for (i, p) in game.players.iter_mut().enumerate() {
                let theirs = cards::CARDS.iter().filter(|c| c.keeper == p.keeper);
                p.abilities = theirs.clone().filter_map(|c| c.ability).collect();
                p.ledger.rules = theirs.map(|c| (c.rules, 1.0)).collect();
                p.power = Some(powers::ALL[(seed as usize + i) % powers::ALL.len()]);
            }
            let stats = finish_match(game, seed).stats;
            assert!(stats.seconds.is_finite());
            passes += stats.teams[0].passes;
            powers += stats.teams[1].powers;
        }
        assert!(passes > 0 && powers > 0);
    }
}
