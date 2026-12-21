# Micro UE Steel Breakout Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a deterministic Rust/WASM 2D run-and-gun engine, a visual editor, and one complete exportable game with enemies, a checkpoint, and a staged boss.

**Architecture:** Rust owns all gameplay state and fixed-tick simulation; a thin wasm-bindgen adapter exposes snapshots to TypeScript. TypeScript owns Canvas rendering, editor interactions, sound, persistence, and static export. Axum serves the built application locally.

**Tech Stack:** Rust stable, serde, wasm-bindgen, wasm-pack, TypeScript, Vite, Canvas 2D, Vitest, Playwright, Axum.

**Spec:** `docs/superpowers/specs/2026-12-22-micro-ue-steel-breakout-design.md`

## Global Constraints

- All outcome-affecting gameplay runs at 60 fixed ticks per second in Rust.
- TypeScript must not reimplement physics, damage, enemy AI, or boss rules.
- No copyrighted game assets or copied Unreal source code.
- The exported game must run from static hosting without Axum.
- Desktop keyboard/mouse and Canvas 2D are the release targets.
- Every gameplay behavior starts with a failing test and ends with a passing focused test.

## File Structure

- `Cargo.toml`: workspace members and shared dependencies.
- `crates/engine/src/{lib,math,scene,world,physics,combat,game}.rs`: deterministic simulation modules.
- `crates/engine/tests/`: integration tests for game flow and level content.
- `crates/wasm/src/lib.rs`: browser adapter and JSON snapshot API.
- `server/src/main.rs`: static production server and health endpoint.
- `web/src/engine/`: WASM loading and typed API contracts.
- `web/src/game/`: renderer, camera, sprites, input, and audio.
- `web/src/editor/`: editor state, panels, tile tools, persistence, and export.
- `web/src/ui/`: application shell and reusable DOM helpers.
- `web/tests/`: unit and Playwright tests.
- `scripts/`: reproducible build, test, and verification commands.

### Task 1: Workspace and scene model

**Files:** `Cargo.toml`, crate manifests, `crates/engine/src/{lib,math,scene}.rs`, engine tests.

**Interfaces:** Produce `Vec2`, `Aabb`, `Scene`, `EntityDef`, `TileMap`, `Scene::validate()`, and `steel_breakout_level()`.

- [ ] Write failing tests for vector/AABB math, scene round trips, invalid references, and required level regions.
- [ ] Run the focused tests and confirm failures are caused by missing APIs.
- [ ] Implement the minimal math and serializable scene model plus a small initial level.
- [ ] Run focused and workspace tests; commit the tested scaffold.

### Task 2: Player physics and input

**Files:** `crates/engine/src/{world,physics,game}.rs` and tests.

**Interfaces:** Produce `World::from_scene`, `InputFrame`, `World::tick`, `PlayerState`, and render snapshots.

- [ ] Add failing tests for acceleration, jump buffering, coyote time, solid tiles, one-way platforms, hazards, and map bounds.
- [ ] Verify the new tests fail before implementation.
- [ ] Implement fixed-tick input, separate-axis tile collision, player state, and snapshots.
- [ ] Run all engine tests and commit.

### Task 3: Combat, enemies, checkpoint, and boss

**Files:** `crates/engine/src/{combat,game}.rs`, world modules, and tests.

**Interfaces:** Produce `WeaponKind`, `EnemyKind`, `BossPhase`, `GameMode`, projectile events, damage/respawn behavior, and boss triggers.

- [ ] Write failing tests for rifle/spread, projectile bounds, invulnerability, each enemy archetype, checkpoint respawn, boss telegraphs/phases, death, and victory.
- [ ] Verify failures, then implement the smallest complete combat and game-state system.
- [ ] Add an integration test that drives a player from level start through checkpoint and boss victory.
- [ ] Run all engine tests and commit.

### Task 4: WASM adapter

**Files:** `crates/wasm/Cargo.toml`, `crates/wasm/src/lib.rs`, adapter tests.

**Interfaces:** Produce `MicroGame::new(scene_json)`, `tick(input_json)`, `snapshot_json()`, `scene_json()`, and `reset()`.

- [ ] Write adapter tests for construction, malformed JSON errors, ticking, and reset.
- [ ] Run native adapter tests, implement the wrapper, and rerun.
- [ ] Compile with wasm-pack for the web target and commit.

### Task 5: Renderer and playable web runtime

**Files:** Vite config, `web/src/game/*`, `web/src/engine/*`, UI styles, renderer unit tests.

**Interfaces:** Consume typed snapshots; produce `GameRuntime`, `Renderer`, `Camera`, keyboard input, and synthesized audio.

- [ ] Write failing tests for camera clamping, input mapping, snapshot interpolation, and sprite selection.
- [ ] Implement original Canvas pixel sprites, tiles, parallax, effects, HUD, menus, and runtime.
- [ ] Run unit tests, type checking, and production build; commit.

### Task 6: Visual editor and persistence

**Files:** `web/src/editor/*`, application shell, editor tests.

**Interfaces:** Produce scene selection, add/delete/duplicate, property edits, tile paint/erase, save/load, import, play/pause/reset, and validation messages.

- [ ] Write failing tests for editor commands, selection invariants, localStorage round trips, invalid JSON handling, and tile edits.
- [ ] Implement editor state and DOM panels; connect the same WASM runtime used by the player.
- [ ] Run unit tests and build; commit.

### Task 7: Static export and Axum server

**Files:** `web/src/editor/export.ts`, `server/src/main.rs`, server tests, build scripts.

**Interfaces:** Produce a downloadable static game bundle and `GET /health`; serve `web/dist` with correct WASM MIME type.

- [ ] Write failing export tests for scene embedding and missing-runtime errors plus server health tests.
- [ ] Implement export and server, then run focused tests and production builds.
- [ ] Serve the exported game from a separate static server and verify it loads without Axum.
- [ ] Commit.

### Task 8: End-to-end verification and documentation

**Files:** `web/e2e/*`, Playwright config, `README.md`, verification evidence.

- [ ] Add browser tests for editor selection, tile editing, save/reload, play/pause/reset, JSON import rejection, export download, and gameplay transitions.
- [ ] Start the real application and exercise it in a browser; capture editor and gameplay screenshots.
- [ ] Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, WASM build, web tests, typecheck/build, and Playwright.
- [ ] Record exact commands, controls, limitations, and verified results in `README.md`; commit the final verified state.
