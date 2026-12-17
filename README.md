# WHITEOUT PROTOCOL — Island Prototype

**Windows x64 native prototype.** The current build is a new first-person tropical-island exploration scene in Rust and Bevy. It replaces the previous winter combat/HUD prototype; the fullscreen scene has no on-screen text or status panels.

The island is procedurally generated: layered sand-to-grass terrain, granular surface detail, curved palm trunks and fronds, merged grass meshes, volcanic shore rocks, shallow reef, animated translucent ocean waves, drifting clouds and mist, a warm sun, seabirds, crabs, reef fish and sea turtles. The player can walk, run, jump, leave fading footprints in the sand, and hear generated ocean, wind, gull and footstep ambience. F11 switches between borderless fullscreen and windowed mode; Escape releases or recaptures the mouse.

This is still an early visual prototype, not a photorealistic AAA game. The island flora, fauna, water and sound are generated from original procedural geometry and audio; they are not licensed photogrammetry or hand-authored high-detail assets. Water uses a lightweight animated mesh and translucent material rather than a physically based ocean simulation. Performance and the final look must be checked on real Windows hardware.

## Controls

- **WASD** — move; **Shift** — run; **Space** — jump
- **Mouse** — look; **Esc** — release/recapture mouse
- **F11** — borderless fullscreen/windowed

## Build target

Only **Windows x64 (MSVC)** is built and packaged. CI tests and lint also run on Windows; no Linux or macOS builds are published.
