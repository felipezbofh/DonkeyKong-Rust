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
- Native game controller support with **PS5 DualSense**, **Xbox**, and **Generic** profiles (`auto`-detected or selectable on the menu / `dk_config.ini`)
- Aspect-preserving scaling from the native `224x256` arcade playfield to any window size (default `672x768`, 3× scale)
- Built-in procedural fallback sprites, synthesized WAV audio, and 8x8 pixel font (with automatic loading of external PNG sprite sheets, WAV files, or TTF font if placed locally in `assets/`)

## Assets & Procedural Fallbacks

Note that original arcade ROM binaries (`orginal_rom/`) and assets extracted from them (`assets/sprites/` and `assets/sounds/`) are gitignored and intentionally omitted from the repository:

- **Built-in fallbacks (`src/assets/fallback.rs`)**: On a fresh clone without external PNG/WAV files, the game automatically uses built-in procedural sprites, procedural synthesized WAV audio, and the built-in 8x8 pixel bitmap font (with optional TrueType override support at `assets/fonts/PressStart2P-Regular.ttf`).
- **Placeholder `.wav` generator**: You can materialize procedural `.wav` files into `assets/sounds/` using `cargo run --example export_wavs`.
- **Extracting Original Arcade Assets (`scripts/extract_rom_assets.py`)**: If you supply your own 1981 Donkey Kong (`dkong`) ROM set in `orginal_rom/`, you can extract the arcade sprite sheets and sound effects locally with zero third-party Python dependencies (Python 3 standard library only):

  ```sh
  python3 scripts/extract_rom_assets.py
  ```

  - **Required ROM files in `orginal_rom/` (15 files)**:
    - Color PROMs (`256 B` each): `c-2j.bpr`, `c-2k.bpr`, `v-5e.bpr`
    - 8x8 tile / bitmap font ROMs (`2048 B` each): `v_5h_b.bin`, `v_3pt.bin`
    - 16x16 sprite ROMs (`2048 B` each): `l_4m_b.bin`, `l_4n_b.bin`, `l_4r_b.bin`, `l_4s_b.bin`
    - Z80 program ROMs (`4096 B` each): `c_5et_g.bin`, `c_5ct_g.bin`, `c_5bt_g.bin`, `c_5at_g.bin`
    - Intel 8035 sound MCU & sample ROMs (`2048 B` each): `s_3i_b.bin`, `s_3j_b.bin`
  - **How the extraction pipeline works**:
    1. **Graphics (`assets/sprites/*.png`)**: Decodes the resistor-weighted RGB color PROMs (`c-2j.bpr` + `c-2k.bpr`) and title color map (`v-5e.bpr`), de-rotates 2bpp planar `8x8` tiles and `16x16` sprites into upright orientation, and composites multi-tile sprites (Donkey Kong OAM tables, Pauline poses, bonus boxes, and the RLE title logo from the Z80 ROMs) into `jump_man.png`, `world.png`, `kong.png`, and `title.png`.
    2. **Audio (`assets/sounds/*.wav`)**: Emulates the Intel 8035 (`MCS-48`) sound MCU running `s_3i_b.bin` + `s_3j_b.bin` at 400 kHz machine cycles to capture all looping BGM tracks and triggerable SFX/jingles (filtered through a 35 Hz DC blocker and 8.5 kHz speaker low-pass filter), alongside discrete analog circuit models for `run.wav` (`0x7D00`) and `jump.wav` (`0x7D01`), writing all 19 44.1 kHz 16-bit mono WAV files.
    3. **8x8 Arcade Font (`--print-font`)**: Optionally passes `--print-font` to dump the extracted `8x8` tile glyphs from `v_5h_b.bin` + `v_3pt.bin` matching the built-in `FONT_8X8` table in `src/assets/fallback.rs`.
  - Useful flags: `--rom-dir <DIR>`, `--out-dir <DIR>`, `--sprites-only`, `--sounds-only`, and `--print-font`. Once extracted, the game automatically loads the local PNGs and WAVs at startup.

## Building & Running

Requires a Rust toolchain (`cargo` / `rustc`, Rust edition 2021).

