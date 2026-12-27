//! What goes on in the head of a computer player: how clever they are, and what they like
//! to do. Cleverness belongs to a team and follows the difficulty. Likes belong to a
//! person: they come from the archetype, the traits they were born with, the cards they
//! hold and the way their team plays.
use crate::ai::{
    clamp_pitch, lane_clearance, nearest_opponent_to, nrm, player_speed, target_goal, threat,
};
use crate::luck::gen_range;
use crate::passing::{pass_safety_by, pass_speed, through_speed, travel_time};
use crate::squad::BACK;
use crate::*;

/// How good a computer team is at thinking, each from 0 to 1. Every reaction time and every
/// mistake follows from these, so difficulty is set here and nowhere else.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Skill {
    /// Picking passes and shots, and carrying them out.
    pub(crate) attack: f32,
    /// Reading the game, marking and tackling.
    pub(crate) defence: f32,
    /// When to take somebody on, and when to leave it.
    pub(crate) dribbling: f32,
    /// One-twos, calling runs and squaring it to whoever is better placed.
    pub(crate) teamwork: f32,
    /// Getting the most out of their cards and out of what they are good at.
    pub(crate) cunning: f32,
}

/// The levels to pick from, and what each adds to how well the other teams think. Their
/// legs stay the same: a harder team is a cleverer one, not a faster one.
pub(crate) const DIFFICULTIES: [(&str, f32); 5] = [
    ("Kickabout", -0.20),
    ("Easy", -0.10),
    ("Normal", 0.0),
    ("Hard", 0.14),
    ("Brutal", 0.30),
];

impl Skill {
    /// One number for everything.
    pub(crate) fn level(level: f32) -> Self {
        let at = |by: f32| (level + by).clamp(0.02, 1.0);
        Self {
            attack: at(0.0),
            defence: at(0.0),
            dribbling: at(0.05),
            // The clever things only come with the clever teams.
            teamwork: at(-0.12 + 0.24 * level),
            cunning: at(-0.10 + 0.22 * level),
        }
    }

    pub(crate) fn teammates() -> Self {
        Self {
            attack: 0.60,
            defence: 0.50,
            dribbling: 0.60,
            teamwork: 0.70,
            cunning: 0.60,
        }
    }

    /// The other team, from the first match of a run at 0 to the last at 1.
    pub(crate) fn opponents(late: f32, difficulty: usize) -> Self {
        Self::level(0.35 + 0.33 * late + DIFFICULTIES[difficulty].1)
    }

    pub(crate) fn add(&mut self, attack: f32, defence: f32) {
        self.attack = (self.attack + attack).clamp(0.02, 1.0);
        self.defence = (self.defence + defence).clamp(0.02, 1.0);
    }

    /// Everything at once, with the names used on screen.
    pub(crate) fn parts(&mut self) -> [(&'static str, &mut f32); 5] {
        [
            ("Attack", &mut self.attack),
            ("Defence", &mut self.defence),
            ("Dribbling", &mut self.dribbling),
            ("Teamwork", &mut self.teamwork),
            ("Cunning", &mut self.cunning),
        ]
    }

    // Seconds between a defender's looks at what the attack is doing.
    pub(crate) fn reaction(&self) -> f32 {
        0.44 - 0.34 * self.defence
    }

    // Seconds before defenders read where a pass is going.
    pub(crate) fn pass_reading(&self) -> f32 {
        0.55 - 0.45 * self.defence
    }

    // How far off their opponent a marker stands.
    pub(crate) fn marking_gap(&self) -> f32 {
        80.0 - 55.0 * self.defence
    }

    // How far off the ball carrier the presser stands.
    pub(crate) fn pressing_gap(&self) -> f32 {
        48.0 - 34.0 * self.defence
    }
}

/// What somebody likes to do with a football. Around 0.5 is usual, 0 is never, and past 1
/// they can hardly help themselves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mind {
    /// Taking people on.
    pub(crate) dribble: f32,
    /// Letting the ball go early. Added to how good a pass looks.
    pub(crate) pass: f32,
    /// Having a go from further out and at less of an opening.
    pub(crate) shoot: f32,
    pub(crate) cross: f32,
    /// Passing and going, and giving it back first time.
    pub(crate) one_two: f32,
    /// Telling others where to run.
    pub(crate) lead: f32,
    /// Running in behind without being told.
    pub(crate) runs: f32,
    /// Looking for the best finisher in the team first.
    pub(crate) provide: f32,
    /// Lunging in.
    pub(crate) lunge: f32,
}

