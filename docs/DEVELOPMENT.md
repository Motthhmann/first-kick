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

## How computer players think

`src/play/mind.rs` keeps two things apart.

`Skill` is how good a team is at thinking: five numbers from 0 to 1 for attack, defence, dribbling, teamwork and cunning. Every reaction time and every mistake follows from them. `Skill::opponents` sets them from how late in a run it is and from the difficulty in the settings (`DIFFICULTIES`). The other teams' stats rise over a run too, in `line_up` in `src/run/teams.rs`, but not with the difficulty.

`Mind` is what one player likes to do: dribble, pass, shoot, cross, play one-twos, tell others where to run, run in behind, look for the best finisher, lunge in. It adds up from the class (`natural`), the traits they were born with, their cards and their team.

`ai.rs` moves everybody and makes the decisions with those two. `Weights` holds the numbers that decide where people go, one set per team. `call_the_runs`, `give_and_go` and `takes_them_on` in `mind.rs` are the parts to look at first for runs, one-twos and dribbling.

## Rules

Most cards, all traits, synergies and part of the abilities are data: a list of `Rule`s in `src/play/rules.rs`. A rule says when it counts (`When`), for whom (`To`) and what it gives (`Gain`). `update` adds up every rule that counts right now, for everybody, every frame. `Ledger` remembers what just happened to each player, for rules like "three seconds after a tackle". A new card that only needs numbers is one entry in `src/run/cards.rs` and no code.

## Teams and runs

`TEAMS` in `src/run/teams.rs` holds the sixteen teams that travel. Each has five names, classes and traits, cards (one more for every match played), a `threat` from 1 to 5 and a `system`: a function that changes the `Weights` its players think with. To add a team, add an entry and its three kit models (see `assets/kits`). The nine teams that own a ground are in `src/run/bosses.rs`, and what they wear is drawn in `src/play/costumes.rs`.

`draw_fixtures` picks eight teams for a Moth Cup. The wanted threat rises from 1 to 5 over the matches, and each place in the list goes to a random team that has not been used, with teams close to the wanted threat much more likely. `SURPRISE` sets how strict that is.

## Leagues and seasons

`LEAGUES` in `src/run/worlds.rs` holds the three leagues with their trophy and how hard their first and last opponents are, on a scale where the Moth Cup goes from 0 to 1. `WORLDS` holds the grounds: colours, how much the ball slows down, how well feet grip, how much speed the boards give back and how long a high ball hangs. What moves on a ground is in `src/play/grounds.rs`, and how it looks in `src/play/pitches.rs`.

A season (`src/run/season.rs`) is three grounds of five steps: match, stop, match, stop, owner. Every step but the last offers a choice. The route comes from the seed. What can happen at a stop is in `src/run/events.rs`.

## The academy

`src/run/academy.rs`. A `Person` (`src/run/traits.rs`) has fifteen birth stats and one to three traits. Putting them in a class adds that class's stats minus the average, so a poor fit costs something but never makes a player useless. After their season they retire for coins or coach for three more. A youngster raised by coaches gets some of their traits and leans toward what they were good at, up to a limit (`MOST_POINTS`).

## Unlocks

`TASKS` in `src/run/unlocks.rs` lists what has to be done and what it opens. `deeds` turns a finished match into counters with names like `goals`, `goals:Striker` or `beat:Cloud Nine`, and `Career` (`src/run/career.rs`) keeps them. The Moth Cup and the leagues count alike.

## Seeds

`src/run/seed.rs`. A seed is a short text. `Seed::stream(purpose, number)` gives random numbers for one purpose, so using more of one never changes another. The fixtures, your players' names, the team's name and every hand of cards come from it. A team name typed by the player replaces the seed's in every run until it is cleared. The match itself does not: that is up to you.

## Classes, formations and items

The code calls classes archetypes. One sets a player's stats and which cards they are dealt most. Every outfield one has the same total, 45 points over ten stats, and a test checks it. Keepers have a list of their own, `KEEPERS`, with 56 points over nine stats.

On the pitch there are ten: Striker, Poacher, Sniper, Playmaker, Winger, Trickster, Engine, Enforcer, Anchor and Sweeper. The keepers are Keeper, Wall, Acrobat and Rover. Each also has one small trait, and its own sign and colour that every player carries on the pitch (`draw_role_badge` in `src/play/render.rs`).

Formations are Balanced, Wide, High, Box and Deep.

`src/run/squad.rs` has one list for each: `ARCHETYPES`, `FORMATIONS` and `ITEMS`. A new line in a list shows up in the menus by itself; a new archetype also needs a `PlayerRole` in `src/main.rs` and a colour and a sign in `src/play/render.rs`. `ITEMS` is empty for now. The two item slots on the team sheet start working as soon as it has an entry.

## The Moth Cup

The last three of the eight matches are the quarter-final, the semi-final and the final (`Game::round`). Winning the final plays `champions` in `src/screens/endings.rs` and adds one to `cups` in the save file.

## Bubbles

