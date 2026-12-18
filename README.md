# Starust

A turn-based dungeon game that runs in the terminal, written in Rust.

Every game generates a new map of rooms and corridors, with enemies, treasure chests and a final boss placed at random.

## Features
- **Procedural maps:** rooms joined by corridors, regenerated on every run
- **Turn-based battles:** attack, use a skill, or run away
- **Skills and progression:** find new skills in chests or as enemy drops; finding a skill you already have upgrades it
- **Weighted loot:** after each win you gain attack power, HP or a random skill, with rarer skills less likely

## Controls
| Key | Action |
| --- | --- |
| `W` `A` `S` `D` | Move |
| `Enter` | Continue |
| `Q` | Quit |

In battle, type `1`, `2` or `3` and press Enter.

## Run it
Requires Rust (edition 2024).

```bash
cargo run --release
```

## Built with
- [crossterm](https://crates.io/crates/crossterm): terminal drawing and keyboard input
- [rand](https://crates.io/crates/rand): map generation and loot rolls
