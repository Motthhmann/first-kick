//! Things to do, and what they unlock: classes, the better cards and one secret. What was
//! done is counted by name, for the whole team ("goals"), for a class ("goals:Striker")
//! and against a team ("beat:Cloud Nine").
use crate::career::Career;
use crate::squad::{ARCHETYPES, KEEPERS, archetype};
use crate::*;
use PlayerRole as R;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Prize {
    Class(PlayerRole),
    Card(&'static str),
}

pub(crate) struct Task {
    /// What to do, in the words of the album.
    pub(crate) text: &'static str,
    pub(crate) count: &'static str,
    pub(crate) need: u32,
    pub(crate) prize: Prize,
    /// Nobody is told about it before it is done.
    pub(crate) secret: bool,
}

const fn class(role: PlayerRole, need: u32, count: &'static str, text: &'static str) -> Task {
    Task {
        text,
        count,
        need,
        prize: Prize::Class(role),
        secret: false,
    }
}

const fn card(title: &'static str, need: u32, count: &'static str, text: &'static str) -> Task {
    Task {
        text,
        count,
        need,
        prize: Prize::Card(title),
        secret: false,
    }
}

pub(crate) const TASKS: &[Task] = &[
    class(
        R::Enforcer,
        12,
        "tackles",
        "Win the ball 12 times with tackles",
    ),
    class(R::Poacher, 8, "goals", "Score 8 goals"),
    class(
        R::Trickster,
        15,
        "dribbles",
        "Beat 15 opponents with skill moves",
    ),
    class(R::Sweeper, 15, "interceptions", "Make 15 interceptions"),
    class(R::Sniper, 4, "long goals", "Score 4 goals from far out"),
    class(R::Acrobat, 20, "saves", "Make 20 saves"),
    class(
        R::Wall,
        2,
        "clean sheets",
        "Win twice without letting one in",
    ),
    class(
        R::Rover,
        15,
        "keeper passes",
        "Make 15 passes with your keeper",
    ),
    // Quality 2.
    card("Captain", 3, "wins", "Win 3 matches"),
    card(
        "Wolf Pack",
        20,
        "tackles",
        "Win the ball 20 times with tackles",
    ),
    card(
        "Bullfighter",
        8,
        "dribbles",
        "Beat 8 opponents with skill moves",
    ),
    card("Pickpocket", 8, "interceptions", "Make 8 interceptions"),
    card("Airmail", 12, "high passes", "Make 12 high passes"),
    card("Target Man", 4, "headers", "Win 4 headers"),
    card("Underdog", 1, "comebacks", "Win after falling behind"),
    card(
        "Fashionably Late",
        1,
        "golden goals",
        "Win a match in sudden death",
    ),
    card("Mind Games", 10, "saves", "Make 10 saves"),
    // Quality 3.
    card("Bullet Time", 25, "goals", "Score 25 goals"),
    card("Trick of the Light", 12, "assists", "Set up 12 goals"),
    card(
        "Cat Burglar",
        50,
        "tackles",
        "Win the ball 50 times with tackles",
    ),
    card("Magnet", 35, "interceptions", "Make 35 interceptions"),
    card(
        "Matador",
        40,
        "dribbles",
        "Beat 40 opponents with skill moves",
    ),
    card("Giraffe Neck", 12, "headers", "Win 12 headers"),
    card("Hot Potato", 8, "one-twos", "Play 8 one-twos"),
    card("Libero", 200, "passes", "Make 200 passes"),
    card("Robo Leg", 15, "abilities", "Use active abilities 15 times"),
    card("Snowball", 4, "big wins", "Win 4 matches by three goals"),
    card("Alpha", 10, "wins", "Win 10 matches"),
    card(
        "Vampire",
        3,
        "golden goals",
        "Win 3 matches in sudden death",
    ),
    card(
        "Referee's Whistle",
        5,
        "clean sheets",
        "Win 5 times without letting one in",
    ),
    card("Stunt Double", 3, "hat-tricks", "Score 3 hat-tricks"),
    card("Hypnosis", 45, "saves", "Make 45 saves"),
    card(
        "Portal",
        40,
        "keeper passes",
        "Make 40 passes with your keeper",
    ),
    card("Time Out", 15, "matches", "Play 15 matches"),
    // Quality 4 that a class has to earn.
    card(
        "Golden Boot",
        12,
        "goals:Striker",
        "Score 12 goals with Strikers",
    ),
    card(
        "Poltergeist",
        10,
        "goals:Poacher",
        "Score 10 goals with Poachers",
    ),
    card(
        "Meteor",
        5,
        "long goals:Sniper",
        "Score 5 goals from far out with Snipers",
    ),
    card(
        "Puppeteer",
        8,
        "assists:Playmaker",
        "Set up 8 goals with Playmakers",
    ),
    card(
        "Archangel",
        8,
        "crosses:Winger",
        "Find somebody with 8 crosses from Wingers",
    ),
    card(
        "Hall of Mirrors",
        25,
        "dribbles:Trickster",
        "Beat 25 opponents with Tricksters",
    ),
    card(
        "Ninety Minutes",
        90,
        "passes:Engine",
        "Make 90 passes with Engines",
    ),
    card(
        "Wrecking Ball",
        25,
        "tackles:Enforcer",
        "Win the ball 25 times with Enforcers",
    ),
    card(
        "Fortress",
        25,
        "tackles:Anchor",
        "Win the ball 25 times with Anchors",
    ),
    card(
        "Grandmaster",
        20,
        "interceptions:Sweeper",
        "Make 20 interceptions with Sweepers",
    ),
    card(
        "Cat King",
        30,
        "saves:Keeper",
        "Make 30 saves with a Keeper",
    ),
    card("Kraken", 30, "saves:Wall", "Make 30 saves with a Wall"),
    card(
        "Ice Age",
        30,
        "saves:Acrobat",
        "Make 30 saves with an Acrobat",
    ),
    card(
        "Total Football",
        30,
        "passes:Rover",
        "Make 30 passes with a Rover",
    ),
    // Quality 4 that somebody else has to lose first.
    card(
        "Avalanche",
        3,
        "beat:Swole United",
        "Beat Swole United 3 times",
    ),
    card("Tilt", 2, "beat:Net Profit", "Beat Net Profit twice"),
    card(
        "Ole",
        3,
        "beat:Fringe Benefits",
        "Beat Fringe Benefits 3 times",
    ),
    card(
        "Refraction",
        2,
        "beat:Studio Five-a-Side",
        "Beat Studio Five-a-Side twice",
    ),
    card(
        "Skipper's Speech",
        1,
        "beat:Crown Court",
        "Beat Crown Court",
    ),
    card(
        "Frozen Moment",
        1,
        "beat:Prima Donna FC",
        "Beat Prima Donna FC",
    ),
    card(
        "Grand Theft Football",
        2,
        "beat:Smash & Grab",
        "Beat Smash & Grab twice",
    ),
    card(
        "Wormhole",
        3,
        "beat:The Number 9 Bus",
        "Beat The Number 9 Bus 3 times",
    ),
    card(
        "Skyscraper",
        3,
        "beat:Cloud Nine",
        "Beat Cloud Nine 3 times",
    ),
    card("Inferno", 2, "beat:High Noon", "Beat High Noon twice"),
    card(
        "Total Player",
        2,
        "beat:Press Gang",
        "Beat Press Gang twice",
    ),
    card(
        "Chaos Ball",
        3,
        "beat:Total Nonsense",
        "Beat Total Nonsense 3 times",
    ),
    card("Railgun", 1, "beat:Ctrl Alt Defeat", "Beat Ctrl Alt Defeat"),
    card("The Count", 1, "beat:Nosferatu Nil", "Beat Nosferatu Nil"),
    card(
        "Black Hole",
        1,
        "beat:Area 51-a-Side",
        "Beat Area 51-a-Side",
    ),
    // Quality 5.
    card(
        "Statue Outside the Ground",
        1,
        "titles:Striker",
        "Win a league or the Moth Cup with a Striker",
    ),
    card(
        "Extinction Event",
        1,
        "titles:Sniper",
        "Win a league or the Moth Cup with a Sniper",
    ),
    card(
        "Seraph",
        1,
        "titles:Winger",
        "Win a league or the Moth Cup with a Winger",
    ),
    card(
        "Sphinx",
        2,
        "titles:Keeper",
        "Win two titles with a Keeper in goal",
    ),
    card("One-Man Eleven", 1, "league 2", "Win the County League"),
    Task {
        secret: true,
        ..card(
            cards::DRAGON_SHOES,
            1,
            "beat:Old Smokey's Eleven",
            "Beat what sleeps in Cinder Crater",
        )
    },
];

impl Prize {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Prize::Class(role) => archetype(role).name,
            Prize::Card(title) => title,
        }
    }
}

