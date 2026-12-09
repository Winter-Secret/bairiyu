---
name: web-multiplayer
description: Online multiplayer for a Web Only game with Summer's multiplayer SDK for Rust and Bevy. Use when the person asks for multiplayer, online play, co-op, PvP, a lobby, matchmaking, a game server or playing with friends over the internet. Start with its check, every time: until the SDK is open to everyone, the answer is that Summer multiplayer for web games is coming soon.
---

# Online multiplayer in a Web Only game

Summer's multiplayer for Rust games is one repository:

https://github.com/SummerEngine/summer-multiplayer-rust

It has `summer-multiplayer` (run a dedicated game server on Summer, join it from the game, test both on one computer) and `bevy_summer` (the same SDK as Bevy plugins).

The repository may still be private. Do step 1 every time the person asks for online multiplayer, before any other work. Do not go by an earlier answer, and do not skip the check because the person says they have access.

Two players on one keyboard or one screen need no network. That is not this guide: build it as game code.

## 1. Check that the SDK is open to everyone

Run this in the shell. It asks GitHub with no account, so the answer is the same on every computer.

- macOS and Linux: `GIT_TERMINAL_PROMPT=0 git -c credential.helper= ls-remote https://github.com/SummerEngine/summer-multiplayer-rust.git HEAD`
- Windows: `$env:GIT_TERMINAL_PROMPT = "0"; git -c credential.helper= ls-remote https://github.com/SummerEngine/summer-multiplayer-rust.git HEAD`

Read the result:

- **One line with a commit id and `HEAD`.** The SDK is open. Go to step 2.
- **`could not read Username`, `Authentication failed` or `Repository not found`.** The repository is still private. Tell the person, in one or two sentences, that Summer multiplayer for web games is coming soon and is not available yet. Then stop:
  - Do not write networking code of your own (WebSocket, WebRTC, a relay, a server).
  - Do not use another multiplayer library or service in its place.
  - Do not try again with the person's GitHub account, a token or another address.
  - Do not use the Godot multiplayer guides. They are for Godot games.

  Everything that needs no network still works. Offer to go on with that.
- **Anything else** (`Could not resolve host`, a timeout, `git` not found). You could not check. Say that, say that multiplayer cannot be added until the check works, and stop. Never count a failed check as open.

## 2. Get the SDK

1. Clone it into the game: `git clone --depth 1 https://github.com/SummerEngine/summer-multiplayer-rust.git vendor/summer-multiplayer-rust`
2. Tell the person which commit it is: `git -C vendor/summer-multiplayer-rust rev-parse HEAD`
3. Remove the clone's own `.git` folder, so the game's version control keeps the SDK as plain files.
   - macOS and Linux: `rm -rf vendor/summer-multiplayer-rust/.git`
   - Windows: `Remove-Item -Recurse -Force vendor/summer-multiplayer-rust/.git`
4. A game that already has `vendor/summer-multiplayer-rust` keeps it. Clone again only when the person asks for a newer SDK.

## 3. Read before you write

Read `vendor/summer-multiplayer-rust/README.md` whole. Read `bevy_summer/README.md` too when the game uses Bevy. The programs in `examples/` and `bevy_summer/examples/` are complete.

The repository is the source of truth. Where it differs from this guide, the repository wins.

The SDK decides who may join (join tickets), which process is the authority, and when the server must stop. The README's list of what the game must do is not optional. Never write your own version of those parts.

## 4. Build it in small steps

1. Say in a few lines what the players share (positions, a score, a round) and what the server decides. Ask only what you cannot choose yourself.
2. The game: add the SDK to `Cargo.toml` as a path dependency on the folder in `vendor/`, with the features the README names for a browser client. Summer downloads new crates by itself after `Cargo.toml` changes. Then run `cargo check --target wasm32-unknown-unknown`.
3. The server: a crate of its own in `server/`, with its own `Cargo.toml`. Do not turn the game into a cargo workspace: trunk builds the game's `Cargo.toml` as it is. The server is not WebAssembly. It builds on Linux and macOS, and on Windows only inside WSL. If it cannot be built on this computer, say so. Do not say it works without a run.
4. Test on one computer with the local runner the README describes, before anything is published. Two players are two browser pages.
5. One step at a time: first two players join and see each other, then the game's rules.

## 5. What you do not do

- Publish or upload a server. The person does that, with the README's steps.
- Copy SDK source into `src/`. The game depends on `vendor/summer-multiplayer-rust`.
- Change files under `vendor/summer-multiplayer-rust`.
