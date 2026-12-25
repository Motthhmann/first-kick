# First Kick

A five-a-side football roguelite. Pick a five, beat eight strange teams in a row, and lose once to start over.

![A goal, and the scorer's name card](docs/screenshots/goal.png)

## Download and play (Windows)

1. Download the latest `FirstKick-...-windows.zip` from [Releases](../../releases).
2. Unzip it anywhere.
3. Run `FirstKick.exe`. There is nothing to install.

Windows may warn about an unknown publisher because the game is not code-signed. Choose **More info**, then **Run anyway**.

## What is in it

- **Sixteen themed opponents**, each with its own system: a parked bus, a counter-attacking gang of thieves, three butlers who feed one enormous ego, and more. A run draws eight of them, the hardest near the end.
- **Ten archetypes**, from Poacher to Sweeper. Everyone carries the sign of theirs, opponents too.
- **74 upgrade cards**. Each one puts something on the player who takes it, from red boots to a pet black hole. Some abilities evolve.
- **Seeds**. A short code decides the opponents, names and cards. Type one in to play the same run as a friend.
- **Over 1,500 names** for your players, some of them famous.
- **Real match stats** and a rating out of 10 for every player, per match and over the whole run.

![Lining up a shot](docs/screenshots/shoot.png)

![Picking an upgrade card](docs/screenshots/upgrade-cards.png)

![Team sheet](docs/screenshots/team-sheet.png)

![Some of the things players can wear](docs/screenshots/wardrobe.png)

![The end of a run](docs/screenshots/run-summary.png)

## Controls

You control the player with the yellow ring. The faint arrow shows where your mouse points, and the bar at the bottom of the screen says what the mouse does right now.

| Input | Does |
|---|---|
| **WASD**, **Shift** | Move, sprint |
| **Left click** (hold, let go) | With the ball: shoot at the goal, or pass to where you point |
| **Space** while aiming | High pass over everyone |
| **Right click** | With the ball: skill move. Without it: hold and let go to slide |
| **Left click** a spot | A teammate has the ball: run there and ask for it |
| **E** | Switch to the player closest to the ball |
| **Z**, **X** | Change formation |
| **P** or **Esc** | Pause |
| **F3** | Team statistics |

In the settings, **E** can follow the mouse instead of the ball (**V** changes it during a match), and slides can go where the mouse points. The in-game **Help** screen explains the pressure bar, tackling, archetypes and ratings.

Settings and your line-up are saved in `%APPDATA%\First Kick`. A run in progress is not saved when you close the game.

## Build from source

Install [Rust](https://rustup.rs), then run `cargo run --release` in this folder. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for the rest.

## Credits

Made by [motthhmann](https://github.com/motthhmann).

Claude, by [Anthropic](https://www.anthropic.com), is a contributor. This project was made with its support, code and art included.

Written in Rust with [Macroquad](https://github.com/not-fl3/macroquad). Team looks modelled in [Sculta](https://github.com/wrong-nebula/sculta). Typeface: Barlow, under the SIL Open Font License. Sounds: public domain recordings from [Freesound](https://freesound.org) and [Kenney](https://kenney.nl), listed one by one in [SOUNDS.txt](assets/licences/SOUNDS.txt). Library licences are in [assets/licences](assets/licences).

Player names are picked at random for fun. The game has nothing to do with any real player or club.

## Licence

[MIT](LICENSE). Use it, change it and share it, as long as the licence stays with it.
