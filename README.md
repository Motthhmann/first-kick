# Five-a-side Roguelite prototype

Five-a-side soccer roguelite prototype in Rust and Macroquad. The current game label is `five_a_side_roguelite_1.4.1.0`.

## Run

Install Rust, open a terminal in this folder, then run:

```powershell
cargo run
```

To create a standalone Windows executable, run:

```powershell
cargo build --release
.\target\release\five_a_side_roguelite.exe
```

The release build is at `target/release/five_a_side_roguelite.exe`. If `.cargo/config.toml` sets a `target-dir`, look in that folder instead. Cargo downloads Macroquad the first time it builds.

The match always plays on the same 1280x800 pitch. Resizing the window scales the whole picture, so speeds and aiming never change. Minimising the window holds the match.

Run the tests with `cargo test`.

## Controls

- **WASD** move the selected outfield player; **Shift** sprints.
- **Left-click a player** to select them.
- **E** switches to the outfield player nearest the ball (or cursor); **V** changes the quick-switch target. The clickable HUD switch panel shows the current mode.
- **Left-drag back from the ball** like a pool cue to aim a shot and set its power. Hover over a teammate briefly to switch the aim preview to a pass; release to send it.
- **Right-click** burst-dribbles toward the cursor when your selected player has the ball; slide-tackles toward an opponent carrier or loose ball on defense; otherwise sends your selected player toward the cursor.
- **Z/X** cycle Balanced, Wide, and Attacking formations; click the formation panel to cycle forward.
- **P** pauses.
- After a goal, click a player card and then an upgrade card.

The match is first to three goals, with a short timer and sudden death if time runs out tied. Players have physical collisions, brief protection after gaining possession, and swept ball contact so quick passes and shots do not skip through players. AI attackers offer width and depth, overlap, make near-post and far-post runs, cross to central runners, dribble into forward space, and use timed sprint bursts. Defenders keep compact cover, pressure the carrier, and shade passing lanes. Goalkeepers patrol within their box and have reduced save reach. The wider goal frame scores as the ball crosses the line; celebrations pause the match before upgrade choices.

## Player stats

Outfield stats are Shot, Dribble, Pass, Tackle; Physique, Speed, Stamina; Vision, IQ, and Composure. The goalkeeper swaps those for Dive, Hands, Pass, Tackle; Height, Agility, Stamina; Vision, IQ, and Reaction. Each stat has two upgrade cards in its role's pool.

## Version numbers

The display label uses four numeric components: `five_a_side_roguelite_1.MAJOR.MINOR.BUGFIX`. The first component stays at `1`; the second marks major gameplay releases, the third marks smaller features, and the fourth marks bug fixes. Cargo's package version uses its required three-component SemVer form in `Cargo.toml`.

## Source layout

- `src/main.rs` holds shared game data and the application loop.
- `src/ai.rs` handles player movement, roles, defensive cover, passing, and goalkeepers.
- `src/controls.rs` handles mouse and keyboard input.
- `src/gameplay.rs` updates the match, ball, saves, and goal celebrations.
- `src/render.rs` draws the pitch, players, HUD, effects, and upgrade screens.
- `src/upgrades.rs` defines the upgrade pools and applies upgrades.
- `src/version.rs` holds the visible four-part game version.
