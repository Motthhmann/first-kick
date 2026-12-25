# Development notes

How First Kick works inside, for anyone changing it.

## Build, test and package

```powershell
cargo run            # play a debug build
cargo test           # run the tests
tools\package.ps1    # make dist\FirstKick and the release zip
```

## Version numbers

The label is `MAJOR.MINOR.PATCH.BUILD`, starting at `1.0.0.0` for the first public release. `src/version.rs` holds it and `Cargo.toml` holds the first three parts. Builds made before the release count as 0.x.

## Duels

Defenders close to the ball carrier fill the pressure bar above the carrier. When it is full, the nearest defender wins the ball. Physique makes the bar bigger, Dribble makes it fill slower, and the defender's Tackle makes it fill faster. The marked end of the bar is the tackle zone. A slide that reaches the carrier pushes the bar up, by more the longer it was charged, and wins the ball if that takes the bar into the zone. If it falls short the pressure stays on. A slide that reaches nobody leaves the slider down for a moment. Tackle makes both the push and the zone bigger.

## Difficulty

`Skill` in `src/play/ai.rs` holds two numbers from 0 to 1 per team: `attack` (decision speed, passing and shooting errors) and `defence` (reaction time, how early passes are read, how tightly players mark and press, tackling). `Skill::opponents` raises both over a run, and is the place to add difficulty settings.

## Archetypes, formations and items

An archetype sets a player's stats and which cards they are dealt most: about two in three cards match it. Any archetype can play in any place.

- **Striker**: Shot and Composure
- **Playmaker**: Pass and Vision
- **Winger**: Speed, Dribble and Stamina
- **Anchor**: Tackle and Physique

Formations are Balanced, Wide, High, Box and Deep.

`src/run/squad.rs` has one list for each: `ARCHETYPES`, `FORMATIONS` and `ITEMS`. A new line in a list shows up in the menus by itself; a new archetype also needs a `PlayerRole` in `src/main.rs` and a colour in `src/play/render.rs`. `ITEMS` is empty for now. The two item slots on the team sheet start working as soon as it has an entry.

## Match stats and ratings

Every player's goals, assists, shots, passes, high passes, key passes, tackles, interceptions, dribbles and saves are counted. The rating out of 10 starts at 6.0 and moves with those numbers; the weights are in `Record::rating` in `src/run/record.rs`.

## Diagnostics

Every match you finish adds a line to `diagnostics-VERSION.csv` beside the save file, in `%APPDATA%\First Kick`. To measure computer-against-computer matches without opening a window:

```powershell
cargo run --release -- --diagnose 100
```

The six teams take turns at their first-match strength. This prints averages per match and adds one line per match to a file of the same name in the folder you ran it from. Match 1 always uses the same random numbers, and so on, so two versions of the game can be compared fairly. The numbers that decide where computer players go are in `Weights` in `src/play/ai.rs`, one set per team.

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

About two in three cards match the player's archetype. The cards are listed in `src/run/upgrades.rs`; what the abilities do is in `src/play/abilities.rs`.

## Source layout

- `src/main.rs`: shared game data and the start of the program.
- `src/play/`: the match itself. `ai` (movement and decisions), `passing`, `keeper`, `duel` (pressure bar and slides), `dribble` (skill moves), `abilities`, `gameplay` (ball, contacts, goals), `controls`, `render`, `diagnostics`.
- `src/run/`: what lasts over a run. `squad` (archetypes, formations, items, your line-up), `teams` (the six opponents), `upgrades` (cards), `record` (stats and ratings), `settings` (options and save file).
- `src/screens/`: `app` (which screen is open), `menu`, `team_sheet`, `results`, `ui` (shared parts).
- `assets/fonts`, `assets/sprites`, `assets/licences`: files built into the game.
- `assets/kits`: the [Sculta](https://github.com/wrong-nebula/sculta) models of the team looks. `bash assets/kits/make.sh` renders the sprite sheets again.
