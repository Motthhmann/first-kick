//! Small rules that make a player better or worse for a while: "when this is so, that many
//! points for them". Cards, birth traits, pairs of cards and active abilities are all
//! written this way, so a new one is a line in a table.
use crate::ai::{nearest_opponent_to, target_goal};
use crate::*;

/// Something a rule can change. Values add up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Gain {
    Stat(UpgradeStat),
    /// Harder shots, as a share of what a good striker adds.
    Power,
    /// Share taken off the cone of a shot.
    Aim,
    /// Degrees of curl on passes.
    Bend,
    /// Firmer passes.
    Zip,
    /// Pixels of reach in a tackle.
    Reach,
    /// Share of a bigger pressure bar.
    Hold,
    /// Faster recovery of stamina.
    Breath,
    /// Share off the cost of skill moves.
    Tricks,
    /// Reach and power in the air.
    Spring,
    /// Share of their speed.
    Pace,
}

pub(crate) const GAINS: usize = 28;

impl Gain {
    fn index(self) -> usize {
        match self {
            Gain::Stat(s) => s as usize,
            Gain::Power => 15,
            Gain::Aim => 16,
            Gain::Bend => 18,
            Gain::Zip => 19,
            Gain::Reach => 22,
            Gain::Hold => 23,
            Gain::Breath => 24,
            Gain::Tricks => 25,
            Gain::Spring => 26,
            Gain::Pace => 27,
        }
    }
}

/// Something that happens to a player during a match.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Event {
    Goal,
    Assist,
    Shot,
    /// A pass of theirs got there.
    Pass,
    Received,
    Tackle,
    Interception,
    /// Went past somebody.
    Beat,
    Save,
    Header,
    Lost,
    /// Their team let one in.
    Conceded,
    /// Their team won the ball.
    Won,
    OneTwo,
}

pub(crate) const EVENTS: usize = 14;

#[derive(Clone, Copy, Debug)]
pub(crate) enum When {
    Always,
    Defending,
    OwnHalf,
    TheirHalf,
    /// Close enough to shoot.
    NearGoal,
    /// Further out than most would shoot from.
    FarOut,
    Wide,
    /// Somebody is filling their pressure bar.
    Pressed,
    /// Nobody anywhere near.
    Free,
    /// No teammate, or one, within a short pass.
    Alone,
    Together,
    Behind,
    Level,
    Ahead,
    /// The first and the last minute, and sudden death.
    Early,
    Late,
    Fresh,
    Tired,
    /// Their team has not let one in yet.
    CleanSheet,
    /// For so many seconds after something happened to them.
    After(Event, f32),
    /// For every time it happened in this match, up to so many.
    Each(Event, u8),
    /// Their team has made this many passes in a row.
    Flowing(u32),
    /// While their active ability runs.
    Active,
}

/// Who gets it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum To {
    Me,
    /// Every teammate but them.
    Mates,
    /// Teammates within so many pixels.
    Near(f32),
    /// Whoever they last passed to.
    Found,
    Keeper,
    /// Opponents within so many pixels.
    Rivals(f32),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    pub(crate) when: When,
    pub(crate) to: To,
    pub(crate) gives: &'static [(Gain, f32)],
}

/// The usual kind: something for themselves.
pub(crate) const fn me(when: When, gives: &'static [(Gain, f32)]) -> Rule {
    Rule {
        when,
        to: To::Me,
        gives,
    }
}

pub(crate) const fn rule(when: When, to: To, gives: &'static [(Gain, f32)]) -> Rule {
    Rule { when, to, gives }
}

