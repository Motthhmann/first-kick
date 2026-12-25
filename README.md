# First Kick

A five-a-side soccer roguelite in Rust and Macroquad. The current version is `five_a_side_roguelite_1.8.0.0`.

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

## Menus

- **Main menu**: Play (or Continue run), New run, Settings, Help, Credits with the licences, Quit. A computer match plays behind it.
- **Team sheet**, before every match: drag players to swap places, choose a formation, look at stats, and see who is next. Archetypes can be changed until the first match of a run starts.
- **Pause** (`P` or `Esc`): the ratings and stats so far, Settings, Help, Main menu (the run is kept until the game closes) and End this run.
- **Full time**: both teams' stats and ratings and the player of the match. After the last match of a run, everyone's stats for the whole run.

Everything works with the mouse. Arrow keys or Tab move through buttons and Enter presses them.

Settings and the line-up are saved in `%APPDATA%\First Kick\save.txt`. Delete that file to start fresh. A run itself is not saved.

## Controls

You only ever control the player with the yellow ring. The bar at the bottom of the screen says what the mouse does right now.

**With the ball**

- **Left click, aim, let go.** Point at the goal to shoot; holding longer shoots harder. Point anywhere else to pass there: on a teammate it goes to their feet, and into space the teammate who gets there first runs onto it. The label and the ring show who that is before you let go. Let go on your own player to cancel.
- Passes home in on teammates and shots home in on goal, more so the higher the Pass or Shot stat.
- **Hold Space** while aiming for a **high pass**: a cross, or a long ball from the back. It flies over everyone, lands exactly at the marker, and is won by whoever is closest there. A better Pass stat makes it faster.
- Control moves to the receiver, who runs to the ball alone until you press a different movement key.
- **Right click** does a skill move toward the cursor: a burst when the way is clear, a roulette around one defender, or a zigzag past several. It costs stamina and lowers the pressure bar, and slides miss during a roulette or zigzag. **While sprinting** it knocks the ball ahead to race for instead.
- With a curl upgrade, **drag sideways while aiming** a shot to bend it.

**When a teammate has the ball**

- **Left click a spot** to run there and ask for the ball. They pass along the ground or over the top, within about a second, and your player runs to it. Hold a movement key while clicking to get it in your stride instead.
- **E** or a click on them takes over the player with the ball. **Right click** sends your player to the cursor.

**Without the ball**

- **Hold right click, then let go** to slide. A longer hold slides further and pushes the pressure bar up more.
- **E** switches player, **V** changes whether that means nearest the ball or the cursor.

**Always**: **WASD** moves, **Shift** sprints, **Z/X** change formation, **P** or **Esc** pauses, **F3** shows statistics. Hover over any player to see their abilities, opponents included.

After your own goal, pick a player and then an upgrade card. Conceding gives no card.

## A run

A run is six matches and ends with the first defeat. Upgrades carry over. Winning a match gives a pick with better odds.

The pub side always comes first and the champions last; the other four teams come in any order. Every match the opponent is a little stronger and smarter and brings one more of its abilities.

| Team | Look | Plays |
|---|---|---|
| The Dog & Duck | Flat caps | Slow, strong, deep |
| Fringe Benefits | Emo | Dribbles, leaves decoys, easy to outmuscle |
| Swole United | Jocks with arms to show | Wins duels, poor passing |
| Net Profit | Accountants | Quick passing that bends round you |
| Studio Five-a-Side | Disco | Never stops running, keeper joins in |
| Crown Court | Champions | Good at everything |

Each match is first to three goals, with a three-minute clock and sudden death if time runs out tied. Both can be changed in Settings. Players have physical collisions, brief protection after gaining possession, and swept ball contact so quick passes and shots do not skip through players. AI attackers offer width and depth, overlap, make near-post and far-post runs, cross to central runners, dribble into forward space, and use timed sprint bursts. Defenders keep compact cover, pressure the carrier, and shade passing lanes. Goalkeepers are solid: they react after a delay, judge where the shot is going, and dive once. Corners, pace, curl and quick passes beat them. They usually hold soft shots and push hard ones away. While a keeper holds the ball in their box, opponents have to leave it and drop back, teammates make runs, and the pass cannot be cut out before it leaves the box. The wider goal frame scores as the ball crosses the line; celebrations pause the match before upgrade choices.

## Duels

