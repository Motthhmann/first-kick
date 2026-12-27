//! Options, and the small file that keeps them and your line-up between sessions.
use crate::squad::Loadout;
use crate::*;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Settings {
    pub(crate) fullscreen: bool,
    /// Positions in the lists below.
    pub(crate) speed: usize,
    pub(crate) length: usize,
    pub(crate) goals: usize,
    /// What players shout during a match.
    pub(crate) shouts: bool,
    /// The line at the bottom that says what the mouse does.
    pub(crate) hints: bool,
    /// E picks whoever is nearest to the cursor instead of the ball.
    pub(crate) switch_to_cursor: bool,
    /// Slides go where the mouse points instead of at the ball.
    pub(crate) slide_to_cursor: bool,
    /// Teammates use their own abilities while they do not have the ball.
    pub(crate) mates_use: bool,
    /// Says so when an ability has recovered.
    pub(crate) power_notes: bool,
    /// How well the other teams think, by position in `mind::DIFFICULTIES`.
    pub(crate) difficulty: usize,
    /// Positions in `VOLUMES`.
    pub(crate) effects: usize,
    pub(crate) crowd: usize,
    /// Not an option: how many times the Moth Cup has been won.
    pub(crate) cups: usize,
    /// What you play with, by its position in `balls::SKINS`.
    pub(crate) ball: usize,
}

pub(crate) const SPEEDS: [(&str, f32); 3] = [("Slow", 0.54), ("Normal", 0.66), ("Fast", 0.80)];
pub(crate) const LENGTHS: [(&str, f32); 3] = [("2 min", 120.0), ("3 min", 180.0), ("5 min", 300.0)];
/// Reaching this many goals ends a match early.
pub(crate) const GOALS: [(&str, u8); 3] = [("3 goals", 3), ("5 goals", 5), ("Clock only", u8::MAX)];

pub(crate) const VOLUMES: [(&str, f32); 4] = [
    ("Off", 0.0),
    ("Quiet", 0.35),
    ("Normal", 0.7),
    ("Loud", 1.0),
];

impl Default for Settings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            speed: 1,
            length: 1,
            goals: 0,
            shouts: true,
            hints: true,
            switch_to_cursor: false,
            slide_to_cursor: false,
            mates_use: true,
            power_notes: true,
            difficulty: 2,
            effects: 2,
            crowd: 2,
            cups: 0,
            ball: 0,
        }
    }
}

impl Settings {
    fn numbers(&mut self) -> [(&'static str, &mut usize, usize); 8] {
        [
            ("speed", &mut self.speed, SPEEDS.len()),
            ("length", &mut self.length, LENGTHS.len()),
            ("goals", &mut self.goals, GOALS.len()),
            ("difficulty", &mut self.difficulty, mind::DIFFICULTIES.len()),
            ("effects", &mut self.effects, VOLUMES.len()),
            ("crowd", &mut self.crowd, VOLUMES.len()),
            ("cups", &mut self.cups, usize::MAX),
            ("ball", &mut self.ball, balls::SKINS.len()),
        ]
    }

    fn flags(&mut self) -> [(&'static str, &mut bool); 7] {
        [
            ("fullscreen", &mut self.fullscreen),
            ("shouts", &mut self.shouts),
            ("hints", &mut self.hints),
            ("switch_to_cursor", &mut self.switch_to_cursor),
            ("slide_to_cursor", &mut self.slide_to_cursor),
            ("mates_use", &mut self.mates_use),
            ("power_notes", &mut self.power_notes),
        ]
    }

    pub(crate) fn tempo(&self) -> f32 {
        SPEEDS[self.speed].1
    }
}

fn to_text(settings: &Settings, loadout: &Loadout) -> String {
    let mut out = String::new();
    let mut settings = *settings;
    for (key, value, _) in settings.numbers() {
        out += &format!("{key}={value}\n");
    }
    for (key, value) in settings.flags() {
        out += &format!("{key}={value}\n");
    }
    out + &loadout.to_lines()
}

// Lines that make no sense keep their default.
fn from_text(text: &str, mut loadout: Loadout) -> (Settings, Loadout) {
    let mut settings = Settings::default();
    for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
        for (name, slot, count) in settings.numbers() {
            if name == key {
                *slot = value.parse().ok().filter(|v| *v < count).unwrap_or(*slot);
            }
        }
        for (name, slot) in settings.flags() {
            if name == key {
                *slot = value.parse().unwrap_or(*slot);
            }
        }
        loadout.read_line(key, value);
    }
    (settings, loadout)
}

pub(crate) fn file() -> Option<PathBuf> {
    let home = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join("First Kick").join("save.txt"))
}

pub(crate) fn load() -> (Settings, Loadout) {
    let text = file().and_then(|path| std::fs::read_to_string(path).ok());
    from_text(&text.unwrap_or_default(), Loadout::default())
}

pub(crate) fn save(settings: &Settings, loadout: &Loadout) {
    if let Some(path) = file() {
        write(&path, &to_text(settings, loadout));
    }
}

/// Replaces a save file. A failed write is reported but never stops the game.
pub(crate) fn write(path: &Path, text: &str) {
    // Written next to the old one first, so a power cut never leaves half a file.
    let draft = path.with_extension("new");
    let replace = || -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut file = std::fs::File::create(&draft)?;
        file.write_all(text.as_bytes())?;
        // On the disk before the rename, or a power cut could swap in an empty file.
        file.sync_all()?;
        drop(file);
        std::fs::rename(&draft, path)
    };
    if let Err(error) = replace() {
        eprintln!("could not write {}: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_saving_and_a_damaged_file_gives_the_defaults() {
        let settings = Settings {
            fullscreen: true,
            speed: 2,
            length: 0,
            goals: 2,
            shouts: false,
            hints: false,
            switch_to_cursor: true,
            slide_to_cursor: true,
            mates_use: false,
            power_notes: false,
            difficulty: 3,
            effects: 0,
            crowd: 3,
            cups: 12,
            ball: 4,
        };
        let loadout = Loadout::default();
        let text = to_text(&settings, &loadout);
        assert_eq!(from_text(&text, Loadout::default()), (settings, loadout));
        let broken = "speed=77\nlength=-1\nshouts=perhaps\n===\n\u{0}\nfullscreen";
        let (read, _) = from_text(broken, Loadout::default());
        assert_eq!(read, Settings::default());
    }

    #[test]
    fn a_write_that_fails_halfway_keeps_the_old_file() {
        let folder = std::env::temp_dir().join(format!("first-kick-{}", std::process::id()));
        let path = folder.join("save.txt");
        write(&path, "speed=0\n");
        write(&path, "speed=2\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "speed=2\n");
        let draft = path.with_extension("new");
        assert!(!draft.exists(), "the draft became the save");
        // A folder in the way of the draft stops the write before the swap.
        std::fs::create_dir(&draft).unwrap();
        write(&path, "speed=1\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "speed=2\n");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
