//! Where your players come from. Every season somebody new turns up. Whoever played a
//! season is done playing: they retire, or stay as a coach and raise the next ones, who get
//! some of their traits and sometimes what they were good at.
use crate::seed::Seed;
use crate::squad::{ARCHETYPES, KEEPERS, Loadout, archetype, used_stats};
use crate::traits::{self, AVERAGE, HIGHEST, Kind, NATURE, Person, TRAITS};
use crate::*;
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Status {
    /// Can be picked for the next season.
    Ready,
    /// Played the last one. Has to retire or become a coach.
    Done,
    /// Raises youngsters on a training pitch for so many more seasons.
    Coach { pitch: usize, left: u8 },
}

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Member {
    pub(crate) id: u32,
    pub(crate) person: Person,
    pub(crate) status: Status,
    /// What they played as last, or would be good at.
    pub(crate) role: PlayerRole,
    pub(crate) matches: u32,
    pub(crate) goals: u32,
    /// Who raised them, or where they were found.
    pub(crate) from: String,
}

pub(crate) struct Building {
    pub(crate) name: &'static str,
    /// What it does at each level, the first being what you start with.
    pub(crate) levels: [&'static str; 4],
}

/// What the next level of any building costs.
pub(crate) const PRICES: [u32; 3] = [30, 70, 130];

pub(crate) const BUILDINGS: [Building; 5] = [
    Building {
        name: "Dormitory",
        levels: ["10 beds", "13 beds", "16 beds", "20 beds"],
    },
    Building {
        name: "Training pitch",
        levels: [
            "1 pitch for 2 coaches",
            "2 pitches for 4 coaches",
            "3 pitches for 6 coaches",
            "Everybody raised here gets a point more",
        ],
    },
    Building {
        name: "Scouts",
        levels: [
            "3 at every trial",
            "4 at every trial, some better",
            "5 at every trial, some better still",
            "6 at every trial, the best around",
        ],
    },
    Building {
        name: "Boot room",
        levels: [
            "Nobody starts with a card",
            "Somebody starts with a training card",
            "Two start with a training card",
            "Three start with a training card",
        ],
    },
    Building {
        name: "Physio room",
        levels: [
            "1 replay a season",
            "2 replays a season",
            "2 replays, and the physio does twice as much",
            "3 replays, and the physio does twice as much",
        ],
    },
];

pub(crate) const DORMITORY: usize = 0;
pub(crate) const PITCHES: usize = 1;
pub(crate) const SCOUTS: usize = 2;
pub(crate) const BOOTS: usize = 3;
pub(crate) const PHYSIO: usize = 4;

/// Coaches a pitch has room for, and seasons somebody stays one.
pub(crate) const COACHES: usize = 2;
const COACHING: u8 = 3;
/// Newcomers who may join for nothing every season, and what everyone after them costs.
const FREE: u8 = 2;
pub(crate) const SIGNING: u32 = 10;
const MOST_TRAITS: usize = 3;
// Points above average that somebody raised here can have at most.
const MOST_POINTS: i32 = 6;

#[derive(Clone, PartialEq, Default, Debug)]
pub(crate) struct Academy {
    pub(crate) members: Vec<Member>,
    /// Who turned up this season.
    pub(crate) trial: Vec<Person>,
    pub(crate) free: u8,
    pub(crate) buildings: [u8; 5],
    /// Seasons finished.
    pub(crate) seasons: u32,
    /// The five are back, but the next season has not been opened yet.
    pub(crate) over: bool,
    seed: String,
    next_id: u32,
}

/// What somebody left behind when they retired.
pub(crate) struct Farewell {
    pub(crate) coins: u32,
    pub(crate) line: String,
}

/// How well somebody would do in a class: what they were born with that it needs, and
/// traits that come out in it.
pub(crate) fn fit(person: &Person, role: PlayerRole) -> f32 {
    let kind = archetype(role);
    let favours = if kind.favours.is_empty() {
        &[UpgradeStat::Dive, UpgradeStat::Hands, UpgradeStat::Reaction][..]
    } else {
        kind.favours
    };
    // The average, so classes that favour three things are not better for it.
    let gifts: f32 = favours.iter().map(|s| person.gift(*s)).sum();
    let suited = person.traits.iter().filter(|t| {
        let t = &TRAITS[**t];
        t.kind != Kind::Flaw && t.suits.contains(&role)
    });
    gifts / favours.len() as f32 * 2.0 + suited.count() as f32 * 1.5
}

/// The class that suits them most, among those that are open.
pub(crate) fn best_class(person: &Person) -> PlayerRole {
    let all = ARCHETYPES.iter().chain(&KEEPERS).map(|a| a.role);
    all.filter(|r| squad::is_open(*r))
        .max_by(|a, b| fit(person, *a).total_cmp(&fit(person, *b)))
        .unwrap_or(PlayerRole::Striker)
}

/// The same, for one place in a team: in goal or outside it.
pub(crate) fn best_open(person: &Person, keeper: bool) -> PlayerRole {
    let open = unlocks::open_classes(keeper).into_iter();
    open.max_by(|a, b| fit(person, *a).total_cmp(&fit(person, *b)))
        .unwrap_or(if keeper {
            PlayerRole::Keeper
        } else {
            PlayerRole::Striker
        })
}

/// What they are best at, compared to others.
pub(crate) fn best_stat(person: &Person, keeper: bool) -> UpgradeStat {
    let stats = used_stats(keeper).iter().copied();
    stats
        .max_by(|a, b| person.gift(*a).total_cmp(&person.gift(*b)))
        .unwrap_or(UpgradeStat::Speed)
}

impl Academy {
    pub(crate) fn level(&self, building: usize) -> usize {
        self.buildings[building].min(3) as usize
    }