Defenders close to the ball carrier fill the pressure bar above the carrier. When it is full, the nearest defender wins the ball. Physique makes the bar bigger, Dribble makes it fill slower, and the defender's Tackle makes it fill faster. The marked end of the bar is the tackle zone. A slide that reaches the carrier pushes the bar up, by more the longer it was charged, and wins the ball if that takes the bar into the zone. If it falls short the pressure stays on. A slide that reaches nobody leaves the slider down for a moment. Tackle makes both the push and the zone bigger.

## Difficulty

`Skill` in `src/ai.rs` holds two numbers from 0 to 1 per team: `attack` (decision speed, passing and shooting errors) and `defence` (reaction time, how early passes are read, how tightly players mark and press, tackling). `Skill::opponents` raises both over a run, and is the place to add difficulty settings.

## Archetypes, formations and items

An archetype sets a player's stats and which cards they are dealt most: about two in three cards match it. Any archetype can play in any place.

- **Striker**: Shot and Composure
- **Playmaker**: Pass and Vision
- **Winger**: Speed, Dribble and Stamina
- **Anchor**: Tackle and Physique

Formations are Balanced, Wide, High, Box and Deep.

`src/squad.rs` has one list for each: `ARCHETYPES`, `FORMATIONS` and `ITEMS`. A new line in a list shows up in the menus by itself; a new archetype also needs a `PlayerRole` in `src/main.rs` and a colour in `src/render.rs`. `ITEMS` is empty for now. The two item slots on the team sheet start working as soon as it has an entry.

## Match stats and ratings

Every player's goals, assists, shots, passes, high passes, key passes, tackles, interceptions, dribbles and saves are counted. The rating out of 10 starts at 6.0 and moves with those numbers; the weights are in `Record::rating` in `src/record.rs`.

## Diagnostics

Every finished match adds a line to `diagnostics-VERSION.csv` in the folder the game was started from. To measure computer-against-computer matches without opening a window:

```powershell
cargo run --release -- --diagnose 100
```

The six teams take turns at their first-match strength. This prints averages per match and adds one line per match to the same file. Match 1 always uses the same random numbers, and so on, so two versions of the game can be compared fairly. The numbers that decide where computer players go are in `Weights` in `src/ai.rs`, one set per team.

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

About two in three cards match the player's archetype. The cards are listed in `src/upgrades.rs`; what the abilities do is in `src/abilities.rs`.

## Version numbers

The display label uses four numeric components: `five_a_side_roguelite_1.MAJOR.MINOR.BUGFIX`. The first component stays at `1`; the second marks major gameplay releases, the third marks smaller features, and the fourth marks bug fixes. Cargo's package version uses its required three-component SemVer form in `Cargo.toml`.

## Source layout

- `src/main.rs` holds shared game data.
- `src/app.rs` runs the main loop and decides which screen is open.
- `src/ui.rs` holds colours, text, buttons and other parts the screens share.
- `src/menu.rs` draws the main menu, settings, help, credits and the pause menu.
- `src/team_sheet.rs` draws the screen before a match.
- `src/results.rs` draws goals, upgrade picks, full time and the run summary.
- `src/squad.rs` lists archetypes, formations and items, and holds your line-up.
- `src/teams.rs` holds the six opponents.
- `src/record.rs` counts what players do and rates it.
- `src/settings.rs` holds the options and the save file.
- `src/ai.rs` handles player movement, roles, defensive cover, dribbling and shooting decisions.
- `src/passing.rs` works out ball flight, interceptions and where to pass.
- `src/keeper.rs` moves goalkeepers and decides what happens when they touch the ball.
- `src/abilities.rs` holds the special abilities and their evolutions.
- `src/duel.rs` handles the pressure bar and slide tackles.
- `src/dribble.rs` handles skill moves and knock-ons.
- `src/diagnostics.rs` collects match statistics.
- `src/controls.rs` handles mouse and keyboard input.
- `src/gameplay.rs` updates the match, ball, contacts, and goal celebrations.
- `src/render.rs` draws the pitch, players, HUD and effects.
- `src/upgrades.rs` defines the upgrade cards and their odds, and moves a run on to the next match.
- `assets/` holds the Barlow font (SIL Open Font License, `OFL.txt`), the licences of the libraries (`LIBRARIES.txt`) and the team looks.
- `assets/kits/` holds the [Sculta](https://github.com/wrong-nebula/sculta) models of the team looks. After changing one, `bash assets/kits/make.sh` renders the sprite sheets again.
- `src/version.rs` holds the visible four-part game version.
