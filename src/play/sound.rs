//! Sounds. The match and the menus queue cues; once a frame they are played here,
//! together with a crowd that gets louder as the ball nears a goal.
use crate::settings::{Settings, VOLUMES};
use crate::*;
use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cue {
    // On the ball.
    Pass,
    Shot,
    Power,
    Wall,
    Post,
    Net,
    // Duels and keepers.
    Block,
    Tackle,
    Slide,
    Save,
    // Keepers with other ideas.
    Slap,
    Freeze,
    Portal,
    Horn,
    // Abilities on a key: used, and ready again.
    Ability,
    Ready,
    Prism,
    Whoosh,
    Switch,
    Ping,
    // The referee and the stands.
    Whistle,
    Count,
    Overtime,
    FullTime,
    Cheer,
    Groan,
    // The name card after a goal.
    Swoosh,
    Slam,
    // Menus.
    Tick,
    Click,
    Back,
    Toggle,
    Deal,
    Card,
    Evolve,
    Deny,
}

type Entry = (Cue, f32, &'static [&'static [u8]]);

macro_rules! ogg {
    ($($name:literal),+) => {
        &[$(include_bytes!(concat!("../../assets/sounds/", $name, ".ogg"))),+]
    };
}

// How loud each cue is, and its recordings. One of them is picked at random.
const LIBRARY: &[Entry] = &[
    (Cue::Pass, 0.55, ogg!("pass1", "pass2", "pass3")),
    (Cue::Shot, 0.80, ogg!("shot1", "shot2")),
    (Cue::Power, 0.95, ogg!("power")),
    (Cue::Wall, 0.45, ogg!("wall1", "wall2")),
    (Cue::Post, 0.90, ogg!("post1", "post2")),
    (Cue::Net, 0.90, ogg!("net")),
    (Cue::Block, 0.50, ogg!("wall1", "tackle")),
    (Cue::Tackle, 0.65, ogg!("tackle")),
    (Cue::Slide, 0.55, ogg!("slide")),
    (Cue::Save, 0.80, ogg!("save")),
    (Cue::Slap, 0.80, ogg!("slap")),
    (Cue::Freeze, 0.70, ogg!("freeze")),
    (Cue::Portal, 0.65, ogg!("portal")),
    (Cue::Horn, 0.60, ogg!("horn")),
    (Cue::Ability, 0.60, ogg!("ability")),
    (Cue::Ready, 0.45, ogg!("ready")),
    (Cue::Prism, 0.55, ogg!("prism")),
    (Cue::Whoosh, 0.40, ogg!("whoosh")),
    (Cue::Switch, 0.30, ogg!("tick")),
    (Cue::Ping, 0.45, ogg!("ping")),
    (Cue::Count, 0.45, ogg!("count")),
    (Cue::Whistle, 0.50, ogg!("whistle")),
    (Cue::Overtime, 0.50, ogg!("whistle_long")),
    (Cue::FullTime, 0.55, ogg!("full_time")),
    (Cue::Cheer, 0.85, ogg!("cheer", "cheer_big")),
    (Cue::Groan, 0.70, ogg!("away_cheer")),
    (Cue::Swoosh, 0.75, ogg!("whoosh_big")),
    (Cue::Slam, 0.85, ogg!("slam")),
    (Cue::Tick, 0.16, ogg!("tick")),
    (Cue::Click, 0.55, ogg!("click")),
    (Cue::Back, 0.50, ogg!("back")),
    (Cue::Toggle, 0.45, ogg!("toggle")),
    (Cue::Deal, 0.55, ogg!("deal")),
    (Cue::Card, 0.70, ogg!("card")),
    (Cue::Evolve, 0.75, ogg!("evolve")),
    (Cue::Deny, 0.40, ogg!("deny")),
];

const CROWD: &[u8] = include_bytes!("../../assets/sounds/crowd.ogg");

// The same sound twice within this many seconds only gets louder, not clearer.
const APART: f64 = 0.05;

/// Everything loaded. The default is silence.
#[derive(Default)]
pub(crate) struct Sounds {
    // In the order of `LIBRARY`, with when each was last heard.
    loaded: Vec<(Vec<Sound>, f64)>,
    crowd: Option<Sound>,
    crowd_volume: f32,
}