    pub(crate) fn beds(&self) -> usize {
        [10, 13, 16, 20][self.level(DORMITORY)]
    }

    pub(crate) fn pitches(&self) -> usize {
        (1 + self.level(PITCHES)).min(3)
    }

    /// How often a lost match can be played again in a season.
    pub(crate) fn replays(&self) -> u8 {
        [1, 2, 2, 3][self.level(PHYSIO)]
    }

    pub(crate) fn get(&self, id: u32) -> Option<&Member> {
        self.members.iter().find(|m| m.id == id)
    }

    pub(crate) fn get_mut(&mut self, id: u32) -> Option<&mut Member> {
        self.members.iter_mut().find(|m| m.id == id)
    }

    pub(crate) fn ready(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.status == Status::Ready)
    }

    /// Those who still have to decide what to do with the rest of their life.
    pub(crate) fn done(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.status == Status::Done)
    }

    pub(crate) fn coaches(&self, pitch: usize) -> Vec<&Member> {
        let on = |m: &&Member| matches!(m.status, Status::Coach { pitch: p, .. } if p == pitch);
        self.members.iter().filter(on).collect()
    }

    fn stream(&self, purpose: &str) -> RandGenerator {
        let seed = Seed::typed(&self.seed).unwrap_or_else(Seed::random);
        // Nothing here is decided twice with the same numbers.
        seed.stream(purpose, (self.seasons * 1000 + self.next_id) as usize)
    }

    fn a_name(&self, stream: &RandGenerator) -> &'static str {
        let mut taken: Vec<&str> = self.members.iter().map(|m| m.person.name).collect();
        taken.extend(self.trial.iter().map(|p| p.name));
        names::draw(stream, &taken)
    }

    fn join(&mut self, person: Person, from: &str) -> u32 {
        self.next_id += 1;
        self.members.push(Member {
            id: self.next_id,
            role: best_class(&person),
            person,
            status: Status::Ready,
            matches: 0,
            goals: 0,
            from: from.to_owned(),
        });
        self.next_id
    }

    /// A new academy with its first few players.
    pub(crate) fn found(&mut self, seed: &str) {
        *self = Self {
            seed: seed.to_owned(),
            ..Self::default()
        };
        self.fill_up(7, "Was here first");
        self.open_trial();
    }

    // People from around the corner, until there are enough to play.
    fn fill_up(&mut self, enough: usize, from: &str) {
        while self.ready().count() < enough {
            let stream = self.stream("around the corner");
            let name = self.a_name(&stream);
            let person = Person::random(&stream, name, 0);
            self.join(person, from);
        }
    }

    fn open_trial(&mut self) {
        self.hold_trial(0);
    }

    /// Newcomers turn up, each with so many points more than they would have.
    pub(crate) fn hold_trial(&mut self, more: i8) {
        let level = self.level(SCOUTS);
        self.free = FREE;
        self.trial.clear();
        for _ in 0..3 + level {
            self.next_id += 1;
            let stream = self.stream("trial");
            let name = self.a_name(&stream);
            let talent = stream.gen_range(0, level as i8 + 1) + more;
            self.trial.push(Person::random(&stream, name, talent));
        }
    }

    pub(crate) fn has_room(&self) -> bool {
        self.members.len() < self.beds()
    }

    /// What the next one from the trial costs.
    pub(crate) fn price(&self) -> u32 {
        if self.free > 0 { 0 } else { SIGNING }
    }

    /// Somebody from the trial joins. False if there is no bed or no money for it.
    pub(crate) fn sign(&mut self, n: usize, coins: &mut u32) -> bool {
        let price = self.price();
        if !self.has_room() || *coins < price || n >= self.trial.len() {
            return false;
        }
        *coins -= price;
        self.free = self.free.saturating_sub(1);
        let person = self.trial.remove(n);
        self.join(person, "Found at a trial");
        true
    }

    pub(crate) fn upgrade(&mut self, building: usize, coins: &mut u32) -> bool {
        let level = self.level(building);
        let Some(price) = PRICES.get(level).filter(|p| **p <= *coins) else {
            return false;
        };
        *coins -= price;
        self.buildings[building] += 1;
        true
    }

    pub(crate) fn has_place_on(&self, pitch: usize) -> bool {
        pitch < self.pitches() && self.coaches(pitch).len() < COACHES
    }

    /// The first pitch that could do with another coach.
    pub(crate) fn free_pitch(&self) -> Option<usize> {
        (0..self.pitches()).find(|p| self.has_place_on(*p))
    }

    pub(crate) fn make_coach(&mut self, id: u32, pitch: usize) -> bool {
        let free = self.has_place_on(pitch);
        match self.get_mut(id).filter(|_| free) {
            Some(m) => {
                let left = match m.status {
                    Status::Coach { left, .. } => left,
                    _ => COACHING,
                };
                m.status = Status::Coach { pitch, left };
                true
            }
            None => false,
        }
    }

    /// Lets somebody go for good. Who played a season gets a match in their honour: it pays,
    /// and a youngster who watched picks something up.
    pub(crate) fn retire(&mut self, id: u32) -> Option<Farewell> {
        let at = self.members.iter().position(|m| m.id == id)?;
        let gone = self.members.remove(at);
        let name = gone.person.name;
        if gone.status == Status::Ready {
            return Some(Farewell {
                coins: 0,
                line: format!("{name} went home"),
            });
        }
        let coins = 5 + gone.matches.min(12) + gone.goals.min(15) / 3;
        let stream = self.stream("testimonial");
        let keeper = gone.role.is_keeper();
        let stat = best_stat(&gone.person, keeper);
        let heirs: Vec<u32> = self.ready().map(|m| m.id).collect();
        let mut line = format!("{name} retired. The testimonial made {coins} coins");
        if heirs.is_empty() || stream.gen_range(0, 100) >= 60 {
            return Some(Farewell { coins, line });
        }
        let heir = heirs[stream.gen_range(0, heirs.len())];
        let gift = gone.person.traits.iter().copied();
        let gift = gift
            .filter(|t| TRAITS[*t].kind == Kind::Gift)
            .find(|_| stream.gen_range(0, 100) < 35);
        if let Some(m) = self.get_mut(heir) {
            let who = m.person.name;
            match gift
                .filter(|t| m.person.traits.len() < MOST_TRAITS && !m.person.traits.contains(t))
            {
                Some(t) => {
                    m.person.traits.push(t);
                    line += &format!(", and {who} learnt {}", TRAITS[t].name);
                }
                None => {
                    if m.person.raise(stat, 1) {
                        line += &format!(", and {who} got better at {}", stat.name());
                    }
                }
            }
        }
        Some(Farewell { coins, line })
    }

    /// Five who could play together, each where they would do best.
    pub(crate) fn best_five(&self) -> Loadout {
        let mut loadout = Loadout::default();
        let best = |p: &Person, keeper: bool| {
            let open = unlocks::open_classes(keeper).into_iter();
            open.map(|r| (r, fit(p, r)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap_or((loadout.squad[4 * keeper as usize].role, 0.0))
        };
        let mut left: Vec<&Member> = self.ready().collect();
        if left.len() < 5 {
            return loadout;
        }
        // In goal goes whoever would be missed least outside it.
        let missed = |m: &&Member| best(&m.person, true).1 - best(&m.person, false).1;
        let keeper = (0..left.len())
            .max_by(|a, b| missed(&left[*a]).total_cmp(&missed(&left[*b])))
            .unwrap_or(0);
        let keeper = left.remove(keeper);
        left.sort_by(|a, b| {
            let of = |m: &Member| best(&m.person, false).1;
            of(b).total_cmp(&of(a))
        });
        let mut field: Vec<(&Member, PlayerRole)> = left[..4]
            .iter()
            .map(|m| (*m, best(&m.person, false).0))
            .collect();
        // Whoever wants to be up front goes there.
        field.sort_by(|a, b| archetype(b.1).eager.total_cmp(&archetype(a.1).eager));
        let goal = (keeper, best(&keeper.person, true).0);
        let five = field.into_iter().chain([goal]);
        let squad: Vec<squad::Member> = five
            .map(|(m, role)| squad::Member {
                id: m.id,
                person: m.person.clone(),
                role,
            })
            .collect();
        for (slot, member) in loadout.squad.iter_mut().zip(squad) {
            *slot = member;
        }
        loadout
    }

    /// The boot room: some of the five set off with a training card.
    pub(crate) fn hand_out_boots(&self, game: &mut Game) {
        let luck = game.seed.stream("boots", 0);
        let mut left: Vec<usize> = (0..5).collect();
        for _ in 0..self.level(BOOTS) {
            let who = left.swap_remove(luck.gen_range(0, left.len()));
            let p = &game.players[who];
            if let Some(card) = upgrades::found(&luck, p, 1, &game.locked) {
                upgrades::take(&mut game.players[who], card);
            }
        }
    }

    /// The five who played come home, with everything that happened to them on the way.
    pub(crate) fn come_home(&mut self, players: &[Player]) {
        for p in players {
            if let Some(m) = self.get_mut(p.id) {
                m.person = p.person.clone();
                m.role = p.role;
                m.matches += p.run.matches;
                m.goals += p.run.goals;
                m.status = Status::Done;
            }
        }
        self.over = true;
    }

    /// Whether five would be left if somebody went home.
    pub(crate) fn can_spare(&self) -> bool {
        self.ready().count() > 5
    }

    /// The next season: coaches present who they raised, some of them leave, and there is a
    /// new trial. Whoever never decided retires. Returns what happened, line by line.
    pub(crate) fn next_season(&mut self, coins: &mut u32) -> Vec<String> {
        let mut news = Vec::new();
        let undecided: Vec<u32> = self.done().map(|m| m.id).collect();
        for id in undecided {
            if let Some(farewell) = self.retire(id) {
                *coins += farewell.coins;
                news.push(farewell.line);
            }
        }
        self.seasons += 1;
        self.over = false;
        for pitch in 0..self.pitches() {
            let coaches: Vec<Member> = self.coaches(pitch).into_iter().cloned().collect();
            let Some(first) = coaches.first() else {
                continue;
            };
            if !self.has_room() {
                news.push("Somebody was ready to join, but there is no bed for them".to_owned());
                continue;
            }
            let stream = self.stream("graduate");
            let name = self.a_name(&stream);
            let extra = (self.level(PITCHES) == 3) as i32;
            let person = raise(&stream, name, &coaches, extra);
            let who = match coaches.get(1) {
                Some(second) => format!("{} and {}", first.person.name, second.person.name),
                None => first.person.name.to_owned(),
            };
            self.join(person, &format!("Raised by {who}"));
            news.push(format!("{name} joins, raised by {who}"));
        }
        for m in &mut self.members {
            if let Status::Coach { left, .. } = &mut m.status {
                *left -= 1;
            }
        }
        let over = |m: &Member| matches!(m.status, Status::Coach { left: 0, .. });
        for m in self.members.iter().filter(|m| over(m)) {
            news.push(format!("{} has coached enough and leaves", m.person.name));
        }
        self.members.retain(|m| !over(m));
        self.fill_up(5, "Lives around the corner");
        self.open_trial();
        news
    }

    /// Puts right whatever a damaged file broke, or starts from nothing.
    pub(crate) fn mend(&mut self) {
        if self.members.is_empty() {
            let seed = Seed::random();
            let buildings = self.buildings;
            self.found(seed.text());
            self.buildings = buildings;
            return;
        }
        if self.seed.is_empty() {
            self.seed = Seed::random().text().to_owned();
        }
        let highest = self.members.iter().map(|m| m.id).max().unwrap_or(0);
        self.next_id = self.next_id.max(highest);
    }

    pub(crate) fn to_lines(&self) -> String {
        let levels = self.buildings.map(|b| b.to_string()).join(",");
        let mut out = format!(
            "academy={}|{}|{}|{}|{levels}|{}\n",
            self.seed, self.seasons, self.next_id, self.free, self.over
        );
        for p in &self.trial {
            out += &format!("trial={}\n", p.to_text());
        }
        for m in &self.members {
            let status = match m.status {
                Status::Ready => "ready".to_owned(),
                Status::Done => "done".to_owned(),
                Status::Coach { pitch, left } => format!("coach {pitch} {left}"),
            };
            out += &format!(
                "member={}|{}|{status}|{}|{}|{}|{}\n",
                m.id,
                m.person.to_text(),
                archetype(m.role).name,
                m.matches,
                m.goals,
                m.from
            );
        }
        out
    }

    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        let parts: Vec<&str> = value.split('|').collect();
        match key {
            "academy" => {
                if let [seed, seasons, next, free, levels, over] = parts[..] {
                    self.over = over == "true";
                    self.seed = seed.to_owned();
                    self.seasons = seasons.parse().unwrap_or(0);
                    self.next_id = next.parse().unwrap_or(0);
                    self.free = free.parse().unwrap_or(0);
                    for (slot, level) in self.buildings.iter_mut().zip(levels.split(',')) {
                        *slot = level.parse().unwrap_or(0).min(3);
                    }
                }
            }
            "trial" => self.trial.extend(Person::from_parts(&parts)),
            "member" => self.members.extend(read_member(&parts)),
            _ => {}
        }
    }
}

