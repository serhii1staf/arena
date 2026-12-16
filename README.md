# WHITEOUT PROTOCOL

A Rust-native, original first-person tactical survival project set in a remote winter exclusion zone. It uses Bevy and Rapier; it does not use or reproduce STALZONE assets, maps, names, or UI.

> **Status: early playable foundation / in active development.** This repository is not yet the full production game described in the long-term brief. No claim is made about stable 60 FPS, finished character/weapon art, volumetric rendering, a Windows release, or complete game systems. The current source builds a procedural, explorable field site with looping local snowfall, a first-person controller, basic rifle hitscan, three mission interactions, patrols that react to nearby movement or gunfire, field ammunition and medical supplies, a redeploy loop, and an in-game HUD. It uses primitive/generated geometry and has no third-party content assets.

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

The executable is written to `target/release/whiteout-protocol.exe` (the release build uses the Windows GUI subsystem, so it opens without a console window). Cargo resolves the dependency graph and writes `Cargo.lock` on the first build; this sandbox has no Rust toolchain installed, so a verified lockfile and local build could not be generated here. The CI workflow resolves and tests the project on hosted runners.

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
