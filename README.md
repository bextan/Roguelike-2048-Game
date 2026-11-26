# Roguelike 2048

2048 with a run around it. The sliding and merging are the same as always, but now you
climb floors, pick upgrades between them, and deal with stone tiles that get in your way.
Lose once and the run is over.

## How a run works

- Every floor has a goal tile and a move limit. Floor 1 wants a **128**, floor 2 wants **256**, then **512**, and so on.
- The board carries over from floor to floor.
- Clear a floor and you pick **1 of 3** random upgrades. Leftover moves give bonus points.
- Run out of moves, or get stuck with no moves left, and the run ends.
- Your best score is saved in `best_score.txt` and shown in the top right.

## Upgrades

| Upgrade      | What it does                                   |
|--------------|------------------------------------------------|
| Undo         | +1 undo on every floor                         |
| Bombs        | +2 bombs. A bomb destroys any tile you click   |
| Lucky Spawns | More 4s spawn, and sometimes an 8              |
| Extra Moves  | +15 moves on every floor                       |
| Wildcard     | A wild tile appears on every floor. It merges with any number |
| Bigger Board | Rare. The board grows from 4x4 to 5x5          |

## Stone tiles

From floor 2 on, a stone drops onto the board every 10 moves (every 7 from floor 4).
Stones can't move or merge and tiles slide up against them like a wall.
Merge next to a stone twice to break it.

## Controls

| Key            | Action                       |
|----------------|------------------------------|
| Arrows / WASD  | Slide                        |
| U or Z         | Undo                         |
| B              | Aim a bomb, then click a tile |
| Esc            | Stop aiming the bomb         |
| 1 / 2 / 3      | Pick an upgrade (or click it) |
| R              | New run after losing         |

## Running it

You need [Rust](https://rustup.rs).

```
cargo run --release
```

Tests for the sliding logic:

```
cargo test
```

## Code

- `src/board.rs` has the tiles and the board. `slide_line` slides one line to the left, and
  every direction reuses it, so new tile types only need handling in that one function.
- `src/game.rs` has the run: floors, moves, upgrades, undo and bombs. The `upgrades!` macro
  builds the `Upgrade` enum with its names and descriptions from one table.
- `src/save.rs` loads and saves the best score.
- `src/main.rs` has the window, drawing and input (using [macroquad](https://macroquad.rs)).
  Keys are turned into a direction with `Dir::try_from`.

## Ideas for later

- Ice tiles that are frozen for a few moves
- Decay tiles that halve if you don't merge them in time
- Boss floors
- Curses, like "left swipe disabled every 5th move"
- Gold from merges and a shop between floors