fn natural(role: PlayerRole) -> Mind {
    use PlayerRole::*;
    let [
        dribble,
        pass,
        shoot,
        cross,
        one_two,
        lead,
        runs,
        provide,
        lunge,
    ] = match role {
        Striker => [0.55, 0.00, 0.60, 0.1, 0.5, 0.1, 0.6, 0.0, 0.3],
        Poacher => [0.25, 0.02, 0.70, 0.0, 0.5, 0.1, 1.0, 0.0, 0.1],
        Sniper => [0.30, 0.02, 0.95, 0.1, 0.3, 0.2, 0.2, 0.1, 0.1],
        Playmaker => [0.45, 0.06, 0.20, 0.4, 0.7, 0.9, 0.2, 0.6, 0.1],
        Winger => [0.90, -0.02, 0.35, 0.8, 0.5, 0.2, 0.7, 0.3, 0.2],
        Trickster => [1.25, -0.06, 0.45, 0.3, 0.6, 0.1, 0.5, 0.1, 0.1],
        Engine => [0.50, 0.02, 0.35, 0.4, 0.8, 0.2, 0.7, 0.2, 0.5],
        Enforcer => [0.20, 0.00, 0.60, 0.1, 0.2, 0.2, 0.2, 0.2, 1.0],
        Anchor => [0.12, 0.04, 0.20, 0.2, 0.3, 0.5, 0.1, 0.3, 0.6],
        Sweeper => [0.25, 0.04, 0.20, 0.3, 0.4, 0.8, 0.1, 0.4, 0.4],
        Keeper | Wall | Acrobat | Rover => [0.05, 0.02, 0.2, 0.3, 0.3, 0.6, 0.0, 0.3, 0.0],
    };
    Mind {
        dribble,
        pass,
        shoot,
        cross,
        one_two,
        lead,
        runs,
        provide,
        lunge,
    }
}

/// What player `i` is inclined to do right now.
pub(crate) fn mind(game: &Game, i: usize) -> Mind {
    let p = &game.players[i];
    let mut m = natural(p.role);
    traits::lean(p, &mut m);
    let side = p.side.idx();
    let w = &game.weights[side];
    m.dribble += w.dribble;
    m.one_two += w.one_two;
    m.cross += w.cross;
    m.lead += w.lead;
    // The clever ones play to what they have been given.
    let wits = game.skill[side].cunning;
    let has = |a: Ability| if p.has(a) { wits } else { 0.0 };
    use Ability::*;
    m.dribble += 0.45 * has(Phantom)
        + 0.25 * has(HallOfMirrors)
        + 0.35 * has(Nutmeg)
        + 0.30 * has(Wings)
        + 0.25 * has(TotalFootball)
        - 0.30 * has(HotPotato);
    m.one_two += 0.6 * has(GiveAndGo) + 0.4 * has(HotPotato);
    m.cross += 0.4 * has(Airmail);
    m.runs += 0.4 * has(Ghost);
    m.shoot += 0.25 * has(Refraction) + 0.2 * has(TrickOfLight) + 0.4 * has(DragonOfDarkness);
    m.dribble += 0.45 * has(DragonOfDarkness) + 0.2 * has(DragonOfLight);
    m.one_two += 0.5 * has(DragonOfLight);
    m.provide += 0.4 * has(DragonOfLight);
    m.shoot += 0.35 * (has(LongShot) + has(RoboLeg) + has(Knuckleball)).min(1.0);
    m.lunge += 0.8 * has(Reckless) + 0.3 * has(JetSlide);
    if p.has(HotPotato) {
        // Pass until it is hot, then let fly.
        let hot = game.heat(i) >= 4;
        m.pass += if hot { -0.10 } else { 0.10 } * wits;
        m.shoot += if hot { 0.6 } else { 0.0 } * wits;
    }
    m
}

