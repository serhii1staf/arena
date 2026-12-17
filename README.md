# WHITEOUT PROTOCOL

A Rust-native, original first-person tactical survival project set in a remote winter exclusion zone. It uses Bevy and Rapier; it does not use or reproduce STALZONE assets, maps, names, or UI.

> **Status: early playable alpha / in active development.** This is not yet the full production game in the long-term brief. A native Windows x64 alpha executable is published below; no claim is made about stable 60 FPS, finished character/weapon art, volumetric rendering, or complete game systems. The game currently includes an explorable procedural winter field site, local snowfall, first-person movement, rifle hitscan and smoothly blended ADS, three evidence objectives, patrols that react to nearby movement or gunfire, ammunition/medical pickups, a medkit/redeploy loop, and a HUD. Environment and weapon visuals remain blockout-quality generated geometry; no third-party game assets are included.

**Windows alpha:** [Download WHITEOUT PROTOCOL v0.1.2-alpha.2](https://github.com/serhii1staf/arena/releases/tag/v0.1.2-alpha.2).

On Windows, the executable now links the Rust/MSVC C runtime statically. If a runtime panic still prevents startup, it displays a Windows error dialog and writes `%LOCALAPPDATA%\WHITEOUTPROTOCOL\crash.log` (or `%TEMP%\WHITEOUTPROTOCOL\crash.log` if `LOCALAPPDATA` is unavailable).

## Current controls

| Input | Action |
|---|---|
| Mouse | Look (captured on launch) |
| WASD | Move |
| Left Shift | Sprint; consumes stamina |
| Left Ctrl | Crouch movement speed |
| Space | Jump |
| Left mouse | Fire, 30-round magazine |
| Right mouse | Smoothly aim down sights (reduced field of view) |
| R | Reload |
| E | Recover nearby mission evidence or supplies |
| Q | Use a medkit (restores up to 45 health) |
| Enter | Redeploy after being downed |
| Esc | Release / recapture mouse |

## Requirements and run

- Rust stable (edition 2021) and Cargo
- A graphics driver supporting a modern wgpu backend (Vulkan, DirectX 12, or Metal where applicable)
- On Linux, install the platform's usual Vulkan and window-system development/runtime packages

```sh
cargo run
cargo test
cargo run --release
```

Windows x64 can be built with the MSVC toolchain:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

The executable is written to `target/release/whiteout-protocol.exe` (the release build uses the Windows GUI subsystem, so it opens without a console window). `Cargo.lock` is checked in. Hosted CI runs formatting, unit tests and Clippy, then builds a Windows x64 Release executable; the Windows artifact is also attached to alpha releases. CI has passed for this prototype, but performance profiling on a named target PC remains outstanding. This workspace has no local Rust toolchain, so local launch and profiling are not available here.

## Repository map

- `src/core` — game state and plugin composition
- `src/world` — procedural winter field site, mission objects, lighting
- `src/player` — first-person camera, input, locomotion and stamina
- `src/weapons` — simple hitscan rifle, magazine and tracer
- `src/ai` — local patrol / alert / pursuit behavior
- `src/ui` — HUD and interaction hints
- `docs/ARCHITECTURE.md` — boundaries and next implementation increments
- `.github/workflows/ci.yml` — formatting, tests and Windows release-target build

## Asset policy

Everything in the current scene is generated from code and standard Bevy primitives. No scraped, copied, or unlicensed game content is included. Future external models, textures, fonts, and audio must be tracked with source and redistribution-license metadata. Large approved binary assets should use Git LFS or separate object storage rather than ordinary Git history.

## Development notes

Run `cargo fmt --all`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` before submitting changes. The first build may take time because Bevy compiles native graphics dependencies. Performance claims must be based on reproducible profiling on a named machine and quality preset.
