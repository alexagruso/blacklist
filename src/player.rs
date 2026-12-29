use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    GameInputSystems, MainCamera,
    character::CharacterController,
    player::aiming::{Aiming, AimingPlugin, AimingZoomConfig},
    precompute::CursorWorldPosition,
};

pub mod aiming;

#[derive(Component)]
pub struct Player {
    pub movement_speed: f32,
    pub rotation_speed: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            movement_speed: 300.0,
            rotation_speed: 180.0,
        }
    }
}

#[derive(Resource)]
pub struct PlayerAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl PlayerAssets {
    pub fn into_bundle(&self) -> impl Bundle {
        (
            Player::default(),
            CharacterController::default(),
            RigidBody::Kinematic,
            Collider::capsule(25.0, 50.0),
            Mesh2d(self.mesh.clone()),
            MeshMaterial2d(self.material.clone()),
        )
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        // This must run in `PreStartup` so that the player asset resource is available
        app.add_systems(PreStartup, player_setup)
            .add_systems(
                PreUpdate,
                (player_keyboard_input, player_mouse_rotation).in_set(GameInputSystems::Apply),
            )
            .add_systems(Update, player_camera)
            // TODO: get rid of this
            .add_systems(Update, temp_follow_player);

        app.init_resource::<AimingZoomConfig>();
        app.add_plugins(AimingPlugin);
    }
}

fn player_setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(PlayerAssets {
        mesh: meshes.add(Capsule2d::new(25.0, 50.0)),
        material: materials.add(Color::srgb(0.25, 0.9, 0.35)),
    });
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

    let velocity =
        vec2(velocity.x as f32, velocity.y as f32).normalize_or_zero() * player.movement_speed;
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
    let cursor_direction = cursor_position - player_transform.translation.xy();
    let cursor_angle = cursor_direction.y.atan2(cursor_direction.x);
    controller.rotation = cursor_angle;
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

#[derive(Component)]
pub struct TempFollowPlayerViewCone;

fn temp_follow_player(
    player: Query<&Transform, With<Player>>,
    mut view_cone: Query<&mut Transform, (With<TempFollowPlayerViewCone>, Without<Player>)>,
) -> Result {
    let mut view_cone_transform = view_cone.single_mut()?;
    let player_transform = player.single()?;

    *view_cone_transform = *player_transform;
    view_cone_transform.rotate_z(-90.0_f32.to_radians());

    Ok(())
}
