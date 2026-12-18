# Caro 20x20 — Rust + Bevy

A 20x20 Caro (Gomoku) game built with Rust and Bevy.

## Run & Test
```sh
cargo test   # Run unit tests for the board and AI bot
cargo run    # Launch the game (initial Bevy compilation takes a few minutes)
```

## Features
- **Main Menu**: Choose `2 Players` (local) or `vs Bot`; against the Bot, select difficulty (`Easy / Medium / Hard`) and side (`X (First) / O (Second)`). Includes a `How to Play` modal and an `Exit` button.
- **In-Game**:
  - HUD displays the match setup, active turn (including Bot thinking status), move count, and last move coordinates.
  - **Undo (`U` / `Ctrl+Z`)** automatically enables or disables based on move history and remaining undos: each player gets **3 undos** in 2-player mode, while in Bot mode the human player gets **3 undos** (undoing steps back to the player's turn).
  - **Restart (`R`)** starts a new match with the current settings; **Menu (`Esc`)** returns to the main menu.
  - 20x20 board with column labels `A–T` and row labels `1–20`; highlights the hovered cell (with a translucent preview piece), last move cell, and winning line upon completion.
  - **Realistic placement sound**: every placed piece (human or Bot) plays a procedurally synthesized stone-on-wood "clack" with subtle pitch/volume variation per move; X and O use darker/brighter variants.
- **Rules**: Five in a row horizontally, vertically, or diagonally wins.
- **AI Bot**: Three difficulty levels (1 / 2 / 4 ply lookahead) with immediate win/block detection, move ordering, and alpha-beta pruning, backed by a neighbor counter for fast candidate move generation. Before each move, the Bot pauses for a short randomized thinking delay (scaled by difficulty) so its turns feel natural.

## Controls
- **Left Click**: Place an X/O piece on an empty cell.
- **`R`**: Restart the match with the current configuration.
- **`U` / `Ctrl+Z`**: Undo a move (during play or right after a match ends, up to 3 times per configuration).
- **`Esc`**: Return to the main menu (or close the How to Play dialog when open).

## Project Structure
```text
src/
├── main.rs               # Window setup and Bevy plugin registration
├── core/                 # Pure Rust game logic (no Bevy dependency; easy to test & extend)
│   ├── types.rs          # BOARD_SIZE (20), WIN_LENGTH (5), Player, GameMode, Difficulty, GameConfig, WinLine, coord_label
│   ├── board.rs          # Board state, place/undo moves, 4-direction win check, neighbor-count candidate generation
│   └── bot.rs            # Difficulty-scaled AI bot (immediate win/block + alpha-beta search + heuristics)
└── game/                 # Bevy ECS layer organized into standalone plugins
    ├── mod.rs            # AppState (Menu / Playing / GameOver), ActiveGame, move history, Messages, GameUpdateSet
    ├── board_view.rs     # 20x20 grid, A–T / 1–20 coordinates, X/O pieces, hover/ghost preview, last move, win line
    ├── input.rs          # Pointer-to-cell mapping and shortcuts (R / U / Ctrl+Z / Esc)
    ├── bot_system.rs     # Drives bot turns by difficulty with a natural delay
    ├── audio.rs          # Procedural stone-on-wood placement sound synthesis and playback
    └── ui.rs             # Mode/difficulty/side menu, How to Play modal, HUD, and game-over banner
```
