# Architecture — Island Prototype

- **Runtime:** native Rust/Bevy 0.15 application. Only Windows x64/MSVC builds are produced.
- **`src/main.rs`:** creates a borderless-fullscreen window, installs the panic reporter, and handles F11/ESC window shortcuts.
- **`src/player.rs`:** first-person camera, keyboard/mouse navigation, jumping and fading beach footprints. `island_height` is shared by terrain generation and movement.
- **`src/island.rs`:** generated terrain and repeating sand-detail image, low-poly palm/grass/rock geometry, animated mesh ocean, clouds/mist, seabirds, shore crabs, reef fish, kelp, coral and turtles.
- **`src/ambience.rs`:** looping procedural surf/wind WAVs and periodic gull calls. Footsteps are triggered by the movement system.
- **`assets/audio/`:** original generated PCM WAV files; no third-party game audio.

The scene deliberately has no UI text. Terrain, foliage and ocean geometry are batched where practical; the wave surface updates at 24 Hz. This is a lightweight art prototype, not a physically based ocean renderer or a photorealistic AAA pipeline. Visual quality and performance need confirmation on target hardware.
