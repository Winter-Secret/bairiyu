//! Summer Web Only game: Bevy 0.20 drawn with WebGPU in the browser.
//! Move the orange capsule with WASD or the arrow keys and collect the gold rings.
//!
//! Where things are:
//!   main()           the app: window, plugins, systems.
//!   setup_world()    ground, shapes, sun, sky colour, camera, HUD.
//!   player_input()   reads the keys and moves the player.
//!   game_rules()     GAME RULES GO HERE (score, win, lose, spawn, collide).
//!   spawn_glb()      loads a GLB model from `assets/`.
//! Split this file into modules under `src/` when it grows.
//! Bevy 0.20 differs from older tutorials: read `.agents/skills/web-3d-bevy/SKILL.md` first.

use bevy::asset::AssetMetaCheck;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

/// Sky colour.
const SKY: Color = Color::srgb(0.53, 0.75, 0.96);
/// Fog colour. On the screen it looks like SKY (tonemapping makes it darker), so the far ground fades into the sky.
const FOG: Color = Color::srgb(0.69, 0.93, 1.16);
/// To show a model: put the file in `assets/` (for example `assets/model.glb`) and set `Some("model.glb")`.
const GLB_MODEL: Option<&str> = None;
const PLAYER_SPEED: f32 = 6.0;
/// The player stays inside this square (half of its side, in meters).
const ARENA: f32 = 12.0;
/// Where the camera is, seen from the player.
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 3.6, 9.5);

#[derive(Component)]
struct Player;

/// Turns the entity around the Y axis, in radians per second.
#[derive(Component)]
struct Spin(f32);

/// A ring the player collects.
#[derive(Component)]
struct Pickup;

/// The text at the top left.
#[derive(Component)]
struct Hud;

#[derive(Resource, Default)]
struct Score(u32);

fn main() {
    App::new()
        .insert_resource(ClearColor(SKY))
        // Soft blue light from the sky, so shadows are not black.
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.7, 0.82, 1.0),
            brightness: 380.0,
            ..default()
        })
        .init_resource::<Score>()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Summer web game".into(),
                        // The canvas in index.html. It fills the page.
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        // Keys like the arrows and Space do not scroll the page.
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // No `.meta` file requests: they only give 404 errors on the web.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_systems(Startup, setup_world)
        .add_systems(Update, (player_input, game_rules, follow_player, spin, update_hud).chain())
        .run();
}

