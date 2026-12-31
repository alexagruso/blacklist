use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    GameInputSystems, MainCamera,
    character::{CharacterController, Turn},
    precompute::CursorWorldPosition,
    prefabs::{
        Prefab,
        player::aiming::{Aiming, AimingPlugin, AimingZoomConfig},
        prefab_plugin,
    },
};

pub mod aiming;

const PLAYER_COLOR: Color = Color::srgb(0.25, 0.6, 0.75);

#[derive(Component)]
#[require(CharacterController)]
pub struct Player {
    pub movement_speed: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            movement_speed: 300.0,
        }
    }
}

impl Prefab for Player {
    type Assets = PlayerAssets;

    fn into_bundle(&self, assets: &Self::Assets) -> impl Bundle {
        (
            Collider::capsule(25.0, 50.0),
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
        )
    }
}

#[derive(Resource)]
pub struct PlayerAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for PlayerAssets {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world.add_asset(Capsule2d::new(25.0, 50.0)),
            material: world.add_asset(PLAYER_COLOR),
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(prefab_plugin::<Player>)
            .add_systems(
                PreUpdate,
                (player_keyboard_input, player_mouse_rotation).in_set(GameInputSystems::Apply),
            )
            .add_systems(Update, player_camera);

        app.init_resource::<AimingZoomConfig>();
        app.add_plugins(AimingPlugin);
    }
}

fn player_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&Player, &mut CharacterController)>,
) {
    let (player, mut character_controller) = player
        .single_mut()
        .expect("there should never be multiple player entities");
    let mut velocity = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyA) {
        velocity.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        velocity.x += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyW) {
        velocity.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        velocity.y -= 1.0;
    }

    let velocity = velocity.normalize_or_zero() * player.movement_speed;
    character_controller.velocity = velocity;
}

fn player_mouse_rotation(
    cursor_world_position: Res<CursorWorldPosition>,
    player: Single<(&Transform, &mut CharacterController), With<Player>>,
) {
    let Some(cursor_position) = **cursor_world_position else {
        return;
    };

    let (player_transform, mut controller) = player.into_inner();
    if let Ok(direction) = Dir2::new(cursor_position - player_transform.translation.xy()) {
        controller.turn = Turn::Face(direction);
    }
}

/// Performs the following modifications to the camera:
///
/// - Copies the player's translation to the camera's translation
/// - Applies the aiming effect if the player is aiming
fn player_camera(
    zoom_config: Res<AimingZoomConfig>,
    time: Res<Time>,
    player: Single<(&Transform, Has<Aiming>), With<Player>>,
    camera: Single<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Player>)>,
    mut zoom_progress: Local<f32>,
) {
    let (player_transform, is_aiming) = player.into_inner();
    let (mut camera_transform, mut projection) = camera.into_inner();

    camera_transform.translation = player_transform.translation;

    let Projection::Orthographic(projection) = projection.as_mut() else {
        return;
    };

    let delta = time.delta_secs();
    let step = if is_aiming {
        delta / zoom_config.in_time_secs
    } else {
        -delta / zoom_config.out_time_secs
    };
    *zoom_progress = (*zoom_progress + step).clamp(0.0, 1.0);

    let zoom = EasingCurve::new(1.0, 1.0 - zoom_config.scale_modifier, EaseFunction::Linear);
    projection.scale = zoom.sample_clamped(*zoom_progress);
}