fn read_member(parts: &[&str]) -> Option<Member> {
    let [id, name, born, traits, status, role, matches, goals, from] = parts[..] else {
        return None;
    };
    let words: Vec<&str> = status.split(' ').collect();
    let status = match words[..] {
        ["coach", pitch, left] => Status::Coach {
            pitch: pitch.parse().ok().filter(|p| *p < 3)?,
            left: left.parse().ok()?,
        },
        ["done"] => Status::Done,
        _ => Status::Ready,
    };
    let mut all = ARCHETYPES.iter().chain(&KEEPERS);
    Some(Member {
        id: id.parse().ok()?,
        person: Person::from_parts(&[name, born, traits])?,
        status,
        role: all.find(|a| a.name == role)?.role,
        matches: matches.parse().unwrap_or(0),
        goals: goals.parse().unwrap_or(0),
        from: from.to_owned(),
    })
}

// Somebody who takes after their coaches. They get what one of them was good at more often
// than what the other was not, and a trait of theirs more likely if it is a good one.
fn raise(stream: &RandGenerator, name: &'static str, coaches: &[Member], extra: i32) -> Person {
    let mut person = Person::random(stream, name, 0);
    person.traits.clear();
    let parents: Vec<&Person> = coaches.iter().map(|m| &m.person).collect();
    for (n, own) in person.born.iter_mut().enumerate() {
        if stream.gen_range(0, 100) >= 72 {
            continue;
        }
        let best = parents.iter().map(|p| p.born[n]).max().unwrap_or(*own);
        let other = parents[stream.gen_range(0, parents.len())].born[n];
        *own = if stream.gen_range(0, 100) < 60 {
            best
        } else {
            other
        };
    }
    // Nobody gets better at everything: the points are what they were, and a few more.
    for (range, share) in [(0..10_usize, 1), (10..15, 2)] {
        let usual: i32 = AVERAGE[range.clone()].iter().map(|v| *v as i32).sum();
        let over = parents.iter().map(|p| {
            let sum: i32 = p.born[range.clone()].iter().map(|v| *v as i32).sum();
            sum - usual
        });
        let before = over.sum::<i32>() / parents.len() as i32;
        let more = (before + extra + stream.gen_range(0, 2)).clamp(0, MOST_POINTS / share);
        person.settle_on(stream, range, usual + more);
    }
    let mut left: Vec<usize> = parents.iter().flat_map(|p| p.traits.clone()).collect();
    left.dedup();
    for t in left {
        let odds = match TRAITS[t].kind {
            Kind::Gift => 62,
            Kind::Quirk => 48,
            Kind::Flaw => 30,
        };
        let full = person.traits.len() >= MOST_TRAITS;
        if !full && !person.traits.contains(&t) && stream.gen_range(0, 100) < odds {
            person.traits.push(t);
        }
    }
    // Something nobody taught them.
    if person.traits.is_empty() || stream.gen_range(0, 100) < 14 {
        let own = traits::draw(stream, &person.traits);
        if person.traits.len() < MOST_TRAITS {
            person.traits.push(own);
        }
    }
    debug_assert!(person.born.iter().all(|v| *v <= HIGHEST));
    person
}