impl Task {
    pub(crate) fn is_done(&self, career: &Career) -> bool {
        career.open_all || self.progress(career) >= self.need
    }

    pub(crate) fn progress(&self, career: &Career) -> u32 {
        career.count(self.count).min(self.need)
    }
}

/// What has to be done for a card.
pub(crate) fn task_for(title: &str) -> Option<&'static Task> {
    TASKS.iter().find(|t| t.prize == Prize::Card(find(title)))
}

// The same title as it stands in the table.
fn find(title: &str) -> &'static str {
    upgrades::by_title(title).map_or("", |c| c.title)
}

/// Tells the cards and classes what is still locked.
pub(crate) fn apply(career: &Career) {
    let mut cards = Vec::new();
    let mut classes = Vec::new();
    for task in TASKS.iter().filter(|t| !t.is_done(career)) {
        match task.prize {
            Prize::Card(title) => cards.push(title),
            Prize::Class(role) => classes.push((role, format!("{}.", task.text))),
        }
    }
    upgrades::lock(cards);
    squad::shut(classes);
}

/// Everything your side did in a match, by the names the tasks use.
pub(crate) fn deeds(game: &Game) -> Vec<(String, u32)> {
    let mut deeds: Vec<(String, u32)> = Vec::new();
    let mut add = |name: &str, times: u32| {
        if times > 0 {
            deeds.push((name.to_owned(), times));
        }
    };
    let won = game.winner == Some(Side::Home);
    let [ours, theirs] = game.score;
    let team = &game.stats.teams[0];
    add("matches", 1);
    add("wins", won as u32);
    add("clean sheets", (won && theirs == 0) as u32);
    add("big wins", (won && ours >= theirs + 3) as u32);
    add("golden goals", (won && game.overtime) as u32);
    add("comebacks", (won && game.trailed) as u32);
    add("one-twos", team.one_twos);
    add("abilities", team.powers);
    if won {
        add(&format!("beat:{}", game.opponent().name), 1);
        add("titles", game.is_final() as u32);
        if let Some(season) = game.season.as_ref().filter(|_| game.is_final()) {
            add(&format!("league {}", season.league + 1), 1);
        }
    }
    for (i, p) in game.players.iter().enumerate().take(5) {
        let r = &p.record;
        let class = archetype(p.role).name;
        if i == 4 {
            add("keeper passes", r.passes_done);
        }
        add("hat-tricks", (r.goals >= 3) as u32);
        for (name, times) in [
            ("goals", r.goals),
            ("long goals", r.long_goals),
            ("assists", r.assists),
            ("tackles", r.tackles),
            ("interceptions", r.interceptions),
            ("dribbles", r.dribbles),
            ("passes", r.passes_done),
            ("high passes", r.high_done),
            ("crosses", r.crosses_done),
            ("headers", r.headers),
            ("saves", r.saves),
            ("titles", (won && game.is_final()) as u32),
        ] {
            if name != "titles" {
                add(name, times);
            }
            add(&format!("{name}:{class}"), times);
        }
    }
    deeds
}

