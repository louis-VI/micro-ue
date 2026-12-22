<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/micro-ue-logo-dark.svg" />
    <img src="docs/assets/micro-ue-logo.svg" alt="Micro UE — Rust Game Engine" width="440" />
  </picture>

  <h1>Micro UE — Steel Breakout</h1>
  <p><strong>Rust · WebAssembly · TypeScript · MIT License</strong></p>
  <p><a href="README.md">简体中文</a> · <strong>English</strong></p>
</div>

A micro 2D game engine built from scratch with **Rust + WebAssembly + TypeScript**, together with **Steel Breakout**, an original side-scrolling run-and-gun game created with the engine. Its architecture takes inspiration from Unreal's Scene / Actor / World / Pawn concepts, but it contains no Unreal source code or commercial game assets.

## What You Can Do

- Select, duplicate, and delete Actors in the World Outliner, then edit their type, position, and size in the Details panel.
- Paint solid terrain, one-way platforms, and hazard spikes continuously, with undo and redo support.
- Place soldiers, turrets, drones, pickups, checkpoints, and a two-phase Boss.
- Save projects to browser localStorage, import and export scene JSON, and run, pause, or restart the game.
- Download a standalone ZIP containing the scene, WASM, and all frontend assets. Deploy it to any static HTTP host without a Rust server.
- Play the built-in mission directly from `player.html`.

## Game Content

The 220×18-tile industrial level includes pits, spikes, one-way platforms, weapon and health pickups, a mid-level checkpoint, and a final extraction zone. Gameplay supports acceleration-based movement, variable-height jumps, coyote time, jump buffering, crouching, upward aiming, rifles, and spread weapons.

Enemies include patrolling soldiers, stationary turrets, and flying drones. The Warden Boss features telegraphed attacks, aimed and radial bullet patterns, an enraged second phase, and a victory results screen. Every rule that affects gameplay outcomes runs in the deterministic Rust simulation at a fixed 60 Hz.

## Controls

| Key | Action |
| --- | --- |
| `A` / `D` or Left / Right Arrow | Move |
| `Space` | Jump — tap for a short jump, hold for a higher jump |
| `J` / `K` | Fire |
| `W` or Up Arrow | Aim upward |
| `S` or Down Arrow | Crouch |
| `Esc` / `P` | Pause / Resume |
| `R` | Restart the mission |
| `Ctrl+S` | Save in the editor |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / Redo |

## Getting Started

Requirements: Rust stable, the `wasm32-unknown-unknown` target, `wasm-bindgen-cli 0.2.130`, and Node.js 20 or later.

```powershell
git clone https://github.com/louis-VI/micro-ue.git
cd micro-ue
$env:PATH="$env:USERPROFILE\.cargoin;$env:PATH"
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm --prefix web install
.\scriptsuild.ps1
cargo run -p micro-ue-server
```

Open <http://127.0.0.1:3000>. The health check is available at <http://127.0.0.1:3000/health>.

You can also run `npm --prefix web run dev` during development. However, ZIP export depends on the production build manifest, so use the Axum production server above when validating exports.

## Static Deployment

Click **Export** in the editor to download `steel-breakout.zip`. After extracting it, serve the files over HTTP rather than opening them through `file://`; browsers block WASM and ES modules loaded directly from local files. For example:

```powershell
python -m http.server 8080 --directory .\steel-breakout
```

Open <http://127.0.0.1:8080>. Both `index.html` and `player.html` in the root directory are standalone game entry points.

## Verification

```powershell
.\scriptserify.ps1
```

Or run each step separately:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p micro-ue-wasm --release --target wasm32-unknown-unknown
npm --prefix web test
npm --prefix web run build
npm --prefix web run test:e2e
```

The end-to-end tests generate:

- `web/artifacts/editor.png`: a real screenshot of the editor.
- `web/artifacts/gameplay.png`: a screenshot of the actual WASM game.
- `web/artifacts/steel-breakout.zip`: the complete game exported from the current build.
- `web/artifacts/exported-game.png`: a screenshot of the ZIP running through an independent Python static server.

The Rust integration tests also include a bot that only sends input and never modifies coordinates or health. It reaches the checkpoint, triggers the Boss's second phase, and ultimately wins the game.

## Project Structure

```text
crates/engine  Deterministic scenes, physics, combat, AI, Boss, and game rules
crates/wasm    wasm-bindgen JSON adapter
server         Axum static server and /health endpoint
web/src/game   Canvas rendering, fixed-step runtime, input, and procedural audio
web/src/editor Editing commands, persistence, import, and ZIP export
web/e2e        Chromium end-to-end acceptance tests
```

## Current Scope and Limitations

This is an extensible micro 2D engine, not a complete Unreal reimplementation. It currently targets desktop keyboard and mouse input with Canvas 2D. It does not yet provide 3D, multiplayer networking, Blueprint-style visual scripting, mobile touch controls, or an asset marketplace. The level editor modifies terrain and Actors, while enemy attributes and weapon values remain defined by Rust rules.

## Open Source License

The project code, original Logo, and procedural game assets are released under the [MIT License](LICENSE) and may be freely used, modified, and redistributed. Vector brand assets are located in `docs/assets/`, with variants for GitHub's light and dark themes.
