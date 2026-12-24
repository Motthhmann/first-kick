# Five-a-side Roguelite prototype

Five-a-side soccer roguelite prototype in Rust and Macroquad. The current game label is `five_a_side_roguelite_1.6.0.0`.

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
- **Click a player** to select them.
- **E** switches to the outfield player nearest the ball (or cursor); **V** changes the quick-switch target. The clickable HUD switch panel shows the current mode.
- **Hold left click** to charge a shot toward the cursor (full power after about 0.8 seconds) and release to shoot. **Drag sideways while holding to curl it**: the ball starts toward where you first aimed and bends to where you let go. The arrow shows the path.
- **Hover over a teammate while holding** to pass to them instead. They stay chosen while you **pull the cursor into open space**, and letting go there plays a through ball that they run onto. Passes bend around opponents when the passer can curl enough. Release on the player with the ball to cancel.
- **Right-click** burst-dribbles toward the cursor when your selected player has the ball, shaking off pressure at the cost of stamina. **While sprinting it knocks the ball ahead** to race a defender for it. Without the ball it slide-tackles. When a teammate has the ball it sends your selected player to the cursor.
- **Hover over any player** to see their abilities, opponents included.
- **Z/X** cycle Balanced, Wide, and Attacking formations; click the formation panel to cycle forward.
- **P** pauses. **F3** shows live match statistics.
- After your own goal, click a player card and then an upgrade card. Conceding gives no card.

## A run

A run is six matches and ends with the first defeat. Upgrades carry over. Winning a match gives a pick with better odds, and then the next opponent is a little stronger and has one more ability.

Each match is first to three goals, with a short timer and sudden death if time runs out tied. Players have physical collisions, brief protection after gaining possession, and swept ball contact so quick passes and shots do not skip through players. AI attackers offer width and depth, overlap, make near-post and far-post runs, cross to central runners, dribble into forward space, and use timed sprint bursts. Defenders keep compact cover, pressure the carrier, and shade passing lanes. Goalkeepers are solid: they react after a delay, judge where the shot is going, and dive once. Corners, pace, curl and quick passes beat them. They usually hold soft shots and push hard ones away. The wider goal frame scores as the ball crosses the line; celebrations pause the match before upgrade choices.

## Duels

Defenders close to the ball carrier fill the pressure bar above the carrier. When it is full, the nearest defender wins the ball. Physique makes the bar bigger, Dribble makes it fill slower, and the defender's Tackle makes it fill faster. The marked end of the bar is the tackle zone: a slide that connects there always wins the ball, and an earlier one leaves the slider on the ground for a second. Tackle also makes that zone bigger.

## Diagnostics

Every finished match adds a line to `diagnostics-VERSION.csv` in the folder the game was started from. To measure computer-against-computer matches without opening a window:

```powershell
cargo run --release -- --diagnose 100
```

This prints averages per match and adds one line per match to the same file. Match 1 always uses the same random numbers, and so on, so two versions of the game can be compared fairly. The numbers that decide where computer players go are in `Weights` in `src/ai.rs`, one set per team.

- `central_goals`, `central_shots`: taken in line with the penalty box rather than from out wide.
- `crosses`: passes from a wide attacking position to a teammate in front of goal.
- `throughs`: passes into space for a teammate to run onto. `curled_kicks` counts passes and shots.
- `intercepted`: passes that reached an opponent. `saves` are shots that were on target.
- `spacing_px`: average distance to the nearest teammate. Low means clumped.
- `crowded_pct`: share of the match with five or more outfield players near the ball.
- `corner_seconds`, `longest_hold`: show players getting stuck.

## Player stats

Outfield stats are Shot, Dribble, Pass, Tackle; Physique, Speed, Stamina; Vision, IQ, and Composure. The goalkeeper swaps those for Dive, Hands, Pass, Tackle; Height, Agility, Stamina; Vision, IQ, and Reaction.

## Upgrades

Cards have a quality. After a goal the odds are 60% quality 1, 30% quality 2 and 10% quality 3; after winning a match they are 25%, 50% and 25%.

- **Quality 1**: a stat boost.
- **Quality 2**: a trade between stats, or a small ability.
- **Quality 3**: an ability that changes how the player plays, usually with a drawback.
- **Quality 4**: the evolved form of a quality 3 ability. Complete the feat named on the card and it is always offered in that player's next hand until taken.
- **Quality 5**: reserved for secret upgrades. Not in the game yet.

The cards are listed in `src/upgrades.rs`; what the abilities do is in `src/abilities.rs`.

## Version numbers

The display label uses four numeric components: `five_a_side_roguelite_1.MAJOR.MINOR.BUGFIX`. The first component stays at `1`; the second marks major gameplay releases, the third marks smaller features, and the fourth marks bug fixes. Cargo's package version uses its required three-component SemVer form in `Cargo.toml`.

## Source layout

- `src/main.rs` holds shared game data and the application loop.
- `src/ai.rs` handles player movement, roles, defensive cover, dribbling and shooting decisions.
- `src/passing.rs` works out ball flight, interceptions and where to pass.
- `src/keeper.rs` moves goalkeepers and decides what happens when they touch the ball.
- `src/abilities.rs` holds the special abilities and their evolutions.
- `src/duel.rs` handles the pressure bar, bursts, knock-ons and slide tackles.
- `src/diagnostics.rs` collects match statistics.
- `src/controls.rs` handles mouse and keyboard input.
- `src/gameplay.rs` updates the match, ball, contacts, and goal celebrations.
- `src/render.rs` draws the pitch, players, HUD, effects, and upgrade screens.
- `src/upgrades.rs` defines the upgrade cards, their odds, and the next opponent of a run.
- `src/version.rs` holds the visible four-part game version.