/// What a player keeps track of for their rules.
#[derive(Clone, Default)]
pub(crate) struct Ledger {
    /// What is added to them right now, by `Gain::index`.
    bonus: [f32; GAINS],
    // Seconds since each kind of event, and how often it happened in this match.
    since: [f32; EVENTS],
    times: [u8; EVENTS],
    found: Option<usize>,
    /// How many rules lift them because of what just happened.
    pub(crate) lifts: u8,
    /// The rules in force and how strongly each counts.
    pub(crate) rules: Vec<(&'static [Rule], f32)>,
    /// The same, from what they and a teammate have together.
    pub(crate) shared: Vec<(&'static [Rule], f32)>,
}

impl Ledger {
    pub(crate) fn times(&self, event: Event) -> u8 {
        self.times[event as usize]
    }

    fn within(&self, event: Event, seconds: f32) -> bool {
        self.times[event as usize] > 0 && self.since[event as usize] <= seconds
    }
}

// What comes from a moment and not from a place, so nobody shines all match long.
fn is_moment(when: When) -> bool {
    use When::*;
    matches!(
        when,
        After(..) | Flowing(_) | Late | Behind | Active | Pressed
    )
}

impl Player {
    /// Whether the fire of a dragon burns in their shoes.
    pub(crate) fn on_fire(&self) -> bool {
        let shoes = self.cards.iter().any(|c| c.title == "Ember");
        let warm = |event| self.ledger.within(event, 3.0);
        shoes && (warm(Event::Tackle) || warm(Event::Beat))
    }

    fn gain_mut(&mut self, index: usize) -> &mut f32 {
        const STATS: [UpgradeStat; 15] = [
            UpgradeStat::Shot,
            UpgradeStat::Dribble,
            UpgradeStat::Pass,
            UpgradeStat::Tackle,
            UpgradeStat::Physique,
            UpgradeStat::Speed,
            UpgradeStat::Stamina,
            UpgradeStat::Vision,
            UpgradeStat::Iq,
            UpgradeStat::Composure,
            UpgradeStat::Dive,
            UpgradeStat::Hands,
            UpgradeStat::Height,
            UpgradeStat::Agility,
            UpgradeStat::Reaction,
        ];
        match index {
            0..=14 => self.stats.get_mut(STATS[index]),
            15 => &mut self.shot_power,
            16 => &mut self.steady,
            17 => &mut self.shot_curve,
            18 => &mut self.pass_curve,
            19 => &mut self.pass_speed,
            20 => &mut self.grip,
            21 => &mut self.control,
            22 => &mut self.tackle_reach,
            23 => &mut self.retention,
            24 => &mut self.recovery,
            25 => &mut self.trickery,
            26 => &mut self.spring,
            _ => &mut self.pace,
        }
    }

    fn set_bonus(&mut self, bonus: [f32; GAINS]) {
        for (index, now) in bonus.into_iter().enumerate() {
            let before = self.ledger.bonus[index];
            if now == before {
                continue;
            }
            // `steady` is what is left of a cone, so aim takes something off it.
            let sign = if index == Gain::Aim.index() {
                -1.0
            } else {
                1.0
            };
            *self.gain_mut(index) += (now - before) * sign;
            self.ledger.bonus[index] = now;
        }
    }

    /// Takes off whatever a match added, so their own numbers are left.
    pub(crate) fn settle(&mut self) {
        self.set_bonus([0.0; GAINS]);
        self.ledger.since = [99.0; EVENTS];
        self.ledger.times = [0; EVENTS];
        self.ledger.found = None;
    }
}

/// Tells the rules, and whoever counts along for a task, what a player just did.
pub(crate) fn happened(game: &mut Game, i: usize, event: Event) {
    let ledger = &mut game.players[i].ledger;
    ledger.since[event as usize] = 0.0;
    ledger.times[event as usize] = ledger.times[event as usize].saturating_add(1);
}

/// The same for everybody on one side.
pub(crate) fn happened_to_all(game: &mut Game, side: Side, event: Event) {
    for i in 0..game.players.len() {
        if game.players[i].side == side {
            happened(game, i, event);
        }
    }
}

/// A pass from one player reached another.
pub(crate) fn passed(game: &mut Game, from: usize, to: usize) {
    happened(game, from, Event::Pass);
    happened(game, to, Event::Received);
    game.players[from].ledger.found = Some(to);
}

const CLOSE: f32 = 220.0;

// How much of a rule counts right now: nothing, all of it, or several times over.
fn counts(game: &Game, i: usize, when: When) -> f32 {
    let p = &game.players[i];
    let carrying = game.ball.carrier == Some(i);
    let ours = game.ball.last_side == p.side;
    let goal = target_goal(p.side);
    let forward = (p.pos.x - W * 0.5) * p.side.sign();
    let mates = || {
        game.players
            .iter()
            .enumerate()
            .any(|(j, m)| j != i && m.side == p.side && !m.keeper && m.pos.distance(p.pos) < CLOSE)
    };
    let (us, them) = (game.score[p.side.idx()], game.score[p.side.other().idx()]);
    let played = game.stats.seconds;
    let yes = match when {
        When::Always => true,
        When::Defending => !ours,
        When::OwnHalf => forward < 0.0,
        When::TheirHalf => forward >= 0.0,
        When::NearGoal => p.pos.distance(goal) < 270.0,
        When::FarOut => (goal.x - p.pos.x).abs() > 300.0,
        When::Wide => (p.pos.y - H * 0.5).abs() > H * 0.22,
        When::Pressed => carrying && game.strain() > 0.35,
        When::Free => nearest_opponent_to(game, p.side, p.pos) > 125.0,
        When::Alone => !mates(),
        When::Together => mates(),
        When::Behind => us < them,
        When::Level => us == them,
        When::Ahead => us > them,
        When::Early => played < 45.0,
        When::Late => game.overtime || game.time_left < 60.0,
        When::Fresh => p.stamina_now > 75.0,
        When::Tired => p.stamina_now < 35.0,
        When::CleanSheet => them == 0,
        When::After(event, seconds) => p.ledger.within(event, seconds),
        When::Each(event, most) => return p.ledger.times(event).min(most) as f32,
        When::Flowing(count) => game.combo[p.side.idx()] >= count,
        When::Active => p.power_left > 0.0,
    };
    yes as u8 as f32
}

fn is_meant(game: &Game, owner: usize, j: usize, to: To) -> bool {
    let (o, p) = (&game.players[owner], &game.players[j]);
    let mate = o.side == p.side && owner != j;
    match to {
        To::Me => owner == j,
        To::Mates => mate,
        To::Near(range) => mate && o.pos.distance(p.pos) < range,
        To::Found => mate && o.ledger.found == Some(j),
        To::Keeper => mate && p.keeper,
        To::Rivals(range) => o.side != p.side && o.pos.distance(p.pos) < range,
    }
}

/// Works out what everybody is worth at this moment.
pub(crate) fn update(game: &mut Game, dt: f32) {
    let count = game.players.len();
    for p in &mut game.players {
        for since in &mut p.ledger.since {
            *since += dt;
        }
    }
    let mut sums = vec![[0.0_f32; GAINS]; count];
    let mut lifts = vec![0_u8; count];
    for owner in 0..count {
        let ledger = &game.players[owner].ledger;
        for (rules, strength) in ledger.rules.iter().chain(&ledger.shared) {
            for rule in *rules {
                let share = counts(game, owner, rule.when) * strength;
                if share == 0.0 {
                    continue;
                }
                for (j, sum) in sums.iter_mut().enumerate() {
                    if is_meant(game, owner, j, rule.to) {
                        for (gain, by) in rule.gives {
                            sum[gain.index()] += by * share;
                        }
                        let good = rule.gives.iter().any(|(_, by)| *by > 0.0);
                        lifts[j] += (good && is_moment(rule.when)) as u8;
                    }
                }
            }
        }
    }
    for (p, lifts) in game.players.iter_mut().zip(lifts) {
        p.ledger.lifts = lifts;
    }
    for (p, mut sum) in game.players.iter_mut().zip(sums) {
        // Nobody forgets how to play altogether.
        for (index, by) in sum.iter_mut().enumerate().take(15) {
            let own = *p.gain_mut(index) - p.ledger.bonus[index];
            *by = by.max(1.0 - own);
        }
        p.set_bonus(sum);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOT: &[Rule] = &[
        me(
            When::After(Event::Tackle, 2.0),
            &[(Gain::Stat(UpgradeStat::Shot), 2.0)],
        ),
        me(When::Each(Event::Goal, 2), &[(Gain::Pace, 0.1)]),
        rule(
            When::Always,
            To::Mates,
            &[(Gain::Stat(UpgradeStat::Speed), 0.5), (Gain::Aim, 0.2)],
        ),
    ];

    #[test]
    fn rules_come_and_go_and_leave_no_trace() {
        let mut game = Game::new();
        let before: Vec<_> = game.players.iter().map(|p| (p.stats, p.steady)).collect();
        game.players[0].ledger.rules.push((HOT, 1.0));
        update(&mut game, 0.01);
        assert_eq!(game.players[0].stats.shot, before[0].0.shot);
        assert_eq!(game.players[1].stats.speed, before[1].0.speed + 0.5);
        assert!((game.players[1].steady - (before[1].1 - 0.2)).abs() < 1e-5);
        assert_eq!(game.players[5].stats.speed, before[5].0.speed);
        happened(&mut game, 0, Event::Tackle);
        for _ in 0..3 {
            happened(&mut game, 0, Event::Goal);
        }
        update(&mut game, 0.5);
        assert_eq!(game.players[0].stats.shot, before[0].0.shot + 2.0);
        assert!(
            (game.players[0].pace - 0.2).abs() < 1e-5,
            "two goals at most"
        );
        update(&mut game, 3.0);
        assert!((game.players[0].stats.shot - before[0].0.shot).abs() < 1e-5);
        for (p, (stats, steady)) in game.players.iter_mut().zip(before) {
            p.settle();
            assert!((p.stats.speed - stats.speed).abs() < 1e-4);
            assert!((p.steady - steady).abs() < 1e-4 && p.pace.abs() < 1e-5);
        }
    }

    #[test]
    fn nothing_takes_a_stat_below_one() {
        const AWFUL: &[Rule] = &[rule(
            When::Always,
            To::Rivals(9000.0),
            &[(Gain::Stat(UpgradeStat::Speed), -50.0)],
        )];
        let mut game = Game::new();
        game.players[0].ledger.rules.push((AWFUL, 1.0));
        update(&mut game, 0.01);
        assert!((game.players[5].stats.speed - 1.0).abs() < 1e-4);
        assert!(game.players[1].stats.speed > 1.0);
    }
}
