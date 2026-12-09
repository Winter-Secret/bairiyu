---
name: web-build-and-run
description: Build, run, check and debug a Web Only game (Rust, WebAssembly, WebGPU, trunk). Use when the game does not build, the Web tab is empty or stale, a tool is missing, or you need to see errors from the running page.
---

# Build and run a Web Only game

## Tools

Summer ships the tools: `cargo`, `rustc`, `trunk`, `wasm-bindgen` and `wasm-opt`, with the `wasm32-unknown-unknown` target. There is no `rustup`. Never install Rust, a target or trunk.

- Your instructions name the tools folder ("Rust tools: ..."). If `cargo` is not found, set PATH and the variables as that line says.
- `wasm-bindgen = "=0.2.130"` in `Cargo.toml` must stay: it is the version of the shipped `wasm-bindgen` tool.
- On a Mac the first build needs Apple's Command Line Tools. The Web tab says so and Start opens their installer.
- No such line in your instructions: this build of Summer uses the Rust on this computer. Check `cargo --version` and `trunk --version`, and ask the person before you install anything.

## Run

Summer's Web tab runs trunk, serves the game on a free port it picks and shows it. You do not start trunk, and you do not change the port: a server you start is not the one the tab shows.

The build runs in a sandbox with no network, offline: Summer downloads the crates before it (`cargo fetch`) and again after each change of `Cargo.toml`, and the build reads the game folder and writes only `.web/` and `Cargo.lock`. A build script that writes elsewhere (into `src/`, say: use `OUT_DIR`), or a crate that needs the network while it builds, fails there.

A download that fails (a crate name or a version that does not exist) stops the dev server, and the error is at the end of `.web/trunk.log`. Fix `Cargo.toml`: Summer downloads again by itself and starts trunk.

For any other stop, when the Web tab says the dev server is not running, ask the person to press Start there. trunk's output is in `.web/trunk.log`.

## Check a change

1. `cargo check --target wasm32-unknown-unknown`. Fast. Fix every error.
2. trunk builds again when you save, and the page reloads. A build that fails keeps the last good page, and the Web tab says so. The errors are at the end of `.web/trunk.log`.
3. Look and play: see the next section. `errors` in the answer must be empty.

## Play and see errors

- Look: summer_editor WebViewRead {surface: "web", screenshot: true}.
- Play: summer_editor WebViewType {surface: "web", keys: "KeyW KeyW ArrowLeft Space"} presses those keys in the game, in order. Wait the `durationMs` it returns, then read the page again. Keys are KeyboardEvent codes.
- Errors in the running page (a panic, a wgpu validation error) go to the browser console, not to the shell. Summer's Web tab keeps a list of them, and WebViewRead returns it as `errors`: each message once, with a count. The Web tab also puts each new one in the Output panel (`[Game page] ...`) and the debugger's Errors tab, so summer_get_console and summer_get_debugger_errors show them too. Never show errors on top of the game.

## Notes

- Release build by hand: `trunk build --release --public-url ./ --dist .web/release`. Keep `--dist .web/release`: `.web/dist` is the dev server's, and the Web tab shows it. The Publish button makes this build for you (`web-publish`).
- Do not run `cargo clean` without a reason: the next build takes minutes.
- Keep `Cargo.lock`. It has the crate versions Summer built and ran this game with. A new crate in `Cargo.toml` adds lines to it and moves no other version. A build error is in your code or in a crate you added: never delete `Cargo.lock`, and never run `cargo update` or `cargo generate-lockfile`, to fix it. A newer version of one of the crates can break a game that works.
- Add a browser API: add its name to the `web-sys` features in `Cargo.toml` (for example `MouseEvent`, `Response`).
