//! A season: one way through a league, drawn from a seed. There are three grounds. At
//! each you play two visitors and then whoever owns the place, with a stop in between.
//! Every step offers a choice, and what was not chosen is gone.
use crate::academy::Academy;
use crate::events;
use crate::seed::Seed;
use crate::settings::Settings;
use crate::squad::{ARCHETYPES, KEEPERS, Loadout, archetype};
use crate::traits::{Kind, Person, TRAITS};
use crate::upgrades::{Deal, Upgrade};
use crate::worlds::{LEAGUES, PER_LEAGUE, ground_of};
use crate::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Stop {
    /// A team by its number. A derby is harder and worth more.
    Match {
        team: usize,
        derby: bool,
    },
    /// Whoever owns the ground.
    Boss,
    /// One of three training cards for somebody.
    Training,
    /// Cards for coins.
    KitMan,
    /// Gets rid of a flaw, or makes somebody fitter.
    Physio,
    Event(usize),
}

impl Stop {
    pub(crate) fn is_match(self) -> bool {
        matches!(self, Stop::Match { .. } | Stop::Boss)
    }
}

/// Steps at every ground: match, stop, match, stop, boss.
pub(crate) const STEPS: usize = 5;
pub(crate) const MATCHES: usize = 3 * PER_LEAGUE;

/// What a win is worth, and what comes on top.
const WIN: u32 = 5;
const DERBY: u32 = 4;
const BOSS: u32 = 8;
const TITLE: u32 = 25;
// How much better than usual the teams of a derby and the owners of a ground are.
const DERBY_TILT: f32 = 0.10;
const BOSS_TILT: f32 = 0.08;

/// Something the kit man has, made for one of your players.
#[derive(Clone)]
pub(crate) struct Ware {
    pub(crate) who: usize,
    pub(crate) card: Upgrade,
    pub(crate) sold: bool,
}

pub(crate) const REROLL: u32 = 4;

/// What it costs, by quality.
pub(crate) fn price(card: &Upgrade) -> u32 {
    [0, 8, 18, 34, 60, 90][card.quality as usize]
}

/// The stop that is open right now.
#[derive(Clone)]
pub(crate) enum Visit {
    Shop {
        wares: Vec<Ware>,
        rolls: usize,
    },
    Physio {
        left: u8,
    },
    Event {
        n: usize,
        who: usize,
        /// How it went, and what that changed.
        outcome: Option<(String, Vec<String>)>,
    },
}

#[derive(Clone)]
pub(crate) struct Season {
    pub(crate) league: usize,
    /// Which season of the academy this is.
    pub(crate) number: u32,
    pub(crate) seed: Seed,
    pub(crate) route: Vec<Vec<Stop>>,
    /// The step that has to be done next.
    pub(crate) at: usize,
    /// What was picked at each step before.
    pub(crate) path: Vec<usize>,
    /// What was picked at this one, once it was.
    pub(crate) chosen: usize,
    pub(crate) replays: u8,
    /// Added to how good the next opponents are.
    pub(crate) tilt: f32,
    pub(crate) earned: u32,
    /// Cards for a match that was won, still to be handed out.
    pub(crate) owed: Option<Deal>,
    /// The last match was lost, and can be played again.
    pub(crate) again: bool,
    pub(crate) visit: Option<Visit>,
}