```shell
# Run in release mode
cargo run --release

# Or build release binary
cargo build --release

# Or build a macOS .app / .dmg bundle (packages assets/ into Contents/Resources/)
cargo bundle --release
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

### Game Controllers (`PS5`, `Xbox`, `Generic`)

Native controller support is built in (macOS `GameController.framework` + `IOKit` HID fallback, Linux `/dev/input/js*`, Windows `XInput` + `winmm`), with automatic detection or manual selection via `controller_profile = auto | ps5 | xbox | generic` (can also be cycled live on the menu with `D-Pad Left/Right`, `L1`/`R1`, `LB`/`RB`, or `Select`).

| Action | PS5 (`ps5`) | Xbox (`xbox`) | Generic (`generic`) |
|---|---|---|---|
| Move / Climb | Left Stick or D-Pad | Left Stick or D-Pad | Left Stick or D-Pad |
| Jump | `Cross` or `Square` | `A` or `X` | `South`, `West`, or `East` |
| Title / Menu Start | `Cross` or `Options` | `A` or `Menu` | `South` or `Start` |
| Menu Cycle Pad Profile | `D-Pad L/R`, `L1`/`R1`, `Create` | `D-Pad L/R`, `LB`/`RB`, `View` | `D-Pad L/R`, `L1`/`R1`, `Select` |
| Menu Back to Title | `Circle` | `B` | `Select` |
| Skip Cutscene | `Cross` or `Square` | `A` or `X` | `South` or `West` |
| High Score Keypad Move | Stick / D-Pad / `L1`/`R1` | Stick / D-Pad / `LB`/`RB` | Stick / D-Pad / `L1`/`R1` |
| High Score Select / RUB | `Cross` / `Circle` | `A` / `B` | `South` or `Start` / `East` |
| Pause / Resume | `Options` (`Cross` resumes) | `Menu` (`A` resumes) | `Start` (`South` resumes) |
| Paused → Return to Menu | `Circle` | `B` | `Select` |
| Stats / Debug Overlay | `R3` / `L3` | `R3` / `L3` | `R3` / `L3` |
| Force Next Level (debug) | `Triangle` | `Y` | `North` |
| Quit Game | `Create + Options` (or `PS`) | `View + Menu` (or `Xbox`) | `Select + Start` (or `Home`) |

## Configuration

Optional configuration is loaded from `assets/dk_config.ini` using Allegro-style INI syntax under `[core]`. If omitted, built-in defaults are used:

```ini
[core]
target_fps_hz = 60
window_width_px = 672
window_height_px = 768
control_scheme = arrows
controller_profile = auto
debug_mode = 0
invulnerable_mode = 0
classic_mode = 1
fullscreen = 0
```

- `control_scheme`: `arrows` or `wasd`
- `controller_profile`: `auto`, `ps5`, `xbox`, or `generic`
- `debug_mode`, `invulnerable_mode`, `classic_mode`, `fullscreen`: integer booleans (`1` to enable, `0` to disable)
- `window_width_px`, `window_height_px`: minimum `224` × `256`

## Project Layout

- `src/main.rs` — `macroquad` window, input, audio/renderer backends, and fixed-timestep main loop
- `src/assets/` — sprite sheets, sound loader/resampler, bitmap/TTF fonts, cutscenes, animations, and procedural fallbacks
- `src/game/` — stage layouts (`classic_barrels`, `classic_factory`, `classic_elevators`, `classic_rivets`), simulation, world objects, and intermissions
- `src/title/`, `src/menu/`, `src/hud/`, `src/hiscores/` — UI states and persistent `assets/hiscores.ini` leaderboard
- `src/core/` — INI config, math, PRNG, keyboard + gamepad input (`gamepad/` OS backends & profiles), animation helpers, and logging
- `assets/` — runtime data (`hiscores.ini`) plus gitignored local `sprites/` and `sounds/` directories (if populated locally)
- `scripts/` — ROM asset extractor (`extract_rom_assets.py`, pure Python stdlib)
- `examples/` — helper tools (`export_wavs.rs`)
