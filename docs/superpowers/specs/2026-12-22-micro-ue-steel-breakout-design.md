# Micro UE: Steel Breakout Design

**Date:** 2026-12-22
**Status:** Approved by the user on 2026-12-22

## Product goal

Micro UE is an original, browser-based 2D action-game engine written around a deterministic Rust simulation. Its first complete game, **Steel Breakout**, is an original side-scrolling run-and-gun inspired by the mechanics of classic platform shooters. It must be editable, playable from start to finish, and exportable as a static browser game. No Nintendo, Konami, or Unreal source code or copyrighted game assets are used.

## Success criteria

A user can open the editor, paint and inspect a tilemap, place and configure entities, play the included level, save and reload the project, and export a playable static game. Steel Breakout includes running, jumping, crouching, directional shooting, two weapons, multiple enemy archetypes, hazards, a checkpoint, a staged boss, scoring, death/restart, pause, audio controls, and a completion screen.

## Architecture

### Rust simulation crate (`crates/engine`)

The simulation owns game state and all rules that affect outcomes. It uses a fixed 60 Hz timestep and explicit input frames. It contains entity identifiers, components, tile collision, player control, weapons, projectiles, enemy behaviors, damage, checkpoints, boss phases, and game flow. State is serializable to a stable scene format and exposes compact render snapshots. Unit tests use deterministic inputs without a browser.

### WebAssembly adapter (`crates/wasm`)

`wasm-bindgen` wraps the simulation for the browser. JavaScript sends keyboard input and advances the engine by fixed ticks. Snapshots cross the boundary as JSON in the first release, favoring a simple inspectable interface over premature binary optimization. The same adapter loads and serializes scene JSON.

### TypeScript web application (`web`)

A Vite and TypeScript application provides the editor and player. Canvas 2D draws procedurally generated original pixel-style sprites, tiles, particles, backgrounds, and effects. The application never duplicates gameplay physics or damage rules. It owns editor selection, tile painting, panels, audio, rendering, camera smoothing, persistence, and export.

### Rust development server (`server`)

Axum serves the production web assets and WASM package in local development and provides health information. Project persistence uses browser localStorage and JSON download/upload so the first release has no account or database requirement. Static export contains the game runtime, scene data, and WASM binary and does not require the Rust server.

## Game design

### Player

The player can run with acceleration, jump with coyote time and input buffering, crouch, aim horizontally/up/down, fire a rifle or spread weapon, take damage with invulnerability frames, and respawn at the latest checkpoint. Movement resolves tile collisions on separate axes. One-way platforms and hazards are supported.

### Weapons and enemies

The rifle fires accurate rapid shots. The spread weapon fires three projectiles with limited ammunition and can be replenished by pickups. Patrol soldiers walk and fire at range, turrets aim from fixed positions, and drones move in a wave pattern while firing. A spatially bounded projectile list prevents unbounded growth.

### Boss

The boss activates when the player crosses an arena trigger and has two phases. Telegraphs precede aimed volleys and radial bursts. Phase two increases the pattern intensity below half health. Boss projectiles, weak-point damage, death, and victory are all simulated in Rust.

### Level flow

The level contains an onboarding area, patrol/turret section, platform/hazard section, checkpoint, and boss arena. The HUD displays health, score, weapon, spread ammunition, and boss health. Death restores the checkpoint while retaining the current score. Victory displays score and supports replay.

## Editor

The editor includes a hierarchical entity list, selection, transform and component properties, add/delete/duplicate actions, tile brush/eraser, collision layer display, play/pause/reset, scene save/load, JSON import/export, and static-game export. Editor changes are validated before play. The initial release is desktop-first and keyboard/mouse driven.

## Error handling

Invalid scene JSON produces readable errors and does not replace the last valid scene. Missing entity references are ignored safely or reported during validation. Out-of-bounds tile reads are solid at the sides/bottom where required by level rules and empty above the map. Export failures surface in the editor. Audio failures never stop simulation.

## Testing and verification

- Rust unit tests cover movement, buffered jumping, collisions, one-way platforms, weapons, damage/invulnerability, checkpoints, enemies, boss phases, scene validation, and full game flow.
- WASM compilation verifies the browser adapter.
- TypeScript type checking, unit tests, and production build cover editor and export logic.
- Playwright tests exercise editor selection, tile editing, save/reload, play/pause/reset, export, and actual gameplay transitions.
- A real browser session verifies the playable level and captures editor/game screenshots.
- Final commands and their exact outcomes are documented in `README.md`.

## Explicit first-release limits

One included level, one playable character, one boss, keyboard controls, desktop browsers, local single-user projects, and Canvas 2D. Multiplayer, 3D, mobile touch controls, collaborative editing, marketplace, cloud accounts, arbitrary user scripting, and a second complete Mario-style game are outside this release.