impl Season {
    pub(crate) fn draw(seed: Seed, league: usize, number: u32) -> Self {
        let threat = LEAGUES[league].threat;
        let slots = 2 * PER_LEAGUE;
        let mut teams = teams::draw_between(&seed, "league", slots * 2, threat.0, threat.1);
        let stream = seed.stream("route", league);
        // Hard ones late, more or less.
        let place = |team: usize| teams::TEAMS[team].threat + stream.gen_range(0.0, 0.9);
        let mut order: Vec<(f32, usize)> = teams.iter().map(|t| (place(*t), *t)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        teams = order.into_iter().map(|(_, team)| team).collect();
        let happenings = events::draw(&stream, league, slots);
        let mut route = Vec::new();
        for ground in 0..PER_LEAGUE {
            for half in 0..2 {
                let n = ground * 2 + half;
                // The better of the two is the derby, if there is one.
                let normal = Stop::Match {
                    team: teams[n * 2],
                    derby: false,
                };
                let other = Stop::Match {
                    team: teams[n * 2 + 1],
                    derby: half == 1 || (ground > 0 && stream.gen_range(0, 100) < 35),
                };
                route.push(vec![normal, other]);
                let mut services = vec![Stop::Training, Stop::KitMan, Stop::Physio];
                // Nobody has coins for the kit man right after the first match.
                let out = if n == 0 { 1 } else { stream.gen_range(0, 3) };
                services.remove(out);
                services.insert(stream.gen_range(0, 3), Stop::Event(happenings[n]));
                route.push(services);
            }
            route.push(vec![Stop::Boss]);
        }
        Self {
            league,
            number,
            seed,
            route,
            at: 0,
            path: Vec::new(),
            chosen: 0,
            replays: 1,
            tilt: 0.0,
            earned: 0,
            owed: None,
            again: false,
            visit: None,
        }
    }

    /// Which of the three grounds they are at.
    pub(crate) fn ground(&self) -> usize {
        (self.at / STEPS).min(PER_LEAGUE - 1)
    }

    /// The same as a position in `worlds::WORLDS`.
    pub(crate) fn place(&self) -> usize {
        ground_of(self.league, self.ground())
    }

    pub(crate) fn options(&self) -> &[Stop] {
        self.route.get(self.at).map_or(&[], Vec::as_slice)
    }

    /// The one that was chosen here.
    pub(crate) fn here(&self) -> Option<Stop> {
        self.options().get(self.chosen).copied()
    }

    pub(crate) fn is_won(&self) -> bool {
        self.at >= self.route.len()
    }

    /// Matches won so far.
    pub(crate) fn matches_won(&self) -> usize {
        let done = self.route[..self.at].iter();
        done.filter(|options| options[0].is_match()).count()
    }

    /// Which team a match is against, here.
    pub(crate) fn opponent(&self, stop: Stop) -> Option<usize> {
        self.opponent_at(self.ground(), stop)
    }

    /// The same at one of the three grounds.
    pub(crate) fn opponent_at(&self, ground: usize, stop: Stop) -> Option<usize> {
        match stop {
            Stop::Match { team, .. } => Some(team),
            Stop::Boss => Some(teams::boss_of(self.league, ground)),
            _ => None,
        }
    }

    /// On to the next step.
    pub(crate) fn go_on(&mut self) {
        self.path.push(self.chosen);
        self.at += 1;
        self.chosen = 0;
    }

    /// What winning a match of this kind pays.
    pub(crate) fn pay(&self, stop: Stop) -> u32 {
        let title = self.at + 1 == self.route.len();
        match stop {
            Stop::Match { derby: true, .. } => WIN + DERBY,
            Stop::Boss => WIN + BOSS + if title { TITLE } else { 0 },
            _ => WIN,
        }
    }

    /// How much better the opponents of this stop are than usual.
    pub(crate) fn tilt_of(&self, stop: Stop) -> f32 {
        self.tilt
            + match stop {
                Stop::Match { derby: true, .. } => DERBY_TILT,
                Stop::Boss => BOSS_TILT,
                _ => 0.0,
            }
    }
}

/// Turns a game into the start of a season.
pub(crate) fn begin(game: &mut Game, season: Season) {
    game.toughness = LEAGUES[season.league].toughness;
    // One match after another. Which team it is gets settled on the way.
    let firsts = season.route.iter().map(|options| options[0]);
    let matches: Vec<Stop> = firsts.filter(|s| s.is_match()).collect();
    game.fixtures = matches
        .iter()
        .enumerate()
        .map(|(n, stop)| match stop {
            Stop::Match { team, .. } => *team,
            _ => teams::boss_of(season.league, n / 3),
        })
        .collect();
    game.season = Some(season);
    game.stage = 1;
}

/// Goes where the player pointed: to the team sheet for a match, or into a stop.
pub(crate) fn choose(game: &mut Game, option: usize) {
    let picks = game.picks;
    let Some(season) = &mut game.season else {
        return;
    };
    let Some(stop) = season.options().get(option).copied() else {
        return;
    };
    season.chosen = option;
    if let Some(team) = season.opponent(stop) {
        game.tilt = season.tilt_of(stop);
        game.ground = grounds::Ground::at(season.place());
        game.fixtures[game.stage - 1] = team;
        teams::line_up(game);
        place_players(&mut game.players);
        game.phase = Phase::TeamSheet;
        return;
    }
    season.visit = match stop {
        Stop::Training => {
            game.deal = Deal::Training;
            game.phase = Phase::ChoosePlayer;
            None
        }
        Stop::KitMan => {
            let wares = stock(game, picks, 0);
            if let Some(season) = &mut game.season {
                season.visit = Some(Visit::Shop { wares, rolls: 0 });
            }
            return;
        }
        Stop::Physio => Some(Visit::Physio { left: 1 }),
        Stop::Event(n) => Some(Visit::Event {
            n,
            who: events::who(season),
            outcome: None,
        }),
        _ => None,
    };
}

/// Passes steps as if nothing had been there, and matches as if they had been won, until
/// one of this kind comes up. Never goes past the last. For the test tools.
pub(crate) fn skip_to(game: &mut Game, wanted: impl Fn(Stop) -> bool) {
    loop {
        let Some(season) = &mut game.season else {
            return;
        };
        season.visit = None;
        season.owed = None;
        season.again = false;
        let Some(stop) = season.options().first().copied() else {
            return;
        };
        if wanted(stop) || season.at + 1 == season.route.len() {
            return;
        }
        if let Some(team) = season.opponent(stop) {
            game.fixtures[game.stage - 1] = team;
            game.results.push([1, 0]);
            game.stage += 1;
        }
        season.chosen = 0;
        season.go_on();
    }
}

/// Puts a stop of this kind on the road, right where they are, and goes there.
pub(crate) fn detour(game: &mut Game, stop: Stop) {
    skip_to(game, |there| !there.is_match());
    game.phase = Phase::Route;
    if let Some(season) = &mut game.season {
        let at = season.at;
        if !season.route[at][0].is_match() {
            season.route[at][0] = stop;
            choose(game, 0);
        }
    }
}

/// Three things for three of your players.
pub(crate) fn stock(game: &Game, picks: usize, rolls: usize) -> Vec<Ware> {
    let luck = game.seed.stream("kit man", picks * 100 + rolls);
    let mut left: Vec<usize> = (0..5).collect();
    let mut wares = Vec::new();
    for quality in [2, 2, 3] {
        let who = left.swap_remove(luck.gen_range(0, left.len()));
        let p = &game.players[who];
        // Now and then something simple.
        let quality = if luck.gen_range(0, 100) < 25 {
            quality - 1
        } else {
            quality
        };
        // A step of a path they are on is what people come for.
        let step = upgrades::next_step(&luck, p, &game.locked);
        let step = step.filter(|_| luck.gen_range(0, 100) < 45);
        let card = step.or_else(|| upgrades::found(&luck, p, quality, &game.locked));
        wares.extend(card.map(|card| Ware {
            who,
            card,
            sold: false,
        }));
    }
    wares
}

/// What a physio can do for somebody.
pub(crate) fn treatment(p: &Player) -> Option<usize> {
    let traits = p.person.traits.iter();
    traits.copied().find(|t| TRAITS[*t].kind == Kind::Flaw)
}

/// Does it, and says what it did.
pub(crate) fn treat(p: &mut Player) -> String {
    let name = p.name;
    let line = match treatment(p) {
        Some(flaw) => {
            p.person.traits.retain(|t| *t != flaw);
            format!("{name} is no longer {}", TRAITS[flaw].name)
        }
        None => {
            let stats: &[UpgradeStat] = if p.keeper {
                &[UpgradeStat::Agility, UpgradeStat::Reaction]
            } else {
                &[UpgradeStat::Stamina, UpgradeStat::Physique]
            };
            for stat in stats {
                p.person.raise(*stat, 1);
            }
            let [a, b] = [stats[0].name(), stats[1].name()];
            format!("{name}: +1 {a} and +1 {b} for good")
        }
    };
    upgrades::rebuild(p);
    line
}

/// The match is over. Settles coins, replays and what comes next. Returns the coins.
pub(crate) fn settle(game: &mut Game) -> u32 {
    let won = game.winner == Some(Side::Home);
    let deal = game.deal;
    let Some(season) = &mut game.season else {
        return 0;
    };
    let stop = season.here().unwrap_or(Stop::Boss);
    if won {
        let coins = season.pay(stop);
        season.earned += coins;
        season.tilt = 0.0;
        season.go_on();
        season.owed = (!season.is_won()).then_some(deal);
        return coins;
    }
    season.again = season.replays > 0;
    season.replays = season.replays.saturating_sub(1);
    0
}

/// Which cards a win brings here.
pub(crate) fn deal_for(season: &Season) -> Deal {
    match season.here() {
        Some(Stop::Boss | Stop::Match { derby: true, .. }) => Deal::Rich,
        _ => Deal::Win,
    }
}

// ---- The save file

/// A season as it is kept between two steps.
#[derive(Clone, PartialEq, Default, Debug)]
pub(crate) struct Saved {
    seed: String,
    pub(crate) league: usize,
    number: u32,
    path: Vec<usize>,
    replays: u8,
    tilt: f32,
    earned: u32,
    owed: Option<Deal>,
    crew: Crew,
}

/// The five and what they did so far. A cup run keeps the same.
#[derive(Clone, PartialEq, Default, Debug)]
pub(crate) struct Crew {
    team: String,
    formation: usize,
    picks: usize,
    results: Vec<[u8; 2]>,
    five: Vec<SavedPlayer>,
}

#[derive(Clone, PartialEq, Debug)]
struct SavedPlayer {
    id: u32,
    person: Person,
    role: PlayerRole,
    cards: Vec<&'static str>,
    bench: Vec<&'static str>,
    waited: u32,
    run: record::Record,
}

impl Crew {
    pub(crate) fn of(game: &Game) -> Self {
        let titles = |p: &Player| p.cards.iter().map(|c| c.title).collect();
        Self {
            team: game.team.clone(),
            formation: game.formations[0],
            picks: game.picks,
            results: game.results.clone(),
            five: game.players[..5]
                .iter()
                .map(|p| SavedPlayer {
                    id: p.id,
                    person: p.person.clone(),
                    role: p.role,
                    cards: titles(p),
                    bench: p.bench.clone(),
                    waited: p.waited,
                    run: p.run,
                })
                .collect(),
        }
    }

