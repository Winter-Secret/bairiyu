---
name: web-publish
description: Prepare a Web Only ZIP for native agent upload or publish it in Studio. Use when the person asks to export, publish, ship, share, go live, or to make a build others can play.
---

# Export and publish a Web Only game

A Web Only game is published as a **web build** on summer.games. It is not a Godot export: do not use the export tools or the summer.games pack for it.

## 1. Check it works

`cargo check --target wasm32-unknown-unknown` has no errors, and the Web tab shows the game.

## 2. Upload from editor chat

Use the release ZIP the person selected, or make it with **⋯ > Export for web**. Follow the summer-build-upload skill. Pass the ZIP's project path (normally `res://.web/game-web.zip`) and `platform: "web"` to the native UploadGameBuild preview. The ready upload is a Web release candidate.

### Manual Studio flow

When the person wants to publish through the UI, press Publish in Summer's top bar:

1. Studio's upload page opens at once. The button says Publishing while Summer makes the release build. The first build takes a few minutes.
2. The page gets the build when it is ready. The game's picture is the first cover.
3. The person sets the title and presses the page's button. Only the person publishes: do not press it for them.

A game that this folder published before gets a new version, not a new game.

If the page says the release build failed, run `cargo check --target wasm32-unknown-unknown`, fix the errors, and ask the person to press Publish again.

Export for web in the ⋯ menu makes the same build and only writes `.web/game-web.zip`. It does not open Studio and it does not publish. Use it when the person wants the file.

## 3. By hand

Use these steps only when the Publish button cannot be used.

Build:

```
trunk build --release --public-url ./ --dist .web/release
```

- `--public-url ./` makes every path relative. The store needs that.
- `--dist .web/release` keeps the dev server's `.web/dist` as it is.
- The build is `index.html`, one `.js`, one `.wasm`, and `assets/`. A release `.wasm` is several times smaller than the dev one.

Zip. The zip has `index.html` at its root, not inside a folder. Leave the `.import` files out.

- macOS and Linux: `cd .web/release && zip -r ../game-web.zip . -x "*.import" -x ".trunk-lock"`
- Windows: `tar -a -c -f .web\game-web.zip -C .web\release .` (Compress-Archive in old PowerShell writes paths the store refuses).

Limits: 500 MB for the zip, 2000 files, 200 MB for one file.

Upload the finished ZIP from editor chat as in step 2. To create a new store listing or publish through Studio, open /studio/upload or the game's page under /studio/store and choose the Web build.

## 4. After it is live

Open the play link and check the game runs there. A browser without WebGPU uses the WebGL 2 fallback.
