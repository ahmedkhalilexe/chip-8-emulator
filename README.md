# CHIP-8 Emulator

A lightweight [CHIP-8](https://en.wikipedia.org/wiki/CHIP-8) emulator written in Rust using [`minifb`](https://crates.io/crates/minifb) for rendering and input.

## Screenshots

| IBM Logo | Tetris |
| :---: | :---: |
| ![IBM Logo](screenshots/ibm_logo.png) | ![Tetris](screenshots/tetris.png) |

## Features

- **Standard CHIP-8 Instruction Set**: Implements the core CHIP-8 opcodes (`00E0`–`FX65`), including subroutines, timers, BCD conversion, sprite drawing with collision detection, and blocking/non-blocking key input.
- **64×32 Display**: Rendered at 16× scale (`1024×512` window) at 60 Hz.
- **Configurable Speed**: Defaults to 700 instructions per second, overridable via a CLI argument.
- **Bundled ROMs**: Includes classic public-domain/homebrew ROMs in [`ROMs/`](ROMs/).

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)

### Build & Run

```bash
git clone https://github.com/ahmedkhalilexe/chip-8-emulator.git
cd chip-8-emulator
cargo run --release -- ROMs/Tetris.ch8
```

You can optionally pass the target instructions per second as a second argument (default: `700`):

```bash
cargo run --release -- ROMs/Invaders.ch8 700
```

### Run Tests

```bash
cargo test
```

## Controls

The 16-key hexadecimal CHIP-8 keypad is mapped to the left side of a QWERTY keyboard:

| CHIP-8 Keypad | Keyboard |
| :---: | :---: |
| `1` `2` `3` `C` | `1` `2` `3` `4` |
| `4` `5` `6` `D` | `Q` `W` `E` `R` |
| `7` `8` `9` `E` | `A` `S` `D` `F` |
| `A` `0` `B` `F` | `Z` `X` `C` `V` |

Press `Esc` to exit.

## Included ROMs

- [`ROMs/Connect4.ch8`](ROMs/Connect4.ch8)
- [`ROMs/Invaders.ch8`](ROMs/Invaders.ch8)
- [`ROMs/Maze.ch8`](ROMs/Maze.ch8)
- [`ROMs/Pong.ch8`](ROMs/Pong.ch8)
- [`ROMs/Rocket.ch8`](ROMs/Rocket.ch8)
- [`ROMs/Tetris.ch8`](ROMs/Tetris.ch8)
- [`ROMs/ibm.ch8`](ROMs/ibm.ch8)
