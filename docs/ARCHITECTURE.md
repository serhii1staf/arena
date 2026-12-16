# Architecture and implementation status

## Runtime composition

`main.rs` owns the application shell, native window, renderer and Rapier plugin. `GamePlugin` composes domain plugins. Systems communicate through ECS components and the `GameState` resource; the boundaries are intentionally small enough to split into workspace crates when multiplayer or dedicated-server requirements become concrete.

| Domain | Current implementation | Planned boundary |
|---|---|---|
| Core | shared run state, plugin wiring | simulation clock, save/profile interfaces |
| World | deterministic, code-generated landmark site and bounded local snowfall | streamed sectors, authored modular environment, snow surface data |
| Player | captured mouse, yaw/pitch, movement, sprint stamina, medkit use and redeploy | robust movement state machine, lean/prone/vault, input settings, animation graph |
| Weapons | procedural rifle, magazine/reload, local hitscan, smoothed ADS/FOV | data-driven weapons, recoil, attachments, ballistics, replication events |
| AI | three patrols, proximity alert, basic pursuit and gunshot investigation | navigation meshes, occluded perception/sound stimuli, cover and tactical states |
| UI | status, ammo, medkits, evidence, supply prompts and contextual hint | front-end, inventory/equipment, settings, localization |
| Physics | Rapier fixed world colliders and kinematic controllers | doors, interactable rigid bodies, breakables, performance budgets |
| Diagnostics | debug-build FPS, frame time, player coordinates and basic health/ammo status | CPU/GPU utilization, memory, body/entity counts and streamed-sector telemetry |

## Simulation and future multiplayer

Keep authoritative gameplay state in components/resources and represent cross-domain actions as messages/events (fire, damage, interaction, pickup). Avoid letting rendering or UI become the source of truth. A later server build should be able to omit presentation plugins while retaining simulation, AI, inventory, and persistence. Network transport, prediction, reconciliation, and authoritative validation are not implemented yet.

## Visual and world strategy

The current landmarks are a blockout, not final art. The factory, checkpoint, compound, rail spur, frozen basin, weather station cabin, watch platform and tree belt establish sightlines and routes for the next content iteration. Replace procedural primitives progressively with licensed modular assets; preserve collision proxies and stable semantic IDs. Prioritize authored interiors and readable tactical traversal before expanding map bounds.

Bevy/wgpu provides the cross-platform render backend, but advanced volumetrics, temporal effects, authored PBR asset pipelines, animation rigs, audio occlusion, and detailed destruction are not present. Introduce them as profiled, independently switchable features. Test CPU/GPU frame time at each quality tier rather than assuming a target.

## Test plan

- Unit-test deterministic game rules (ammo, health, interaction distance and AI state transitions).
- Add integration tests for mission flow, save/load versioning and server/client authority.
- Use headless tests for simulation; reserve visual regression and profiling for controlled GPU runners.
- Track memory, entity counts, physics bodies and frame-time distributions in development diagnostics.