    /// A run that has these five in it, before its first match.
    pub(crate) fn game(&self, settings: &Settings, seed: Seed) -> Game {
        let mut loadout = Loadout {
            formation: self.formation,
            ..Loadout::default()
        };
        for (member, saved) in loadout.squad.iter_mut().zip(&self.five) {
            *member = squad::Member {
                id: saved.id,
                person: saved.person.clone(),
                role: saved.role,
            };
        }
        let mut game = Game::start(&loadout, settings, seed);
        for (p, saved) in game.players.iter_mut().zip(&self.five) {
            let cards = saved.cards.iter().filter_map(|t| upgrades::by_title(t));
            p.cards = cards.copied().collect();
            p.bench = saved.bench.clone();
            p.waited = saved.waited;
            p.run = saved.run;
            upgrades::rebuild(p);
        }
        game.team = self.team.clone();
        game.picks = self.picks;
        game.results = self.results.clone();
        game.locked = upgrades::locked();
        game
    }

    /// `run` goes in front of every key, so two runs fit in one file.
    pub(crate) fn to_lines(&self, run: &str) -> String {
        let results: Vec<String> = self
            .results
            .iter()
            .map(|[a, b]| format!("{a}-{b}"))
            .collect();
        let mut out = format!(
            "{run}road={}|{}|{}|{}\n",
            self.team,
            self.formation,
            self.picks,
            results.join(",")
        );
        for p in &self.five {
            out += &format!(
                "{run}starter={}|{}|{}|{}|{}|{}|{}\n",
                p.id,
                p.person.to_text(),
                archetype(p.role).name,
                p.cards.join("+"),
                p.bench.join("+"),
                p.waited,
                p.run.to_text()
            );
        }
        out
    }

    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        let parts: Vec<&str> = value.split('|').collect();
        match (key, &parts[..]) {
            // A team can have a | in its name.
            ("road", [team @ .., formation, picks, results]) => {
                self.team = team.join("|");
                let formation = formation.parse().unwrap_or(0);
                self.formation = if formation < squad::FORMATIONS.len() {
                    formation
                } else {
                    0
                };
                self.picks = picks.parse().unwrap_or(0);
                let score = |text: &str| -> Option<[u8; 2]> {
                    let (a, b) = text.split_once('-')?;
                    Some([a.parse().ok()?, b.parse().ok()?])
                };
                self.results = results.split(',').filter_map(score).collect();
            }
            ("starter", parts) => self.five.extend(read_starter(parts)),
            _ => {}
        }
    }