`Ui::explain(area, || tip)` has a bubble pop up while the mouse is on an area. What it says comes from `src/screens/tips.rs`, which has one function each for stats, cards, abilities, traits and classes.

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

`CARDS` in `src/run/cards.rs` holds all cards. `src/run/upgrades.rs` decides which count and which are dealt.

- **Quality 1** is training. It needs no slot and always counts.
- **Quality 2 and 3** start or continue a path.
- **Quality 4** needs the quality 3 before it, and **quality 5** the quality 4.

`after` puts a card on a path and `grown_from` makes it impossible to skip the step before. A path takes one slot, however far along it is. There are four passive slots and one for an active ability. Whatever does not fit rests, and can be swapped on the team sheet.

The odds for a card are 56% quality 1, 35% quality 2 and 9% quality 3 after a goal, 24%, 52% and 24% after a win, and 55% quality 2 and 45% quality 3 after a derby or an owner. Before that, each next step of a path the player is on gets a roll of its own: 34, 38, 30 and 22% for qualities 2 to 5, plus 9 for every deal in a row without one, times 1.3 after a win and 1.6 after a derby or an owner, never above 88 (`step_chance`). One of the three cards is always something else.

A card with `only` is for certain classes. About a third of the cards dealt are of that kind.

What the older abilities do is in `src/play/abilities.rs`. Active ones, on F, are in `src/play/powers.rs`, with how long they last and how long they need to recover. `src/run/synergies.rs` has the pairs that two teammates can make.

Every card also puts something on the player who takes it. Those are drawn in code in `src/play/cosmetics.rs` and `src/play/wardrobe.rs` with the small drawing kit in `src/play/pen.rs`. A player has six places for them: head, face, body, back, arms and legs. The best card for a place shows unless another is chosen on the team sheet. Some looks are pictures instead: models in `assets/gear`, put on with `Pen::wear`.

## Test tools

The settings have a page for them, and a password. After that they are in the main menu, and F10 opens them anywhere. `PAGES` in `src/screens/debug.rs` lists the pages. Anything new in the game should get a switch there: cards, traits and grounds come from their tables by themselves.

Players, Match and Thinking change a test match, which is a `Game` of its own with `test` set. `Lab` keeps the real run aside until you leave, and nothing in a test match is saved or counted. "Your real run" switches those pages to the run you are playing. Season, Academy and Unlocks always change the real one.

## How kicks and tackles look

`src/play/strikes.rs`. Every kick and tackle gets a `force` from 0 to 1, worked out from the stats and cards of whoever does it, and a little from the charge. It only changes what is drawn. Balls that already have a look of their own, like the ones from dragon cards, keep it.

## Sounds

`src/play/sound.rs`. The match and the menus queue a `Cue`, and `LIBRARY` says which recordings belong to it and how loud they are. Files are Ogg Vorbis, stereo at 44.1 kHz, in `assets/sounds`. Where each came from is in `assets/licences/SOUNDS.txt`.

## Source layout

- `src/main.rs`: shared game data and the start of the program. `src/luck.rs` has the random numbers of a match: use its `gen_range`, so tests stay repeatable.
- `src/play/`: the match itself. `ai` (movement and decisions), `mind` (how clever and what they like), `passing`, `keeper`, `duel` (pressure bar and slides), `dribble` (skill moves), `rules` (cards and traits as data), `abilities`, `powers` (the F key), `dragons`, `gadgets` and `gadget_art` (what keepers get up to, and pictures to wear), `effects`, `grounds` and `pitches`, `gameplay` (ball, contacts, goals), `headers`, `balls` (match balls and trails), `controls`, `render`, `cosmetics`, `wardrobe`, `costumes` and `pen` (what players wear), `sound`, `diagnostics`.
- `src/run/`: what lasts longer than a match. `squad` (classes, formations, items, your line-up), `teams` and `bosses` (the opponents), `worlds` (leagues and grounds), `season`, `cup` (the save of a cup run), `events`, `academy`, `traits`, `career` (its save file), `unlocks`, `cards`, `upgrades`, `synergies`, `seed`, `names`, `shouts`, `record` (stats and ratings), `settings` (options and their save file).
- `src/screens/`: `app` (which screen is open), `home`, `menu` (settings and credits), `help`, `campaign`, `route`, `postcard`, `club` (the academy), `album`, `team_sheet`, `paths` (the skill paths), `pause`, `results`, `debug`, `debug_match` and `debug_career` (the test tools), `celebration`, `goal_scenes`, `concede_scenes`, `endings` and `stage` (the scenes after goals and matches), `tips` (what the bubbles say), `ui` (shared parts).
- `assets/fonts`, `assets/sprites`, `assets/sounds`, `assets/licences`, `assets/names.txt`, `assets/shouts.txt`: files built into the game.
- `assets/kits`: the [Sculta](https://github.com/wrong-nebula/sculta) models of the team looks. `bash assets/kits/make.sh` renders the sprite sheets again.
- `assets/gear`, `assets/cup`: the same for what cards put on players and for the trophies, each with a `make.sh`.
