## Donkey Kong (1981)

Rust port of Ian Murfin's 2021 remake of the 1981 arcade classic **Donkey Kong**, built cleanly with native Rust crates (`macroquad`, `quad-snd`, `hound`, and `fontdue`), featuring built-in procedural fallback sprites, synthesized WAV audio, and an 8x8 bitmap font with optional loading of external sprite sheets and WAV files.

Originally implemented in C++ with Allegro5, the entire engine—state machine, physics, collisions, animations, cutscenes, high scores, and HUD—now runs in cross-platform Rust with no C++ or Allegro dependencies.

<p align="center">
  <img src="doc/menus.jpg" alt="menus screenshot"/>
</p>
<p align="center">
  <img src="doc/barrels_factory.jpg" alt="barrels & factory stage screenshot"/>
</p>
<p align="center">
  <img src="doc/elevators_rivets.jpg" alt="elevators & rivets stage screenshot"/>
</p>

## Features

- All 4 classic stages: **Barrels**, **Factory**, **Elevators**, and **Rivets**
- Title screen marquee, `HOW HIGH CAN YOU GET ?` intermissions, stage intro/win cutscenes, and leaderboard menu
- Persistent local high-score table (`assets/hiscores.ini`) with arcade keypad name registration
- Barrels (regular, blue, and wild), fireballs, firefoxes, springs, elevators, conveyors, Pauline's pickups, Bonus clock, and Hammer power-up
- Mario and Luigi playable character sprite sheets
- Aspect-preserving scaling from the native `224x256` arcade playfield to any window size (default `672x768`, 3× scale)
- Built-in procedural fallback sprites, synthesized WAV audio, and 8x8 pixel font (with automatic loading of external PNG sprite sheets, WAV files, or TTF font if placed locally in `assets/`)

## Assets & Procedural Fallbacks

Note that original arcade ROM binaries (`orginal_rom/`) and assets extracted from them (`assets/sprites/` and `assets/sounds/`) are gitignored and intentionally omitted from the repository:

- **Built-in fallbacks (`src/assets/fallback.rs`)**: On a fresh clone without external PNG/WAV files, the game automatically uses built-in procedural sprites, procedural synthesized WAV audio, and the built-in 8x8 pixel bitmap font (with optional TrueType override support at `assets/fonts/PressStart2P-Regular.ttf`).
- **Placeholder `.wav` generator**: You can materialize procedural `.wav` files into `assets/sounds/` using `cargo run --example export_wavs`.
- **Local ROM assets (optional)**: If you supply your own 1981 Donkey Kong ROM set locally in `orginal_rom/`, sprite sheets placed in `assets/sprites/` (`jump_man.png`, `world.png`, `kong.png`, `title.png`) and `.wav` files in `assets/sounds/` are loaded automatically at startup when present on disk.

## Building & Running

Requires a Rust toolchain (`cargo` / `rustc`, Rust edition 2021).

```shell
# Run in release mode
cargo run --release

# Or build release binary
cargo build --release
```

Run the unit and asset-loader test suite:

```shell
cargo test
```

## Controls

Two control schemes are supported (`arrows` by default, or `wasd` via `assets/dk_config.ini`):

| Action | `arrows` (default) | `wasd` |
|---|---|---|
| Move Left / Right | `Left` / `Right` | `A` / `D` |
| Climb Up / Down | `Up` / `Down` | `W` / `S` |
| Jump | `Space` | `W` |
| Menu Prev / Next | `Left` / `Right` | `Left` / `Right` |
| Menu Select / Start | `Enter` | `Enter` |
| Skip Cutscene | `Space` | `Space` |
| Force Next Level (debug mode) | `N` | `N` |

Global keys:

- `Esc` — Quit
- `O` — Pause / Unpause
- `P` — Toggle runtime stats overlay
- `Tab` — Toggle debug hitbox/overlay drawing

## Configuration

Optional configuration is loaded from `assets/dk_config.ini` using Allegro-style INI syntax under `[core]`. If omitted, built-in defaults are used:

```ini
[core]
target_fps_hz = 60
window_width_px = 672
window_height_px = 768
control_scheme = arrows
debug_mode = 0
invulnerable_mode = 0
classic_mode = 1
fullscreen = 0
```

- `control_scheme`: `arrows` or `wasd`
- `debug_mode`, `invulnerable_mode`, `classic_mode`, `fullscreen`: integer booleans (`1` to enable, `0` to disable)
- `window_width_px`, `window_height_px`: minimum `224` × `256`

## Project Layout

- `src/main.rs` — `macroquad` window, input, audio/renderer backends, and fixed-timestep main loop
- `src/assets/` — sprite sheets, sound loader/resampler, bitmap/TTF fonts, cutscenes, animations, and procedural fallbacks
- `src/game/` — stage layouts (`classic_barrels`, `classic_factory`, `classic_elevators`, `classic_rivets`), simulation, world objects, and intermissions
- `src/title/`, `src/menu/`, `src/hud/`, `src/hiscores/` — UI states and persistent `assets/hiscores.ini` leaderboard
- `src/core/` — INI config, math, PRNG, input state, animation helpers, and logging
- `assets/` — runtime data (`hiscores.ini`) plus gitignored local `sprites/` and `sounds/` directories (if populated locally)
- `examples/` — helper tools (`export_wavs.rs`)