/// How good somebody is in front of goal, for those who look for the best one.
pub(crate) fn finishing(p: &Player) -> f32 {
    let s = &p.stats;
    s.shot + 0.5 * s.composure + 0.25 * s.speed + p.shot_power * 2.0
}

/// The best finisher of a side apart from `not`.
pub(crate) fn best_finisher(game: &Game, side: Side, not: usize) -> Option<usize> {
    (0..10)
        .filter(|j| {
            let p = &game.players[*j];
            *j != not && p.side == side && !p.keeper
        })
        .max_by(|a, b| finishing(&game.players[*a]).total_cmp(&finishing(&game.players[*b])))
}

/// The defender a carrier would have to go past, how far away they are, and whether there
/// is another one right behind.
pub(crate) fn in_front(game: &Game, i: usize, direction: Vec2) -> Option<(usize, f32, bool)> {
    let me = &game.players[i];
    let ahead = |j: &usize| {
        let p = &game.players[*j];
        let way = p.pos - me.pos;
        let along = direction.dot(way);
        p.side != me.side
            && !p.keeper
            && p.stun_timer <= 0.0
            && (12.0..175.0).contains(&along)
            && direction.perp_dot(way).abs() < 62.0
    };
    let gap = |j: usize| game.players[j].pos.distance(me.pos);
    let first = (0..10)
        .filter(ahead)
        .min_by(|a, b| gap(*a).total_cmp(&gap(*b)))?;
    let beyond = me.pos + direction * (gap(first) + 85.0);
    let covered = (0..10).any(|j| {
        let p = &game.players[j];
        j != first && p.side != me.side && !p.keeper && p.pos.distance(beyond) < 80.0
    });
    Some((first, gap(first), covered))
}

/// Whether this player decides to take on whoever is in front of them.
pub(crate) fn takes_them_on(game: &Game, i: usize, direction: Vec2, mind: &Mind) -> bool {
    let p = &game.players[i];
    let wits = game.skill[p.side.idx()].dribbling;
    if p.stamina_now < 30.0 || p.keeper && !p.has(Ability::TotalFootball) {
        return false;
    }
    let Some((_, gap, covered)) = in_front(game, i, direction) else {
        return false;
    };
    let past = clamp_pitch(p.pos + direction * (gap + 110.0), PLAYER_R);
    let gain = threat(p.side, past) - threat(p.side, p.pos);
    let at_the_back = (target_goal(p.side).x - p.pos.x).abs() > W * 0.62;
    let mut want = mind.dribble * (0.45 + 0.55 * wits) + 1.6 * gain + 0.35 * game.strain();
    // Those with an eye for it see when there is no way through, and where it would hurt.
    if covered {
        want -= 0.40 * wits;
    }
    if at_the_back {
        want -= 0.15 + 0.35 * wits;
    }
    if p.stats.dribble < 4.0 {
        want -= 0.15 * wits;
    }
    gen_range(0.0, 1.0) < want * 0.36
}

/// Whether the defender sees the move coming and shuts the door. Only computer players are
/// read like this: at the mouse it is up to you.
pub(crate) fn read_the_move(game: &Game, i: usize, defender: usize) -> bool {
    let (p, d) = (&game.players[i], &game.players[defender]);
    let wits = game.skill[d.side.idx()].defence - game.skill[p.side.idx()].dribbling;
    let hands_on = d.stats.tackle + 0.5 * d.stats.iq - p.stats.dribble - 0.5 * p.stats.composure;
    gen_range(0.0, 1.0) < (0.30 + 0.35 * wits + 0.035 * hands_on).clamp(0.06, 0.75)
}