    /// Whether all five are there, with the keeper in goal.
    pub(crate) fn is_whole(&self) -> bool {
        let mut places = self.five.iter().enumerate();
        self.five.len() == 5 && places.all(|(n, p)| p.role.is_keeper() == (n == 4))
    }
}

impl Saved {
    pub(crate) fn of(season: &Season, game: &Game) -> Self {
        Self {
            seed: season.seed.text().to_owned(),
            league: season.league,
            number: season.number,
            path: season.path.clone(),
            replays: season.replays,
            tilt: (season.tilt * 100.0).round() / 100.0,
            earned: season.earned,
            owed: season.owed,
            crew: Crew::of(game),
        }
    }

    /// Whether this member of the academy is playing it.
    pub(crate) fn has(&self, id: u32) -> bool {
        self.crew.five.iter().any(|p| p.id == id)
    }

    /// "At Frostfield, 4 of 9 matches won".
    pub(crate) fn standing(&self) -> String {
        let ground = (self.path.len() / STEPS).min(PER_LEAGUE - 1);
        let place = worlds::WORLDS[ground_of(self.league, ground)].name;
        let won = self.crew.results.iter().filter(|[a, b]| a > b).count();
        format!(
            "{} are at {place}, with {won} of {MATCHES} matches won",
            self.crew.team
        )
    }

