---
name: web-game-loop-and-input
description: The frame loop, timing, keyboard, mouse and touch input of a Web Only game (Rust + WebGPU in the browser). Use when you add game rules, movement, controls or anything that runs every frame.
---

# Game loop and input

## The loop

`src/main.rs` has one loop: `main()` asks the browser for a frame (`requestAnimationFrame`), and each frame calls `game.update(dt)` then `game.draw(time)`.

- `dt` is seconds since the last frame, clamped to 0.1. Multiply every speed by `dt`.
- Put rules in `update`, rendering in `draw`. Keep `draw` free of game rules.
- For physics that must be stable, step with a fixed time (for example 1/60 s) inside `update`, and carry the rest of `dt` to the next frame.
- A tab in the background gets no frames. The clamp on `dt` stops a jump when it comes back.

## Keyboard

The starter keeps the keys that are down in a `HashSet<String>` of `KeyboardEvent.code()` values: `"KeyW"`, `"ArrowLeft"`, `"Space"`. Codes are the same on every keyboard layout. Read them in `update`:

```rust
if self.keys.borrow().contains("Space") { /* jump */ }
```

For "pressed this frame", keep last frame's set and compare.

## Mouse and touch

Add the event types to the `web-sys` features in `Cargo.toml` (`MouseEvent`, `PointerEvent`, `TouchEvent`, `WheelEvent`). Listen on the canvas the same way the starter listens for keys:

```rust
let on_down = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
    // e.offset_x(), e.offset_y() are CSS pixels inside the canvas.
});
canvas.add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref()).unwrap();
on_down.forget();
```

- Pointer events cover mouse, pen and touch. Use them first.
- Multiply CSS pixels by `window.device_pixel_ratio()` to get canvas pixels.
- For touch games set `touch-action: none` on the canvas in `index.html`, or the page scrolls.

## Shared state

Event closures and the frame closure both need the state. Use `Rc<RefCell<..>>` as the starter does. Never hold a `borrow_mut()` across an `.await`.