/// Close enough to go for it, far enough not to run into them.
pub(crate) fn in_dribbling_range(gap: f32, wits: f32) -> bool {
    let (near, far) = (62.0 - 14.0 * wits, 88.0 + 26.0 * wits);
    (near..far).contains(&gap)
}

// Seconds that somebody who passed keeps going for the return.
const ONE_TWO_LIFE: f32 = 2.0;

/// Pass and go: the passer sets off past their man, for the return.
pub(crate) fn give_and_go(game: &mut Game, passer: usize, wall: usize) {
    let p = &game.players[passer];
    if p.keeper || p.stun_timer > 0.0 {
        return;
    }
    // The return comes from where the ball is going, so that is the way that has to be open.
    let from = game.players[wall].pos;
    let Some(to) = run_for(game, passer, 230.0, from) else {
        return;
    };
    game.runs[passer] = Some(Run {
        to,
        life: ONE_TWO_LIFE,
        waited: 0.0,
        kind: RunKind::OneTwo(wall),
    });
}

/// Where somebody could run to be found behind the defence, if it leads anywhere.
fn run_for(game: &Game, i: usize, reach: f32, ball: Vec2) -> Option<Vec2> {
    let p = &game.players[i];
    let rate = |to: Vec2| {
        let room = nearest_opponent_to(game, p.side, to).min(150.0) / 150.0;
        let lane = lane_clearance(&game.players, p.side, ball, to).min(70.0) / 70.0;
        2.4 * (threat(p.side, to) - threat(p.side, p.pos)) + 0.5 * room + 0.4 * lane
    };
    let spots = [-0.8_f32, -0.45, -0.15, 0.15, 0.45, 0.8].map(|angle| {
        let way = Vec2::from_angle(angle).rotate(vec2(p.side.sign(), 0.0));
        p.pos + way * reach
    });
    let mates: Vec<Vec2> = (0..10)
        .filter(|j| *j != i && game.players[*j].side == p.side && !game.players[*j].keeper)
        .map(|j| game.runs[j].map_or(game.players[j].pos, |r| r.to))
        .collect();
    let best = spots
        .into_iter()
        .filter(|to| *to == clamp_pitch(*to, 44.0))
        .filter(|to| mates.iter().all(|m| m.distance(*to) > 95.0))
        .filter(|to| to.distance(target_goal(p.side)) > 70.0)
        .max_by(|a, b| rate(*a).total_cmp(&rate(*b)))?;
    (rate(best) > 0.35).then_some(best)
}

/// Whoever passed to this player and is running for the return.
pub(crate) fn partner(game: &Game, i: usize) -> Option<usize> {
    let wants_it = |r: Run| r.kind == RunKind::OneTwo(i);
    (0..10).find(|j| {
        game.runs[*j].is_some_and(wants_it) && game.players[*j].side == game.players[i].side
    })
}

