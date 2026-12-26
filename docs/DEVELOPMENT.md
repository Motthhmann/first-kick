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

## Aim

A kick leaves along one of seven lines inside a cone round the aim (`stray` in `src/play/passing.rs`), the middle ones most often. Half the cone is 1.25 degrees for every point of Shot short of 10, or 0.4 for every point of Pass. Pressure adds up to 9 degrees to a shot and 2 to a pass, less with Composure, which does nothing else. Shots and passes also home in more with the same stats. Computer players use the same cone.

The cone bends with a curled shot, which strays a fifth less and leaves a little slower. Knuckleballs keep the plain cone and add their own swerve.

## Shots

`shot_speed` in `src/play/passing.rs`: a full-power shot does 640 + 26 per point of Shot + 16 per point of Physique, plus whatever cards and archetypes add. Shots lose pace more slowly than passes.

A high shot (`Kick::rise`) is aimed at 0.8 of the crossbar. The cone works up and down as well, so a wild one hits the bar or goes over it. Whatever is above `OVER_HEADS` passes over players who do not jump. The height only counts while the ball is a shot with pace on it, or nobody could ever reach a blocked one.

A keeper beaten by pace, placement and distance (`beats` in `src/play/keeper.rs`) dives short. Height and Agility decide how high they jump.

## Headers

`src/play/headers.rs`. A high pass can be headed after `LOW_ENOUGH` of its flight. The nearest jumper wins it, and Physique adds reach. Computer players go up if the ball belongs to the other side, if they can score, or if somebody is close; otherwise they let it drop. The trail in `src/play/balls.rs` changes colour at the same moment.

## Match balls

`SKINS` in `src/play/balls.rs`. Each is a function from a point on a sphere to a color. A new entry shows up on the Match ball screen by itself.

## Keepers

With the ball in their hands inside the box a keeper cannot be tackled. A pass from a teammate is played with the feet: their pressure bar is short, and they clear the ball after about a second. Rovers, and anybody with Rush Keeper, also come out for loose balls.

A Rush Keeper joins the attack while a teammate has the ball, stays in the middle third, only passes, and can be selected like anybody else (`Game::playable`). With Total Football they shoot and arrive in the box. Both race home as soon as the ball is lost. Without that the card costs more matches than it wins.

Cards that have nothing to do with football are for keepers only so far. `src/play/gadgets.rs` has the rules and `Gear`, what each keeper has left of them. `src/play/gadget_art.rs` draws them.

## Difficulty

`Skill` in `src/play/ai.rs` holds two numbers from 0 to 1 per team: `attack` (decision speed, passing and shooting errors) and `defence` (reaction time, how early passes are read, how tightly players mark and press, tackling). `Skill::opponents` raises both over a run, and is the place to add difficulty settings. `line_up` in `src/run/teams.rs` raises the opponents' stats at the same time.

## Teams and runs

`TEAMS` in `src/run/teams.rs` holds the sixteen opponents. Each has five names, five archetypes, abilities (one more for every match played), a `threat` from 1 to 5 and a `system`: a function that changes the `Weights` its players think with, such as how many press, who gets fed, how far back they stand or how early they shoot. To add a team, add an entry and its three kit models (see `assets/kits`).

`draw_fixtures` picks eight teams for a run. The wanted threat rises from 1 to 5 over the matches, and each place in the list goes to a random team that has not been used, with teams close to the wanted threat much more likely. `SURPRISE` sets how strict that is.

## Seeds

`src/run/seed.rs`. A seed is a short text. `Seed::stream(purpose, number)` gives random numbers for one purpose, so using more of one never changes another. The fixtures, your players' names, the team's name and every hand of cards come from it. A team name typed by the player replaces the seed's in every run until it is cleared. The match itself does not: that is up to you.

## Archetypes, formations and items

An archetype sets a player's stats and which cards they are dealt most: about two in three cards match it. Every archetype has the same total, 45 points over ten stats, and a test checks it. The team sheet calls one Balanced, Specialist or All in depending on how uneven it is. Any archetype can play in any place.

Keepers have a list of their own, `KEEPERS`: Keeper, Wall, Acrobat and Rover, with 56 points over nine stats.

On the pitch there are ten: Striker, Poacher, Sniper, Playmaker, Winger, Trickster, Engine, Enforcer, Anchor and Sweeper. Each also has one small trait, and its own sign and colour that every player carries on the pitch (`draw_role_badge` in `src/play/render.rs`).

Formations are Balanced, Wide, High, Box and Deep.