/// Builds the scene once, at the start.
fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    // Ground.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(300.0, 300.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.27, 0.55, 0.25),
            perceptual_roughness: 0.95,
            ..default()
        })),
    ));

    // Player.
    commands.spawn((
        Player,
        Mesh3d(meshes.add(Capsule3d::new(0.45, 0.9))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.5, 0.15),
            perceptual_roughness: 0.45,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.9, 3.0),
    ));

    // A few PBR shapes: metal sphere, glossy torus, matte cylinder, stone blocks.
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.0).mesh().uv(48, 24))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.95, 1.0),
            metallic: 0.9,
            perceptual_roughness: 0.25,
            ..default()
        })),
        Transform::from_xyz(-4.0, 1.0, -2.0),
    ));
    commands.spawn((
        Spin(0.8),
        Mesh3d(meshes.add(Torus::new(0.45, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.5, 1.0),
            perceptual_roughness: 0.2,
            ..default()
        })),
        Transform::from_xyz(4.0, 1.6, -2.0).with_rotation(Quat::from_rotation_x(1.2)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.6, 2.4))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.85, 0.25, 0.3),
            perceptual_roughness: 0.6,
            ..default()
        })),
        Transform::from_xyz(0.0, 1.2, -5.0),
    ));
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.7, 0.66),
        perceptual_roughness: 0.85,
        ..default()
    });
    let block = meshes.add(Cuboid::new(1.4, 1.4, 1.4));
    for (x, z, turn) in [(-7.0, -6.0, 0.3), (7.5, -5.5, 1.0), (-8.0, 4.0, 0.6), (8.0, 5.0, 0.1)] {
        commands.spawn((
            Mesh3d(block.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(x, 0.7, z).with_rotation(Quat::from_rotation_y(turn)),
        ));
    }

    // Gold rings to collect.
    let ring = meshes.add(Torus::new(0.22, 0.4));
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.78, 0.2),
        metallic: 0.8,
        perceptual_roughness: 0.3,
        emissive: LinearRgba::rgb(0.25, 0.16, 0.0),
        ..default()
    });
    for (x, z) in [(-3.0, 4.0), (3.0, 5.0), (6.0, 0.5), (-6.0, 0.0), (0.0, -2.0)] {
        commands.spawn((
            Pickup,
            Spin(2.5),
            Mesh3d(ring.clone()),
            MeshMaterial3d(gold.clone()),
            Transform::from_xyz(x, 0.8, z).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // A model from `assets/`, when GLB_MODEL is set.
    if let Some(file) = GLB_MODEL {
        spawn_glb(&mut commands, &asset_server, file, Transform::from_xyz(2.5, 0.0, 1.5));
    }

    // Sun with shadows. The cascade settings keep the shadows sharp near the camera.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            maximum_distance: 60.0,
            first_cascade_far_bound: 14.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-6.0, 10.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Camera. The fog hides the far edge of the ground.
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 0.9, 3.0) + CAMERA_OFFSET).looking_at(Vec3::new(0.0, 1.2, 0.0), Vec3::Y),
        DistanceFog {
            color: FOG,
            falloff: FogFalloff::Linear { start: 30.0, end: 140.0 },
            ..default()
        },
    ));

    // HUD: UI text on top of the 3D view.
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: FontSize::Px(22.0), ..default() },
        TextColor(Color::WHITE),
        TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.6) },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(16.0),
            ..default()
        },
    ));
}

/// Loads a GLB (or glTF) file from `assets/` and puts its first scene in the world.
/// `file` is the path inside `assets/`, for example "model.glb" or "models/tree.glb".
fn spawn_glb(commands: &mut Commands, asset_server: &AssetServer, file: &str, transform: Transform) -> Entity {
    let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(file.to_owned()));
    commands.spawn((WorldAssetRoot(scene), transform)).id()
}

/// Moves the player with WASD or the arrow keys.
fn player_input(
    mut player: Single<&mut Transform, With<Player>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        direction.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        direction.z += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    player.translation += direction.normalize_or_zero() * PLAYER_SPEED * time.delta_secs();
    player.translation.x = player.translation.x.clamp(-ARENA, ARENA);
    player.translation.z = player.translation.z.clamp(-ARENA, ARENA);
}

/// GAME RULES GO HERE.
/// This is the place for score, win and lose, timers, spawning and collisions.
/// The rule now: the player collects a ring when it is near, and the score goes up.
fn game_rules(
    mut commands: Commands,
    player: Single<&Transform, With<Player>>,
    pickups: Query<(Entity, &Transform), With<Pickup>>,
    mut score: ResMut<Score>,
) {
    for (entity, transform) in &pickups {
        if transform.translation.distance(player.translation) < 1.1 {
            commands.entity(entity).despawn();
            score.0 += 1;
        }
    }
}

/// The camera follows the player from behind and above.
fn follow_player(
    player: Single<&Transform, With<Player>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
    time: Res<Time>,
) {
    let target = player.translation + CAMERA_OFFSET;
    let step = (4.0 * time.delta_secs()).min(1.0);
    camera.translation = camera.translation.lerp(target, step);
}

fn spin(mut spinning: Query<(&mut Transform, &Spin)>, time: Res<Time>) {
    for (mut transform, spin) in &mut spinning {
        transform.rotate_y(spin.0 * time.delta_secs());
    }
}

fn update_hud(mut hud: Single<&mut Text, With<Hud>>, score: Res<Score>, pickups: Query<(), With<Pickup>>) {
    let left = pickups.iter().count();
    let line = if left == 0 {
        format!("Rings: {}   All rings collected!", score.0)
    } else {
        format!("Rings: {}   Move: WASD or arrow keys", score.0)
    };
    if hud.0 != line {
        hud.0 = line;
    }
}