/// The return pass of a one-two, played first time if it is on. True after a kick.
pub(crate) fn play_it_back(game: &mut Game, i: usize) -> bool {
    let side = game.players[i].side;
    let Some(runner) = partner(game, i) else {
        return false;
    };
    let Some(run) = game.runs[runner] else {
        return false;
    };
    let m = mind(game, i);
    let wits = game.skill[side.idx()].teamwork;
    let (p, r) = (&game.players[i], &game.players[runner]);
    // A step ahead of them, or further into the space they are running to.
    let surprise = 0.55 * game.skill[side.other().idx()].pass_reading();
    let ways = [0.25, 0.50, 0.80, 1.15].map(|seconds| {
        let ahead = (run.to - r.pos).clamp_length_max(player_speed(r) * seconds);
        let to = clamp_pitch(r.pos + ahead, PLAYER_R * 2.0);
        // Firm, or it is no quick one-two.
        let speed = through_speed(p, r, to).max(pass_speed(p, p.pos.distance(to), 330.0));
        let safety = pass_safety_by(game, i, runner, to, 0.0, speed, surprise);
        (to, speed, safety)
    });
    let sure = 0.60 - 0.25 * m.one_two.min(1.0) + 0.15 * (1.0 - wits);
    let on = |(to, _, safety): &(Vec2, f32, f32)| {
        *safety >= sure
            && p.pos.distance(*to) > 60.0
            && threat(side, *to) > threat(side, p.pos) - 0.15
    };
    let worth = |way: &(Vec2, f32, f32)| way.2 + 1.2 * threat(side, way.0);
    let best = ways.into_iter().filter(on);
    let Some((to, speed, _)) = best.max_by(|a, b| worth(a).total_cmp(&worth(b))) else {
        return false;
    };
    let pos = p.pos;
    game.runs[runner] = None;
    game.strike(
        i,
        Kick {
            receiver: Some(runner),
            through: true,
            ..Kick::along(to, speed)
        },
    );
    game.stats.teams[side.idx()].one_twos += 1;
    rules::happened(game, i, rules::Event::OneTwo);
    rules::happened(game, runner, rules::Event::OneTwo);
    let words = ["1-2!", "HAVE IT BACK!", "AND AGAIN!", "THERE YOU GO!"];
    game.phrase(words[gen_range(0, words.len())], Some(i), pos, WHITE);
    true
}

/// Somebody who sees the gap sends a teammate into it. The one with the ball does it most,
/// but anyone with a head for the game may.
pub(crate) fn call_the_runs(game: &mut Game, side: Side, controlled: Option<usize>, dt: f32) {
    let Some(holder) = game.ball.carrier.filter(|c| game.players[*c].side == side) else {
        return;
    };
    let wits = game.skill[side.idx()].teamwork;
    let going = (0..10).filter(|j| game.players[*j].side == side && game.runs[*j].is_some());
    if going.count() >= if wits > 0.75 { 2 } else { 1 } {
        return;
    }
    let voices: Vec<(usize, f32)> = (0..10)
        .filter(|j| game.players[*j].side == side && Some(*j) != controlled)
        .map(|j| {
            let share = if j == holder { 1.0 } else { 0.35 };
            (j, mind(game, j).lead * share)
        })
        .collect();
    let Some(&(voice, loud)) = voices.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return;
    };
    if gen_range(0.0, 1.0) > loud * (0.25 + wits) * 0.95 * dt {
        return;
    }
    let overload = game.weights[side.idx()].overload;
    let free = |j: &usize| {
        let p = &game.players[*j];
        p.side == side
            && !p.keeper
            && *j != holder
            && Some(*j) != controlled
            && (*j % 5 != BACK || overload)
            && p.stun_timer <= 0.0
            && p.stamina_now > 35.0
    };
    // Whoever gets most out of it.
    let worth = |j: usize, to: Vec2| {
        let p = &game.players[j];
        2.0 * (threat(side, to) - threat(side, p.pos)) + 0.03 * finishing(p)
            - 0.10 * travel_time(p, to)
    };
    let plans = (0..10)
        .filter(free)
        .filter_map(|j| run_for(game, j, 260.0, game.ball.pos).map(|to| (j, to)));
    let Some((runner, to)) = plans.max_by(|a, b| worth(a.0, a.1).total_cmp(&worth(b.0, b.1)))
    else {
        return;
    };
    game.runs[runner] = Some(Run {
        to,
        life: 2.6,
        waited: 0.0,
        kind: RunKind::Called,
    });
    game.stats.teams[side.idx()].called_runs += 1;
    let wide = (game.players[holder].pos.y - H * 0.5).abs() > H * 0.2;
    let words: &[&str] = if wide && threat(side, to) > 0.45 {
        &["GET IN THE BOX!", "FAR POST!", "NEAR POST!"]
    } else {
        &[
            "GO ON, RUN!",
            "MAKE THE RUN!",
            "GO GO GO!",
            "IN BEHIND HIM!",
        ]
    };
    let pos = game.players[voice].pos;
    game.phrase(words[gen_range(0, words.len())], Some(voice), pos, WHITE);
}

