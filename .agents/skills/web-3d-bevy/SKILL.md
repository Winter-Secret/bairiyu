---
name: web-3d-bevy
description: Make this Web Only game a 3D game with Bevy 0.20 on WebGPU (lights, shadows, materials, GLB models, UI text, sound). Use when the person asks for a 3D game, or for lights, shadows, models or a 3D camera. Has the steps to switch the game to Bevy, and the Bevy 0.20 names that differ from older tutorials. Read it before you write Bevy code.
---

# 3D with Bevy 0.20

The starter draws with plain `wgpu`. That is right for 2D and small games. For 3D use Bevy, a Rust game engine: it has lights, shadows, materials, models, UI and sound. The game is still Rust in `src/`, built by trunk and shown in the Web tab. Export and Publish do not change.

## Switch this game to Bevy

Do this once, before you write 3D code. These two copies are the one place where a shell command writes a file.

1. `cp .agents/skills/web-3d-bevy/Cargo.toml Cargo.toml`
2. `cp .agents/skills/web-3d-bevy/main.rs src/main.rs`
3. Leave `index.html`, `Trunk.toml` and `.cargo/config.toml` as they are.
4. Do not touch `Cargo.lock`. When `Cargo.toml` uses Bevy, Summer replaces it with the lock it tested for Bevy (a few hundred crates) and downloads those crates.
5. Tell the person once: the first Bevy build takes about 3 minutes. Later builds take 10 to 20 seconds.
6. Run `cargo check --target wasm32-unknown-unknown`. Then change `src/main.rs` into the person's game with apply_patch.

`main.rs` is a small 3D game that works: ground, sun with shadows, a player that moves, rings to collect, a HUD. The `web-wgpu-notes` skill does not apply after the switch.

All code in this file compiles with Bevy 0.20.1 for `wasm32-unknown-unknown`.

## The setup

- Bevy 0.20.1 with default features plus `webgpu`. wgpu 30. WebGPU only. Do not add the `webgl2` feature.
- Rust 1.97.1 or newer. The files were built with 1.99.1, trunk 0.22.1 and wasm-bindgen 0.2.130.
- `Cargo.toml` pins `wasm-bindgen` to the version of the tool that trunk runs. Keep the pin.
- `Cargo.lock` has the versions of Bevy's crates that these files were built and run with. Keep it: never delete it and never run `cargo update`.
- Check your code with `cargo check --target wasm32-unknown-unknown` after each change. It takes seconds.
- The first build takes about 3 minutes. Later builds take 10 to 20 seconds.
- The dev `.wasm` file is about 170 MB. This is normal. The release file is much smaller.

## Safari and WebKit