/// The stats that stand out in somebody, best first, for a line about them.
pub(crate) fn strengths(person: &Person, keeper: bool) -> Vec<(UpgradeStat, i8)> {
    let used = used_stats(keeper);
    let mut list: Vec<(UpgradeStat, i8)> = NATURE
        .iter()
        .filter(|s| used.contains(s))
        .map(|s| (*s, person.gift(*s) as i8))
        .filter(|(_, by)| *by > 0)
        .collect();
    list.sort_by_key(|(_, by)| -by);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn academy() -> Academy {
        let mut a = Academy::default();
        a.found("SCHOOL");
        a
    }

    #[test]
    fn a_new_academy_has_a_team_and_a_trial_and_a_seed_decides_who() {
        let a = academy();
        assert_eq!((a.ready().count(), a.trial.len()), (7, 3));
        assert_eq!(a, academy());
        let mut names: Vec<&str> = a.members.iter().map(|m| m.person.name).collect();
        names.extend(a.trial.iter().map(|p| p.name));
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 10);
        let mut coins = 0;
        let mut b = a.clone();
        assert!(b.sign(0, &mut coins) && b.sign(0, &mut coins));
        assert!(!b.sign(0, &mut coins), "the third costs something");
        coins = 25;
        assert!(b.sign(0, &mut coins) && coins == 15);
        assert!(!b.has_room());
    }

    #[test]
    fn whoever_played_is_done_and_coaches_pass_things_on() {
        let mut a = academy();
        let mut game = Game::new();
        let ids: Vec<u32> = a.ready().take(5).map(|m| m.id).collect();
        for (p, id) in game.players.iter_mut().zip(&ids) {
            p.id = *id;
            p.person = a.get(*id).unwrap().person.clone();
            p.run.matches = 9;
            p.run.goals = 4;
        }
        a.come_home(&game.players[..5]);
        assert_eq!((a.done().count(), a.ready().count()), (5, 2));
        assert!(a.over && !a.can_spare());
        let strong = traits::by_name("Provider").unwrap();
        a.get_mut(ids[0]).unwrap().person.traits = vec![strong];
        a.get_mut(ids[1]).unwrap().person.traits = vec![strong];
        assert!(a.make_coach(ids[0], 0) && a.make_coach(ids[1], 0));
        assert!(!a.make_coach(ids[2], 0) && a.free_pitch().is_none());
        let mut coins = 0;
        let farewell = a.retire(ids[2]).unwrap();
        assert!(farewell.coins >= 15 && a.get(ids[2]).is_none());
        let mut inherited = 0;
        for season in 1..=3 {
            let news = a.next_season(&mut coins);
            assert_eq!(a.seasons, season);
            assert!(news.iter().any(|n| n.contains("raised by")), "{news:?}");
            let young = a.members.last().unwrap();
            inherited += young.person.traits.contains(&strong) as u32;
            assert!(!young.person.traits.is_empty());
            let (field, goal) = young.person.points();
            assert!((45..=51).contains(&field) && (15..=18).contains(&goal));
        }
        assert!(inherited >= 1 && coins > 0);
        assert!(a.coaches(0).is_empty(), "three seasons is enough");
        assert!(a.done().count() == 0 && a.ready().count() >= 5);
    }

    #[test]
    fn there_is_always_a_team_even_if_everybody_leaves() {
        let mut a = academy();
        for id in a.members.iter().map(|m| m.id).collect::<Vec<_>>() {
            a.retire(id);
        }
        a.next_season(&mut 0);
        assert!(a.ready().count() >= 5);
    }

    #[test]
    fn raising_players_for_ages_never_makes_a_monster() {
        let mut a = academy();
        a.buildings = [3; 5];
        for _ in 0..40 {
            let best: Vec<u32> = {
                let mut all: Vec<&Member> = a.ready().collect();
                all.sort_by_key(|m| -m.person.points().0);
                all.iter().map(|m| m.id).collect()
            };
            for id in best {
                if let Some(pitch) = a.free_pitch() {
                    a.make_coach(id, pitch);
                }
            }
            a.next_season(&mut 0);
            for m in &a.members {
                let (field, goal) = m.person.points();
                // A point more here and there is from a testimonial.
                assert!(field <= 49 + MOST_POINTS && goal <= 20, "{field} {goal}");
                assert!(m.person.traits.len() <= MOST_TRAITS);
                assert!(m.person.born.iter().all(|v| (1..=HIGHEST).contains(v)));
            }
            while !a.has_room() {
                let id = a.members[0].id;
                a.retire(id);
            }
        }
    }

    #[test]
    fn people_are_told_what_they_would_be_good_at() {
        let mut person = Person::plain("Ash");
        person.raise(UpgradeStat::Shot, 3);
        person.raise(UpgradeStat::Vision, 3);
        assert!(fit(&person, PlayerRole::Sniper) > fit(&person, PlayerRole::Anchor));
        squad::shut(vec![(PlayerRole::Sniper, "x".to_owned())]);
        assert_ne!(best_class(&person), PlayerRole::Sniper);
        squad::shut(Vec::new());
        assert_eq!(best_class(&person), PlayerRole::Sniper);
        assert_eq!(strengths(&person, false).len(), 2);
    }
}
