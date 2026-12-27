# First Kick

A five-a-side football roguelite. Raise players in your academy, take five of them through a league with grounds that fight back, and send the survivors home as coaches. Or skip all that and beat eight strange teams in a row for the Moth Cup.

![A goal, and the scorer landing in front of a city at night](docs/screenshots/goal.png)

## Download and play (Windows)

1. Download the latest `FirstKick-...-windows.zip` from [Releases](../../releases).
2. Unzip it anywhere.
3. Run `FirstKick.exe`. There is nothing to install.

Windows may warn about an unknown publisher because the game is not code-signed. Choose **More info**, then **Run anyway**.

## New in 2.0

Leagues, an academy, skill paths, abilities on a key, almost twice as many cards, and opponents that think. The [changelog](CHANGELOG.md) lists it all, and so does **What's new** in the main menu.

**Since 2.0:** kicks and tackles show how good they are. A weak kick bobbles over the grass, a hard shot burns, a fine pass leaves a blue ribbon, and a strong tackle hits with a red shock.

## What is in it

**Two ways to play**

- **The leagues.** Three of them, opened one after another. A season is nine matches on three grounds, and between them you choose where the bus goes: training, the kit man, the physio or the unexpected. One lost match can be played again. The next one sends you home.
- **The Moth Cup.** Eight matches, one defeat and it is over. No academy, no map, just football.

**The leagues**

- **Nine grounds**, each with a rule and an owner of its own. The ball flies off brick walls, slides across ice and floats on the Moon. A railway crosses one pitch, and the tide comes in on another.
- **An academy.** Players are born with their own stats and traits. Each plays one season, then retires or stays as a coach, and what they were good at lives on in the next ones.
- **19 things that can happen** on the road, from a dog on the pitch to worse.

**Players and cards**

- **Fourteen classes**, four of them for the goal. Anybody can play as anything, and it adds to some stats and takes from others. Six are open at the start.
- **183 upgrade cards** in five qualities. Many grow into better ones along a path, and some paths split. Each card puts something on the player who takes it, from red boots to a pet black hole.
- **22 abilities on F**, from a wall across the pitch to all arms at once in goal.
- **20 synergies** between cards that two teammates have.
- **69 things to do** in the album, which unlock classes and most of the better cards. One of them is a secret.

**On the pitch**

- **Sixteen travelling teams and nine that never leave home**, each with its own way to play: a parked bus, a counter-attacking gang of thieves, three butlers who feed one enormous ego, and more. They take you on, play one-twos and call each other's runs, and get cleverer as you go.
- **Shots with character**: low and hard, over the defenders, bent round the keeper or wobbling. A cone shows where each one can end up, and pressure makes it wider.
- **Headers**. A high ball leaves a trail, which turns yellow once it has dropped far enough to head.
- **Keepers who have left football behind**: tentacles that slap shots away, a portal on the goal line, shots frozen in mid-air. Or a Rush Keeper you can play as in midfield.
- **Five difficulties**, which change how well the other teams think.

**Around it**

- **Point at anything** to see what it does: a stat, a card and its whole path, a trait or a class. Pause to see every card of both teams.
- **Scenes for goals, wins and losses**, with twelve dances and over 200 things for your players to shout or sulk about.
- **Seeds**. A short code decides the road, opponents, names and cards. Type one in to play the same run as a friend.
- **Fifteen match balls**, from old leather to cheese, and over 1,500 names, some of them famous.
- **Real match stats** and a rating out of 10 for every player.

![A season: three grounds as postcards, the road between them, and the kit man](docs/screenshots/season.png)

![Four of the nine grounds: a rail yard with a train on it, ice, a fairground and the Moon](docs/screenshots/grounds.png)

![The academy, and what one of its players would be like as a winger](docs/screenshots/academy.png)

![Pointing at a card to see what it does and where its path goes](docs/screenshots/skill-paths.png)

![The team sheet](docs/screenshots/team-sheet.png)

![A team that won the County League, and the teapot that comes with it](docs/screenshots/league-won.png)

![The Moth Cup](docs/screenshots/moth-cup.png)

![A tentacle on its way to a shot](docs/screenshots/octopus.png)

![Lining up a shot, with the cone it can end up in](docs/screenshots/shoot.png)

![A high ball that has come down far enough to head](docs/screenshots/header.png)

![Fifteen balls to pick from](docs/screenshots/match-balls.png)

![Sending a teammate forward before the pass](docs/screenshots/send-a-teammate.png)

![Four of the scenes after scoring](docs/screenshots/goal-scenes.png)

![Four of the scenes after conceding](docs/screenshots/concede-scenes.png)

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
| **F** | Use an ability, if a card gave you one. The ring round the player shows when it is ready |
| **Z**, **X** | Change formation |
| **P** or **Esc** | Pause, and look at everybody's cards |
| **F3** | Team statistics |

In the settings, **E** can follow the mouse instead of the ball (**V** changes it during a match), and slides can go where the mouse points. The in-game **Help** screen explains the pressure bar, tackling, classes, ratings and the academy, and lists every card.

Everything is saved in `%APPDATA%\First Kick`: settings, your academy, what you unlocked, and a season or a Moth Cup run in progress after every step. A match you leave halfway starts again from kick-off.

## Build from source

Install [Rust](https://rustup.rs), then run `cargo run --release` in this folder. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for the rest.

## Credits

Made by [motthhmann](https://github.com/motthhmann).

Claude, by [Anthropic](https://www.anthropic.com), is a contributor. This project was made with its support, code and art included.

Tested by xxhystericalxx.

Written in Rust with [Macroquad](https://github.com/not-fl3/macroquad). Team looks, the wilder cards and the trophies modelled in [Sculta](https://github.com/wrong-nebula/sculta). Typeface: Barlow, under the SIL Open Font License. Sounds: public domain recordings from [Freesound](https://freesound.org) and [Kenney](https://kenney.nl), listed one by one in [SOUNDS.txt](assets/licences/SOUNDS.txt). Library licences are in [assets/licences](assets/licences).

Player names are picked at random for fun. The game has nothing to do with any real player or club.

## Licence

[MIT](LICENSE). Use it, change it and share it, as long as the licence stays with it.