Safari and the WKWebView inside Summer on macOS use WebKit. WebKit's WGSL has no `texture_and_sampler_let`: a `let` may not hold a texture or a sampler. Bevy 0.20.1's own PBR shaders do that (bevyengine/bevy#26378), so Summer builds Bevy with a fixed `bevy_pbr` 0.20.1 that it ships with its Rust tools. You do nothing for that, and `Cargo.toml` stays as it is.

- Keep `bevy = { version = "=0.20.1", ... }` exactly. Another Bevy version is built without the fix, and its 3D view can be black in Safari.
- In your own WGSL shaders, do not put a texture or a sampler in a `let`. Write the name in the call: `textureSample(my_texture, my_sampler, uv)`.
- If the 3D view is black, read the page errors first. A line that starts with `Shader error:` or `WebGPU error:` tells you the cause. Summer's Web tab collects them; nothing in `index.html` is needed for that.
- A Bevy 2D scene or UI that shows while 3D is black is the sign of a shader that does not compile.

## Names that changed (old tutorial -> Bevy 0.20)

| Old | Bevy 0.20 |
| --- | --- |
| `PbrBundle`, `Camera3dBundle`, other bundles | Components in a tuple: `Mesh3d`, `MeshMaterial3d`, `Camera3d`, `Transform` |
| `SceneBundle`, `SceneRoot` | `WorldAssetRoot(handle)` |
| `shadows_enabled` on lights | `shadow_maps_enabled` |
| `AmbientLight` resource | `GlobalAmbientLight` resource. `AmbientLight` is now a component on a camera. |
| `Camera { hdr: true }` | The component `bevy::camera::Hdr` on the camera |
| `Msaa` resource | `Msaa` component on the camera |
| `BloomSettings` | `bevy::post_process::bloom::Bloom` |
| `time.delta_seconds()` | `time.delta_secs()`, `time.elapsed_secs()` |
| `Event` + `EventReader` + `EventWriter` + `add_event` | `#[derive(Message)]`, `MessageReader`, `MessageWriter`, `add_message`, `writer.write(..)` |
| `Trigger<E>` in observers | `On<E>` |
| `despawn_recursive()` | `despawn()` (it removes the children too) |
| `query.single()` returns the item | `query.single()` returns a `Result`. Use the `Single<..>` system parameter. |
| `NodeBundle`, `Style`, `TextBundle` | `Node { .. }`, `Text::new("..")`, `TextFont`, `TextColor` |
| `font_size: 22.0` | `font_size: FontSize::Px(22.0)` or `TextFont::from_font_size(22.0)` |
| `BorderRadius` component | The field `border_radius` of `Node` |
| `Button` + `Interaction` | `bevy::ui_widgets::Button` + an observer for `bevy::ui_widgets::Activate` |
| `Pointer<Click>` | `PointerClick` |
| `StateScoped` | `DespawnOnExit(state)` |
| `Color::rgb` | `Color::srgb`, `LinearRgba::rgb` (for emissive) |
| `KeyCode::W` | `KeyCode::KeyW`, with `Res<ButtonInput<KeyCode>>` |

## Required components

A component brings the components it needs. `Camera3d` brings `Camera`, `Transform` and the rest. `Mesh3d` brings `Transform`. Spawn only what you set.

```rust
#[derive(Component)]
#[require(Transform, Visibility)]
struct Door;
```

## Meshes, materials, lights, camera

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.5, 0.15),
            perceptual_roughness: 0.45,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 12_000.0, shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(-6.0, 10.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((PointLight { intensity: 100_000.0, shadow_maps_enabled: true, ..default() }, Transform::from_xyz(0.0, 3.0, 0.0)));
    commands.spawn((Camera3d::default(), Transform::from_xyz(0.0, 4.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y)));
}
```

- Shapes: `Cuboid::new(x, y, z)`, `Sphere::new(r)`, `Sphere::new(r).mesh().uv(48, 24)`, `Capsule3d::new(radius, length)`, `Cylinder::new(radius, height)`, `Torus::new(inner, outer)`, `Plane3d::default().mesh().size(x, z)`.
- A plain colour material: `materials.add(Color::srgb(0.5, 0.3, 0.1))`.
- A glow: `emissive: LinearRgba::rgb(4.0, 2.0, 0.5)`. Add `bevy::camera::Hdr` and `bevy::post_process::bloom::Bloom::NATURAL` to the camera for bloom.
- Sky colour: `ClearColor(color)` resource. Fog: `DistanceFog { color, falloff: FogFalloff::Linear { start, end }, ..default() }` on the camera.
- The sky colour is not tonemapped, but the fog is. So the fog needs a brighter colour to look the same (see `SKY` and `FOG` in `src/main.rs`).
- Shadow range: add `CascadeShadowConfigBuilder { maximum_distance: 60.0, ..default() }.build()` to the sun (`bevy::light::CascadeShadowConfigBuilder`).
- A normal map needs tangents: `Cuboid::new(..).mesh().build().with_generated_tangents().unwrap()`.

## Input

```rust
fn player_input(mut player: Single<&mut Transform, With<Player>>, keys: Res<ButtonInput<KeyCode>>, time: Res<Time>) {
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        player.translation.x += 6.0 * time.delta_secs();
    }
    if keys.just_pressed(KeyCode::Space) { /* jump */ }
}
```

- Mouse buttons: `Res<ButtonInput<MouseButton>>`. Mouse movement: `Res<bevy::input::mouse::AccumulatedMouseMotion>` (`.delta`).
- Mouse position: `window.cursor_position()` with `window: Single<&Window>`.
- Mouse point on the ground: `camera.viewport_to_world(camera_transform, cursor)` gives a `Result` with a ray. Then `ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))` and `ray.get_point(distance)`.
- Bevy reads keys from the canvas. `index.html` gives the canvas the focus. The person must click the game once if the keys do nothing.

## GLB models

Put the file in `assets/`. The path in code is the path inside `assets/`.

```rust
let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("model.glb"));
commands.spawn((WorldAssetRoot(scene), Transform::from_xyz(0.0, 0.0, 0.0)));
```

- `src/main.rs` has `spawn_glb()` for this. Set `GLB_MODEL` to try it.
- The model shows a moment after the start, when the file is loaded.
- Keep `meta_check: AssetMetaCheck::Never` in the `AssetPlugin`. Without it Bevy asks for a `.meta` file for each asset and gets 404 errors.

## HUD and UI

```rust
commands.spawn((
    Hud,
    Text::new("Score 0"),
    TextFont { font_size: FontSize::Px(22.0), ..default() },
    TextColor(Color::WHITE),
    Node { position_type: PositionType::Absolute, top: Val::Px(12.0), left: Val::Px(16.0), ..default() },
));

