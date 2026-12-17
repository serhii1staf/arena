# WHITEOUT PROTOCOL v0.2.0-alpha.1 — Island Prototype

**Platform:** native Windows x64. This is an experimental visual/gameplay prototype, not a finished or photorealistic AAA release.

## New direction

- Replaced the winter combat scene and all in-game HUD text with a first-person tropical-island exploration scene.
- Starts in borderless fullscreen without a title bar or window controls. **F11** toggles windowed mode; **Esc** releases or recaptures the mouse.
- Procedural terrain blends wet sand, dry beach, grass and low hills; a repeated generated micro-detail texture adds small surface variation.
- Palm groves, wind-swaying fronds, merged grass geometry and shoreline rocks are generated at startup.
- Animated wave mesh, translucent turquoise surface, underwater kelp, coral, schools of fish and sea turtles.
- Drifting cloud clusters and low mist, directional sunlight, a visible sun disc and generated ambient wind, surf, gull calls and sand footsteps.
- Player movement leaves fading, alternating footprints in the beach.
- Build, tests and lint target Windows only; no other platform binary is produced.

## Known limitations

The scene is still a code-generated prototype. It does not contain hand-authored photogrammetry, detailed imported animal models, physically simulated reflections/refraction, a full atmospheric scattering model or AAA-level art. The SDR renderer and water transparency are chosen for compatibility and performance, but the final picture must be evaluated on the target PC. No frame-rate claim is made until measured on real hardware.