/// Classes that can be picked, best known first.
pub(crate) fn open_classes(keeper: bool) -> Vec<PlayerRole> {
    let all = if keeper {
        &KEEPERS[..]
    } else {
        &ARCHETYPES[..]
    };
    all.iter()
        .map(|a| a.role)
        .filter(|r| squad::is_open(*r))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_task_has_a_prize_that_exists_and_nothing_is_locked_twice() {
        for (n, task) in TASKS.iter().enumerate() {
            if let Prize::Card(title) = task.prize {
                assert!(upgrades::by_title(title).is_some(), "{title}?");
            }
            let twice = TASKS[..n].iter().any(|t| t.prize == task.prize);
            assert!(!twice, "{}", task.prize.name());
            assert!(task.need > 0 && !task.text.ends_with('.'));
            // Every number in the text is the one that counts.
            let spelled = ["twice", "two"].iter().any(|w| task.text.contains(w));
            let number = task.text.contains(&task.need.to_string());
            assert!(number || spelled || task.need == 1, "{}", task.text);
            if let Some(name) = task.count.strip_prefix("beat:") {
                assert!(teams::by_name(name).is_some(), "{name}?");
            }
            if let Some((_, class)) = task.count.split_once(':').filter(|(k, _)| *k != "beat") {
                let mut all = ARCHETYPES.iter().chain(&KEEPERS);
                assert!(all.any(|a| a.name == class), "{class}?");
            }
        }
    }

    #[test]
    fn a_new_career_starts_with_plenty_and_the_best_is_locked() {
        let career = Career::default();
        apply(&career);
        let share = |quality: u8| {
            let all = cards::CARDS.iter().filter(|c| c.quality == quality);
            let open = all.clone().filter(|c| !upgrades::is_locked(c.title));
            open.count() as f32 / all.count() as f32
        };
        assert!(share(1) > 0.95, "{}", share(1));
        assert!((0.6..0.9).contains(&share(2)), "{}", share(2));
        assert!((0.3..0.8).contains(&share(3)), "{}", share(3));
        let mut best = cards::CARDS.iter().filter(|c| c.quality == 4);
        assert!(best.all(|c| c.strict || upgrades::is_locked(c.title)));
        assert!(open_classes(false).len() >= 4 && open_classes(true).len() == 1);
        assert!(!squad::how_to_open(R::Sniper).is_empty());
        // Somebody who played before there was anything to unlock gets a team that is open.
        let mut old = squad::Loadout::default();
        for (key, value) in [
            ("player0", "Ash,Sniper,"),
            ("player1", "Bea,Winger,"),
            ("player4", "Gus,Wall,"),
        ] {
            old.read_line(key, value);
        }
        old.draw_people(&seed::Seed::random());
        assert!(old.squad.iter().all(|m| squad::is_open(m.role)));
        assert!(old.squad[1].role == R::Winger && old.squad[4].role.is_keeper());
        // What you did opens it.
        let mut career = Career::default();
        let fresh = career.record(vec![("tackles".to_owned(), 30)]);
        assert!(fresh.contains(&"Enforcer") && fresh.contains(&"Wolf Pack"));
        assert!(career.record(vec![("tackles".to_owned(), 1)]).is_empty());
        apply(&career);
        assert!(squad::is_open(R::Enforcer) && !upgrades::is_locked("Wolf Pack"));
        assert!(upgrades::is_locked("Cat Burglar"));
        career.open_all = true;
        apply(&career);
        assert!(upgrades::locked().is_empty() && squad::is_open(R::Sniper));
    }
}