fn update_hud(mut hud: Single<&mut Text, With<Hud>>, score: Res<Score>) {
    hud.0 = format!("Score {}", score.0);
}
```

- UI needs no extra camera. It draws on top of the 3D camera.
- Layout: `Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }`. Colour: `BackgroundColor(color)`.
- Children: `children![ (Text::new("a")), (Text::new("b")) ]` in the spawn tuple, or `ChildOf(parent)` on the child.
- Button: spawn `(bevy::ui_widgets::Button, Node { .. }, BackgroundColor(..), children![Text::new("Play")])`, then `.observe(|_: On<bevy::ui_widgets::Activate>| { .. })`.
- A click on any UI node or mesh: `.observe(|event: On<PointerClick>| { .. })`. The entity is `event.entity`.
- 2D: `Camera2d`, `Sprite::from_image(handle)`, `Sprite::from_color(color, size)`, `Text2d::new("..")`. Two cameras need a different `Camera { order, ..default() }`.

## Messages, events, states, timers

```rust
#[derive(Message)]
struct Scored(u32);                      // app.add_message::<Scored>()
fn send(mut writer: MessageWriter<Scored>) { writer.write(Scored(1)); }
fn read(mut reader: MessageReader<Scored>) { for scored in reader.read() { info!("{}", scored.0); } }

#[derive(Event)]
struct Explode;                          // commands.trigger(Explode); app.add_observer(on_explode)
fn on_explode(_event: On<Explode>) {}

#[derive(EntityEvent)]
struct Hit { entity: Entity, damage: f32 }   // commands.trigger(Hit { entity, damage: 1.0 })
fn on_hit(event: On<Hit>, mut enemies: Query<&mut Enemy>) { /* event.entity, event.damage */ }

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum Screen { #[default] Menu, Playing }     // app.init_state::<Screen>()
// .add_systems(OnEnter(Screen::Playing), start)
// .add_systems(Update, rules.run_if(in_state(Screen::Playing)))
// next: ResMut<NextState<Screen>>  ->  next.set(Screen::Playing)
// DespawnOnExit(Screen::Playing) on an entity removes it when the state ends.

#[derive(Resource)]
struct SpawnTimer(Timer);                // Timer::from_seconds(1.0, TimerMode::Repeating)
fn tick(mut timer: ResMut<SpawnTimer>, time: Res<Time>) {
    if timer.0.tick(time.delta()).just_finished() { /* once per second */ }
}
```

- Remove an entity: `commands.entity(entity).despawn()`.
- Stop the app: `MessageWriter<AppExit>` and `exit.write(AppExit::Success)`.
- Sound: `commands.spawn((AudioPlayer::new(asset_server.load("hit.ogg")), PlaybackSettings::DESPAWN))`. It compiles. It was not tested in the browser. Browsers play sound only after a click or a key press.

## Web limits

- No threads and no files. Do not use `std::fs`, `std::thread` or `std::time::Instant`. Use `Res<Time>`, or `bevy::platform::time::Instant`.
- Load all data with the `AssetServer` from `assets/`.
- A panic stops the game. Bevy writes it with `console.error`, so it is in the page errors.
- Bevy writes its ERROR lines with `console.log`. Summer's Web tab copies them into the page error list.
- No physics engine is built in. Simple distance or box checks in `game_rules()` are enough for small games. A physics crate was not tested with this starter.
- Random numbers: the `rand` crate needs extra setup for the web and was not tested here. A small own random function with a seed from `time.elapsed_secs()` works.