impl Sounds {
    pub(crate) async fn load() -> Self {
        let mut loaded = Vec::new();
        for (_, _, files) in LIBRARY {
            let mut takes = Vec::new();
            for file in *files {
                takes.extend(load_sound_from_bytes(file).await.ok());
            }
            loaded.push((takes, 0.0));
        }
        let crowd = load_sound_from_bytes(CROWD).await.ok();
        if let Some(crowd) = &crowd {
            let quiet = PlaySoundParams {
                looped: true,
                volume: 0.0,
            };
            play_sound(crowd, quiet);
        }
        Self {
            loaded,
            crowd,
            crowd_volume: 0.0,
        }
    }

    pub(crate) fn play(&mut self, cues: &[Cue], settings: &Settings) {
        let master = VOLUMES[settings.effects].1;
        let now = get_time();
        for (n, (cue, volume, _)) in LIBRARY.iter().enumerate() {
            let Some((takes, last)) = self.loaded.get_mut(n) else {
                return;
            };
            if master <= 0.0 || takes.is_empty() || !cues.contains(cue) || now - *last < APART {
                continue;
            }
            *last = now;
            // Never quite the same loudness twice.
            let volume = volume * master * gen_range(0.88, 1.0);
            let take = &takes[gen_range(0, takes.len())];
            play_sound(
                take,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    /// Moves the crowd toward `level`, from 0 to 1, over about a second.
    pub(crate) fn crowd(&mut self, level: f32, settings: &Settings) {
        let Some(crowd) = &self.crowd else {
            return;
        };
        let wanted = level * VOLUMES[settings.crowd].1;
        let share = (get_frame_time() * 1.8).min(1.0);
        let next = self.crowd_volume + (wanted - self.crowd_volume) * share;
        if (next - self.crowd_volume).abs() > 0.0005 {
            self.crowd_volume = next;
            set_sound_volume(crowd, next);
        }
    }
}

/// How excited the crowd is about a match, from 0 to 1.
pub(crate) fn excitement(game: &Game) -> f32 {
    match game.phase {
        _ if game.paused => 0.15,
        Phase::GoalCelebration => 0.9,
        // The crowd stays for the scene after a win.
        Phase::FullTime if game.party.ending.is_some() && game.winner == Some(Side::Home) => 0.9,
        Phase::Playing => {
            // Builds over the last third of the pitch, on either end.
            let near = (game.ball.pos.x - W * 0.5).abs() / (W * 0.5);
            let danger = ((near - 0.35) / 0.6).clamp(0.0, 1.0);
            let shot = if game.ball.is_shot { 0.2 } else { 0.0 };
            let late = if game.overtime { 0.15 } else { 0.0 };
            (0.35 + 0.35 * danger + shot + late).min(1.0)
        }
        _ => 0.2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_has_one_entry_with_real_recordings() {
        for (n, (cue, volume, files)) in LIBRARY.iter().enumerate() {
            assert!(LIBRARY[..n].iter().all(|e| e.0 != *cue), "{cue:?}");
            assert!((0.0..=1.0).contains(volume) && !files.is_empty());
            assert!(files.iter().all(|f| f.starts_with(b"OggS")), "{cue:?}");
        }
        assert_eq!(LIBRARY.len(), Cue::Deny as usize + 1);
    }

    #[test]
    fn a_match_makes_the_sounds_that_go_with_it() {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        assert!(game.cues.contains(&Cue::Whistle));
        game.cues.clear();
        game.players[0].pos = vec2(1100.0, H * 0.5);
        for (i, p) in game.players.iter_mut().enumerate().skip(5) {
            p.pos = vec2(200.0, 80.0 + i as f32 * 20.0);
        }
        game.kick(0, Kick::shot(vec2(W - 32.0, H * 0.5), 700.0));
        assert!(game.cues.contains(&Cue::Shot));
        for _ in 0..90 {
            gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
        }
        assert!(game.cues.contains(&Cue::Net) && game.cues.contains(&Cue::Cheer));
        assert_eq!(excitement(&game), 0.9);
    }
}