    /// The season to go on with.
    pub(crate) fn game(&self, settings: &Settings) -> Option<Game> {
        let seed = Seed::typed(&self.seed)?;
        let mut season = Season::draw(seed.clone(), self.league, self.number);
        if self.path.len() >= season.route.len() {
            return None;
        }
        season.at = self.path.len();
        season.path = self.path.clone();
        season.replays = self.replays;
        season.tilt = self.tilt;
        season.earned = self.earned;
        season.owed = self.owed;
        let mut game = self.crew.game(settings, seed);
        let stage = season.matches_won() + 1;
        let teams: Vec<usize> = (0..season.at)
            .filter(|n| season.route[*n][0].is_match())
            .map(|n| match season.route[n].get(season.path[n]) {
                Some(Stop::Match { team, .. }) => *team,
                _ => teams::boss_of(season.league, n / STEPS),
            })
            .collect();
        let owed = season.owed;
        begin(&mut game, season);
        for (slot, team) in game.fixtures.iter_mut().zip(teams) {
            *slot = team;
        }
        game.stage = stage;
        game.phase = Phase::Route;
        if let Some(deal) = owed {
            // The last match was won, but nobody has picked a card for it.
            game.stage -= 1;
            game.deal = deal;
            game.phase = Phase::ChoosePlayer;
        }
        teams::line_up(&mut game);
        place_players(&mut game.players);
        Some(game)
    }

