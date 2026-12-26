# First Kick

A five-a-side football roguelite. Pick a five, beat eight strange teams in a row and lift the Moth Cup. Lose once and you start over.

![A goal, and the scorer landing in front of a city at night](docs/screenshots/goal.png)

## Download and play (Windows)

1. Download the latest `FirstKick-...-windows.zip` from [Releases](../../releases).
2. Unzip it anywhere.
3. Run `FirstKick.exe`. There is nothing to install.

Windows may warn about an unknown publisher because the game is not code-signed. Choose **More info**, then **Run anyway**.

## New in 1.4

High shots, headers, 15 match balls, 8 shooting cards and long shots that can go in. The download also has everything from 1.2 and 1.3, which were never released on their own: the scenes after goals, the Moth Cup, new keepers and more. The [changelog](CHANGELOG.md) lists it version by version.

## What is in it

- **Sixteen themed opponents**, each with its own system: a parked bus, a counter-attacking gang of thieves, three butlers who feed one enormous ego, and more. A run draws eight of them, the hardest near the end, with a quarter-final, a semi-final and a final.
- **The Moth Cup** for whoever beats all eight, with a ceremony of its own. The menu keeps count.
- **Ten archetypes**, from Poacher to Sweeper. Each has the same 45 points to start with. Some spread them out, others put nearly everything into two stats. Keepers have four of their own.
- **94 upgrade cards**. Each one puts something on the player who takes it, from red boots to a pet black hole. Some abilities evolve.
- **Shots with character**: low and hard, over the defenders, bent round the keeper or wobbling. A cone shows where each one can end up, and pressure makes it wider.
- **Headers**. A high ball leaves a trail, which turns yellow once it has dropped far enough to head.
- **Keepers who have left football behind**: tentacles that slap shots away, a portal on the goal line, shots frozen in mid-air, a cardboard twin. Or a Rush Keeper you can play as in midfield.
- **Fifteen match balls**, from old leather to cheese.
- **Point at anything** to see what it does: a stat, an ability, a card or an archetype.
- **Scenes for goals, wins and losses**. Ten for scoring, ten for conceding and more at full time, with twelve dances and over 200 things for your players to shout or sulk about.
- **Your team, your name**. Type one, or take what the seed comes up with. It is on the scoreboard, the team bus and the cup.
- **Seeds**. A short code decides the opponents, names and cards. Type one in to play the same run as a friend.
- **Over 1,500 names** for your players, some of them famous.
- **Real match stats** and a rating out of 10 for every player, per match and over the whole run.

![The Moth Cup](docs/screenshots/moth-cup.png)

![Pointing at an ability to see what it does](docs/screenshots/bubbles.png)

![A tentacle on its way to a shot](docs/screenshots/octopus.png)

![Lining up a shot, with the cone it can end up in](docs/screenshots/shoot.png)

![A high ball that has come down far enough to head](docs/screenshots/header.png)

![Fifteen balls to pick from](docs/screenshots/match-balls.png)

![Sending a teammate forward before the pass](docs/screenshots/send-a-teammate.png)

![Four of the scenes after scoring](docs/screenshots/goal-scenes.png)

![Four of the scenes after conceding](docs/screenshots/concede-scenes.png)

![Picking an upgrade card](docs/screenshots/upgrade-cards.png)

![Team sheet](docs/screenshots/team-sheet.png)

![Some of the things players can wear](docs/screenshots/wardrobe.png)

![The end of a run](docs/screenshots/run-summary.png)

## Controls

You control the player with the yellow ring. The thick ring around a player is their stamina. The faint arrow shows where your mouse points, and the bar at the bottom of the screen says what the mouse does right now.

| Input | Does |
|---|---|
| **WASD**, **Shift** | Move, sprint |
| **Left click** (hold, let go) | With the ball: shoot at the goal, or pass to where you point |
| **Space** while aiming | Kick it high: a pass over everyone, or a shot over the defenders |
| **Left click** (hold) under a high ball | Head it to where you point |
| **Right click** | With the ball: skill move. Without it: hold and let go to slide |
| **Left click** a spot | A teammate has the ball: run there and ask for it |
| **Left click** your keeper | Pass back. They clear it by themselves, but can be tackled |
| **Q** or **middle click** a spot | Send a teammate running there, before you pass |
| **E** | Switch to the player closest to the ball |
| **Z**, **X** | Change formation |
| **P** or **Esc** | Pause |
| **F3** | Team statistics |

In the settings, **E** can follow the mouse instead of the ball (**V** changes it during a match), and slides can go where the mouse points. The in-game **Help** screen explains the pressure bar, tackling, archetypes and ratings, and lists every card.

Settings and your line-up are saved in `%APPDATA%\First Kick`. A run in progress is not saved when you close the game.

## Build from source

Install [Rust](https://rustup.rs), then run `cargo run --release` in this folder. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for the rest.

## Credits

Made by [motthhmann](https://github.com/motthhmann).

Claude, by [Anthropic](https://www.anthropic.com), is a contributor. This project was made with its support, code and art included.

Written in Rust with [Macroquad](https://github.com/not-fl3/macroquad). Team looks, keeper gear and the cup modelled in [Sculta](https://github.com/wrong-nebula/sculta). Typeface: Barlow, under the SIL Open Font License. Sounds: public domain recordings from [Freesound](https://freesound.org) and [Kenney](https://kenney.nl), listed one by one in [SOUNDS.txt](assets/licences/SOUNDS.txt). Library licences are in [assets/licences](assets/licences).

Player names are picked at random for fun. The game has nothing to do with any real player or club.

## Licence

[MIT](LICENSE). Use it, change it and share it, as long as the licence stays with it.
