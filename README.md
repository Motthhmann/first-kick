# First Kick

A five-a-side football roguelite. Pick a five, beat six teams in a row, and lose once to start over.

![Lining up a shot](docs/screenshots/shoot.png)

## Download and play (Windows)

1. Download the latest `FirstKick-...-windows.zip` from [Releases](../../releases).
2. Unzip it anywhere.
3. Run `FirstKick.exe`. There is nothing to install.

Windows may warn about an unknown publisher because the game is not code-signed. Choose **More info**, then **Run anyway**.

## What is in it

- **Six themed opponents**, from a pub side in flat caps to emos, jocks, accountants, a disco team and the champions.
- **Four archetypes** (Striker, Playmaker, Winger, Anchor) and five formations.
- **Upgrade cards** after your goals and wins, leaning toward each player's archetype. Some abilities evolve.
- **Real match stats** and a rating out of 10 for every player, per match and over the whole run.

![A ball threaded in behind](docs/screenshots/through-pass.png)

![Picking an upgrade card](docs/screenshots/upgrade-cards.png)

![Team sheet](docs/screenshots/team-sheet.png)

![Full time](docs/screenshots/full-time.png)

## Controls

You control the player with the yellow ring. The bar at the bottom of the screen says what the mouse does right now.

| Input | Does |
|---|---|
| **WASD**, **Shift** | Move, sprint |
| **Left click** (hold, let go) | With the ball: shoot at the goal, or pass to where you point |
| **Space** while aiming | High pass over everyone |
| **Right click** | With the ball: skill move. Without it: hold and let go to slide |
| **Left click** a spot | A teammate has the ball: run there and ask for it |
| **E**, **V** | Switch player, change who E picks |
| **Z**, **X** | Change formation |
| **P** or **Esc** | Pause |
| **F3** | Team statistics |

The in-game **Help** screen explains the pressure bar, tackling and ratings.

Settings and your line-up are saved in `%APPDATA%\First Kick`. A run in progress is not saved when you close the game.

## Build from source

Install [Rust](https://rustup.rs), then run `cargo run --release` in this folder. See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for the rest.

## Credits

Made by [motthhmann](https://github.com/motthhmann). Written in Rust with [Macroquad](https://github.com/not-fl3/macroquad). Team looks modelled in [Sculta](https://github.com/wrong-nebula/sculta). Typeface: Barlow, under the SIL Open Font License. Library licences are in [assets/licences](assets/licences).