    pub(crate) fn to_lines(&self) -> String {
        let path: Vec<String> = self.path.iter().map(usize::to_string).collect();
        let owed = self.owed.map_or("", Deal::name);
        let out = format!(
            "season={}|{}|{}|{}|{}|{:.2}|{}|{owed}\n",
            self.seed,
            self.league,
            self.number,
            path.join(","),
            self.replays,
            self.tilt,
            self.earned
        );
        out + &self.crew.to_lines("")
    }

    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        let parts: Vec<&str> = value.split('|').collect();
        match (key, &parts[..]) {
            ("season", [seed, league, number, path, replays, tilt, earned, owed]) => {
                self.seed = (*seed).to_owned();
                self.league = league.parse().unwrap_or(0);
                self.number = number.parse().unwrap_or(0);
                self.path = path.split(',').filter_map(|n| n.parse().ok()).collect();
                self.replays = replays.parse().unwrap_or(0);
                self.tilt = tilt.parse().unwrap_or(0.0);
                self.earned = earned.parse().unwrap_or(0);
                self.owed = Deal::named(owed);
            }
            _ => self.crew.read_line(key, value),
        }
    }

    /// None if the file did not hold a whole season, or one of the five left the academy.
    pub(crate) fn usable(self, academy: &Academy) -> Option<Self> {
        let whole = self.crew.is_whole()
            && self.league < LEAGUES.len()
            && self.path.len() < STEPS * PER_LEAGUE
            && self.tilt.is_finite()
            && Seed::typed(&self.seed).is_some();
        let known = self.crew.five.iter().all(|p| academy.get(p.id).is_some());
        (whole && known).then_some(self)
    }
}

