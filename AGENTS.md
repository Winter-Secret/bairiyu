# Web Only game (Rust + WebGPU)

This game runs in the browser. It is Rust compiled to WebAssembly, drawn with WebGPU through the `wgpu` crate and built with `trunk`. It is not a Godot game.

## Rules

- Write Rust in `src/`. Never write GDScript, scenes or Godot nodes here.
- Make and change files with apply_patch only. Never write a file with cat, echo, tee, a heredoc or a script: the person then sees a wall of shell text in place of the file.
- Work in small steps: one file or one change, then `cargo check`. Do not write the whole game before the first check.
- `project.godot` is an empty, sleeping Godot project that Summer's tools need. Leave it alone. Do not use the scene tools, PlayGame, RunVerification, GameSnapshot or ViewportSnapshot for this game.
- `.web/` is build output (`.web/target`, `.web/dist`, the exported `.web/release` and `.web/game-web.zip`). Never edit it or commit it. It takes gigabytes for a 3D game. The person frees that with ⋯ > Clean build files in the top bar; the game then builds from the start again.
- `Cargo.lock` holds the exact crate versions the game builds with. Summer wrote it with the versions it tested. Keep it and commit it. To add a crate, add it to `Cargo.toml`: cargo keeps the other versions and adds the new crate's. Never delete `Cargo.lock` and never run `cargo update` to fix a build.
- After each change run `cargo check --target wasm32-unknown-unknown` and fix every error.
- Then look at the running game before you say it works: summer_editor WebViewRead with surface "web" and screenshot true.

## Layout

- `Cargo.toml`: the crates. `wgpu` has the `webgl` feature, so a browser without WebGPU falls back to WebGL 2.
- `Cargo.lock`: the version of every crate. cargo writes it when `Cargo.toml` changes. You do not edit it.
- `Trunk.toml`: trunk's settings. Summer's Web tab runs trunk on a free port it picks; the port in this file is only for a run by hand.
- `index.html`: the page and its `<canvas id="game">`. It needs no Summer script: the Web tab collects the page errors for you and mutes the sound itself.
- `src/main.rs`: `start()` sets wgpu up, `Game::update(dt)` holds the rules and the input, `Game::draw(time)` renders, `main()` runs the frame loop. Split it into modules under `src/` when it grows.
- `assets/`: models, textures and audio. trunk copies the folder, so the game loads `./assets/<path>` at run time.

## 3D games

The starter draws with plain `wgpu`. That is right for 2D and small games: builds take seconds. For a 3D game (lights, shadows, materials, models, a 3D camera) use Bevy: read the `web-3d-bevy` skill first and do its switch steps before you write 3D code. Do not write your own 3D renderer.

## Run

Summer's Web tab runs trunk and shows the game. Never start trunk yourself and never change the port: the tab would not show your server. trunk builds again, and the tab reloads the page, when a file in `src/`, `assets/`, `index.html` or `Cargo.toml` changes. It builds in a sandbox with no network: when `Cargo.toml` changes, Summer downloads the crates first, then trunk starts again. The build reads this folder and writes only `.web/` and `Cargo.lock`: a build script puts what it makes in `OUT_DIR`, never in `src/`. Its output, with every build error, is in `.web/trunk.log`. The person sees the same lines in the Output panel. The first build takes a few minutes; later builds take seconds. Play in the top bar starts the game from its beginning. The ▾ next to Play picks where it plays (in the editor, in its own window, or alone under the top bar) and has Mute sound, Full screen and Open in browser.

## Publish

Use the web-publish skill to prepare the release ZIP. For an agent upload, use summer-build-upload and select web. The Publish button opens the manual Studio flow.

## Multiplayer

Online multiplayer (other players over the internet, a lobby, a server) uses Summer's multiplayer SDK for Rust, which may not be open to everyone yet. Read the `web-multiplayer` skill and do its check before any networking code. While the SDK is not open, tell the person that Summer multiplayer for web games is coming soon. Do not write your own networking in its place.

## Guides

Skills in `.agents/skills/`: `web-build-and-run`, `web-wgpu-notes`, `web-game-loop-and-input`, `web-summer-assets`, `web-publish`, `web-3d-bevy`, `web-multiplayer`.