/// Which way to go for goal: straight at it, a little inside from the wing.
pub(crate) fn way_to_goal(game: &Game, i: usize) -> Vec2 {
    let p = &game.players[i];
    let goal = target_goal(p.side);
    let ahead = goal - vec2(p.side.sign() * 90.0, 0.0);
    nrm(ahead - p.pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel(role: PlayerRole, level: f32) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(80.0 + i as f32 * 40.0, 745.0);
        }
        game.players[0].role = role;
        game.players[0].pos = vec2(700.0, 400.0);
        game.players[5].pos = vec2(820.0, 400.0);
        game.ball.carrier = Some(0);
        game.skill[0] = Skill::level(level);
        game
    }

    #[test]
    fn tricksters_take_people_on_and_anchors_leave_it() {
        let share = |role: PlayerRole| {
            crate::luck::srand(4);
            let game = duel(role, 0.7);
            let m = mind(&game, 0);
            let tries = (0..500).filter(|_| takes_them_on(&game, 0, vec2(1.0, 0.0), &m));
            tries.count()
        };
        let (trickster, anchor) = (share(PlayerRole::Trickster), share(PlayerRole::Anchor));
        assert!(trickster > 2 * anchor, "{trickster} and {anchor}");
    }

    #[test]
    fn the_clever_do_not_run_into_a_second_defender() {
        let share = |level: f32, covered: bool| {
            crate::luck::srand(9);
            let mut game = duel(PlayerRole::Winger, level);
            if covered {
                game.players[6].pos = vec2(905.0, 400.0);
            }
            let m = mind(&game, 0);
            let tries = (0..4000).filter(|_| takes_them_on(&game, 0, vec2(1.0, 0.0), &m));
            tries.count() as i32 / 8
        };
        let lost = |level: f32| share(level, false) - share(level, true);
        let (clever, slow) = (lost(1.0), lost(0.1));
        assert!(clever > slow + 40, "{clever} and {slow} of 500");
    }

    #[test]
    fn a_one_two_comes_back_to_the_one_who_ran() {
        let mut game = duel(PlayerRole::Playmaker, 1.0);
        game.players[1].pos = vec2(760.0, 250.0);
        game.players[1].role = PlayerRole::Playmaker;
        game.players[5].pos = vec2(705.0, 480.0);
        give_and_go(&mut game, 0, 1);
        assert!(game.runs[0].is_some_and(|r| r.kind == RunKind::OneTwo(1)));
        game.ball.carrier = Some(1);
        game.hold_time = 0.2;
        let to = game.runs[0].unwrap().to;
        assert!(play_it_back(&mut game, 1), "run to {to}");
        assert!(game.ball.aim_target == Some(0) && game.ball.through);
        assert!(game.runs[0].is_none());
    }

    #[test]
    fn every_step_of_difficulty_thinks_better() {
        let mut last = 0.0;
        for (n, (name, _)) in DIFFICULTIES.iter().enumerate() {
            for late in [0.0, 1.0] {
                let mut s = Skill::opponents(late, n);
                for (part, value) in s.parts() {
                    assert!((0.0..=1.0).contains(value), "{name} {part} {value}");
                }
            }
            let mut middle = Skill::opponents(0.5, n);
            let sum: f32 = middle.parts().iter().map(|(_, v)| **v).sum();
            assert!(sum > last, "{name}");
            last = sum;
        }
    }
}