fn read_starter(parts: &[&str]) -> Option<SavedPlayer> {
    let [id, name, born, traits, role, cards, bench, waited, run] = parts else {
        return None;
    };
    let titles = |text: &str| -> Vec<&'static str> {
        let known = text.split('+').filter_map(upgrades::by_title);
        known.map(|c| c.title).collect()
    };
    let mut all = ARCHETYPES.iter().chain(&KEEPERS);
    Some(SavedPlayer {
        id: id.parse().ok()?,
        person: Person::from_parts(&[name, born, traits])?,
        role: all.find(|a| a.name == *role)?.role,
        cards: titles(cards),
        bench: titles(bench),
        waited: waited.parse().unwrap_or(0),
        run: record::Record::from_text(run),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded(n: usize) -> Seed {
        Seed::typed(&format!("SEASON{n}")).unwrap()
    }

    #[test]
    fn every_route_has_nine_matches_three_bosses_and_a_choice_at_every_other_step() {
        for league in 0..LEAGUES.len() {
            let mut threats = [(0.0, 0.0); 2];
            for n in 0..60 {
                let season = Season::draw(seeded(n), league, 1);
                assert_eq!(season.route.len(), STEPS * PER_LEAGUE);
                let of = |found: fn(&Stop) -> bool| {
                    let steps = season.route.iter();
                    steps.filter(|s| s.iter().any(found)).count()
                };
                assert_eq!(of(|s| s.is_match()), MATCHES);
                assert_eq!(of(|s| *s == Stop::Boss), PER_LEAGUE);
                let mut seen = Vec::new();
                for (step, options) in season.route.iter().enumerate() {
                    let boss = step % STEPS == STEPS - 1;
                    assert_eq!(options.len() > 1, !boss);
                    // The kinds are never mixed, and nothing comes twice.
                    let matches = options[0].is_match();
                    assert!(options.iter().all(|s| s.is_match() == matches));
                    for stop in options {
                        if let Stop::Match { team, .. } = stop {
                            assert!(!seen.contains(team));
                            seen.push(*team);
                            let (sum, count) = &mut threats[(step > 7) as usize];
                            *sum += teams::TEAMS[*team].threat;
                            *count += 1.0;
                        }
                    }
                }
            }
            let [early, late] = threats.map(|(sum, count)| sum / count);
            assert!(late > early + 0.3, "{early} and then {late}");
        }
        let again = Season::draw(seeded(7), 1, 1).route;
        assert_eq!(again, Season::draw(seeded(7), 1, 4).route);
        assert_ne!(again, Season::draw(seeded(8), 1, 1).route);
    }

    // A season with five from an academy.
    fn started() -> (Game, Academy) {
        let mut academy = Academy::default();
        academy.found("SQUAD");
        let mut game = Game::new();
        for (p, m) in game.players.iter_mut().zip(&academy.members) {
            p.id = m.id;
        }
        begin(&mut game, Season::draw(seeded(3), 0, 1));
        game.phase = Phase::Route;
        (game, academy)
    }

    #[test]
    fn a_season_is_won_match_by_match_and_goes_on_after_a_break() {
        let (mut game, academy) = started();
        game.phase = Phase::Route;
        let (mut coins, mut stops) = (0, 0);
        for _ in 0..STEPS * PER_LEAGUE {
            let season = game.season.as_ref().unwrap();
            let last = season.options().len() - 1;
            choose(&mut game, last);
            if game.phase == Phase::TeamSheet {
                let boss = game.stage.is_multiple_of(3);
                assert_eq!(teams::is_boss(game.fixtures[game.stage - 1]), boss);
                game.kick_off();
                assert!(game.ground.place > 0);
                game.score = [2, 0];
                game.winner = Some(Side::Home);
                game.deal = deal_for(game.season.as_ref().unwrap());
                record::close_match(&mut game);
                coins += settle(&mut game);
                if !game.season.as_ref().unwrap().is_won() {
                    // Closed before the card was picked: it is still owed.
                    let saved = Saved::of(game.season.as_ref().unwrap(), &game);
                    let settings = Settings::default();
                    let back = saved.game(&settings).unwrap();
                    assert!(back.phase == Phase::ChoosePlayer && back.stage == game.stage);
                    upgrades::next_match(&mut game);
                    assert!(game.phase == Phase::Route);
                }
            } else {
                stops += 1;
                game.phase = Phase::Route;
                let season = game.season.as_mut().unwrap();
                season.visit = None;
                season.go_on();
            }
            let season = game.season.as_ref().unwrap();
            if !season.is_won() {
                let saved = Saved::of(season, &game);
                let mut read = Saved::default();
                for line in saved.to_lines().lines() {
                    let (key, value) = line.split_once('=').unwrap();
                    read.read_line(key, value);
                }
                assert_eq!(read, saved);
                assert!(academy.members.iter().filter(|m| read.has(m.id)).count() == 5);
                let back = read.usable(&academy).unwrap();
                let back = back.game(&Settings::default()).unwrap();
                assert_eq!(back.stage, game.stage);
                assert_eq!(
                    back.fixtures[..game.stage - 1],
                    game.fixtures[..game.stage - 1]
                );
                assert_eq!(back.players[0].run.wins, game.players[0].run.wins);
            }
        }
        assert_eq!(stops, 6);
        assert!(game.season.unwrap().is_won() && coins >= 9 * WIN + 3 * BOSS + TITLE);
    }

    #[test]
    fn a_lost_match_can_be_played_again_once() {
        let (mut game, _) = started();
        choose(&mut game, 0);
        game.kick_off();
        for replays in [1, 0] {
            assert_eq!(game.season.as_ref().unwrap().replays, replays);
            game.score = [0, 1];
            game.winner = Some(Side::Away);
            record::close_match(&mut game);
            assert_eq!(settle(&mut game), 0);
            assert_eq!(game.season.as_ref().unwrap().again, replays > 0);
            if replays > 0 {
                upgrades::same_match(&mut game);
                assert!(game.phase == Phase::TeamSheet && game.stage == 1);
                assert!(game.results.is_empty() && game.score == [0, 0]);
            }
        }
        let season = game.season.unwrap();
        assert!(season.at == 0 && !season.is_won());
    }

    #[test]
    fn the_kit_man_sells_what_people_can_use_and_the_physio_helps() {
        let (mut game, _) = started();
        for rolls in 0..60 {
            let wares = stock(&game, 3, rolls);
            assert_eq!(wares.len(), 3);
            for ware in &wares {
                let p = &game.players[ware.who];
                assert!(ware.card.suits(p) && price(&ware.card) > 0);
            }
        }
        let p = &mut game.players[0];
        p.person.traits = vec![traits::by_name("Stage Fright").unwrap()];
        treat(p);
        assert!(p.person.traits.is_empty());
        let before = p.stats.stamina;
        treat(p);
        assert!(p.stats.stamina > before);
    }
}