`src/run/squad.rs` has one list for each: `ARCHETYPES`, `FORMATIONS` and `ITEMS`. A new line in a list shows up in the menus by itself; a new archetype also needs a `PlayerRole` in `src/main.rs` and a colour and a sign in `src/play/render.rs`. `ITEMS` is empty for now. The two item slots on the team sheet start working as soon as it has an entry.

## The Moth Cup

The last three of the eight matches are the quarter-final, the semi-final and the final (`Game::round`). Winning the final plays `champions` in `src/screens/endings.rs` and adds one to `cups` in the save file.

## Bubbles

`Ui::explain(area, || tip)` has a bubble pop up while the mouse is on an area. What it says comes from `src/screens/tips.rs`, which has one function each for stats, cards, abilities and archetypes.

## Scenes after goals and matches

`src/screens/celebration.rs` picks a scene, a dance, a line-up and what everyone says, all at random and avoiding recent ones. The scenes are plain functions in `goal_scenes.rs`, `concede_scenes.rs` and `endings.rs`, each file with a list. To add one, write a function that takes a `&Show` and add it to the list, with the second at which it lands (for the sound). `Show` holds the scorer, the teammates, the score and the time so far. `stage.rs` has the shared parts: dancers, mourners, speech bubbles, confetti, crowds, rain.

`open` in `celebration.rs` decides which scenes can come up. It allows all of them for now, and is the place to add unlocking.

Draw many small things as plain shapes, not through `placed`. Every use of `placed` is a draw call of its own and costs memory.

What players say is in `assets/shouts.txt`, one line each under a heading for the mood. `{name}` becomes the scorer's name. Lines can have at most 44 letters, and joyful ones are put in capitals by the game.

## Match stats and ratings

Every player's goals, assists, shots, passes, high passes, key passes, tackles, interceptions, headers, dribbles and saves are counted. The rating out of 10 starts at 6.0 and moves with those numbers; the weights are in `Record::rating` in `src/run/record.rs`.

## Diagnostics

Every match you finish adds a line to `diagnostics-VERSION.csv` beside the save file, in `%APPDATA%\First Kick`. To measure computer-against-computer matches without opening a window:

```powershell
cargo run --release -- --diagnose 100
```

The sixteen teams take turns at their first-match strength. This prints averages per match and adds one line per match to a file of the same name in the folder you ran it from. Match 1 always uses the same random numbers, and so on, so two versions of the game can be compared fairly. The numbers that decide where computer players go are in `Weights` in `src/play/ai.rs`, one set per team.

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

Every card also puts something on the player who takes it. Those are drawn in code in `src/play/cosmetics.rs` with the small drawing kit in `src/play/pen.rs`, one constant per card. A player has six places for them: head, face, body, back, arms and legs. The best card for a place shows unless another is chosen on the team sheet. What an ability evolves into uses the same place as the ability. Opponents wear what belongs to their abilities. The looks of the newer cards are pictures instead: models in `assets/gear`, put on with `Pen::wear`.

About two in three cards match the player's archetype. The cards are listed in `src/run/upgrades.rs`; what the abilities do is in `src/play/abilities.rs`.

## Sounds

`src/play/sound.rs`. The match and the menus queue a `Cue`, and `LIBRARY` says which recordings belong to it and how loud they are. Files are Ogg Vorbis, stereo at 44.1 kHz, in `assets/sounds`. Where each came from is in `assets/licences/SOUNDS.txt`.

## Source layout

- `src/main.rs`: shared game data and the start of the program.
- `src/play/`: the match itself. `ai` (movement and decisions), `passing`, `keeper`, `duel` (pressure bar and slides), `dribble` (skill moves), `abilities`, `gadgets` and `gadget_art` (what keepers get up to), `gameplay` (ball, contacts, goals), `headers`, `balls` (match balls and trails), `controls`, `render`, `cosmetics` and `pen` (what players wear), `sound`, `diagnostics`.
- `src/run/`: what lasts over a run. `squad` (archetypes, formations, items, your line-up), `teams` (the opponents), `seed`, `names`, `shouts`, `upgrades` (cards), `record` (stats and ratings), `settings` (options and save file).
- `src/screens/`: `app` (which screen is open), `menu`, `team_sheet`, `celebration`, `goal_scenes`, `concede_scenes`, `endings` and `stage` (the scenes after goals and matches), `results`, `tips` (what the bubbles say), `ui` (shared parts).
- `assets/fonts`, `assets/sprites`, `assets/sounds`, `assets/licences`, `assets/names.txt`, `assets/shouts.txt`: files built into the game.
- `assets/kits`: the [Sculta](https://github.com/wrong-nebula/sculta) models of the team looks. `bash assets/kits/make.sh` renders the sprite sheets again.
- `assets/gear`, `assets/cup`: the same for the keeper cards and the Moth Cup, each with a `make.sh`.
