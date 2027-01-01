// TODO: rename to CctvCamera

use std::f32::consts::FRAC_PI_2;

use bevy::{
    animation::{AnimatedBy, AnimationTargetId, animated_field},
    prelude::*,
};

use crate::{
    prefabs::{Prefab, prefab_plugin},
    view_cone::ViewCone,
};

const CCTV_CAMERA_COLOR: Color = Color::srgb(0.4, 0.4, 0.3);
const CCTV_CAMERA_SEARCH_COLOR: Color = Color::srgb(0.3, 0.4, 0.65);
// const CCTV_CAMERA_CAUGHT_COLOR: Color = Color::srgb(0.8, 0.3, 0.2);

#[derive(Component)]
pub struct CctvCamera {
    start_offset: f32,
    end_offset: f32,
    turn_secs: f32,
    pause_secs: f32,
}

impl Default for CctvCamera {
    fn default() -> Self {
        Self {
            start_offset: FRAC_PI_2,
            end_offset: -FRAC_PI_2,
            turn_secs: 4.0,
            pause_secs: 2.5,
        }
    }
}

impl Prefab for CctvCamera {
    type Assets = CctvCameraAssets;

    fn into_bundle(&self, assets: &Self::Assets) -> impl Bundle {
        (
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
            children![ViewCone::new(100.0, 45.0, CCTV_CAMERA_SEARCH_COLOR)],
        )
    }
}

#[derive(Resource)]
pub struct CctvCameraAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for CctvCameraAssets {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world.add_asset(Rectangle::new(75.0, 25.0)),
            material: world.add_asset(CCTV_CAMERA_COLOR),
        }
    }
}

pub struct CctvCameraPlugin;

impl Plugin for CctvCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(prefab_plugin::<CctvCamera>)
            .add_systems(PostUpdate, create_cctv_camera_animation);
    }
}

fn create_cctv_camera_animation(
    mut cctv_cameras: Query<(Entity, &CctvCamera, &mut Transform), Added<CctvCamera>>,
    mut clips: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut commands: Commands,
) {
    for (cctv_camera_id, cctv_camera, mut transform) in &mut cctv_cameras {
        let name = Name::new(format!("cctv camera animation {cctv_camera_id}"));
        let target_id = AnimationTargetId::from_name(&name);

        let start = transform.rotation * Quat::from_rotation_z(cctv_camera.start_offset);
        let end = transform.rotation * Quat::from_rotation_z(cctv_camera.end_offset);
        let turn_secs = cctv_camera.turn_secs;
        let pause_secs = cctv_camera.pause_secs;

        let Ok(angle_curve) = AnimatableKeyframeCurve::new([
            (0.0, start),
            (turn_secs, end),
            (turn_secs + pause_secs, end),
            (2.0 * turn_secs + pause_secs, start),
            (2.0 * turn_secs + 2.0 * pause_secs, start),
        ]) else {
            warn!("cctv camera {cctv_camera_id} has invalid timings");
            continue;
        };

        let mut clip = AnimationClip::default();
        clip.add_curve_to_target(
            target_id,
            AnimatableCurve::new(animated_field!(Transform::rotation), angle_curve),
        );

        let (graph, node) = AnimationGraph::from_clip(clips.add(clip));
        let mut animation_player = AnimationPlayer::default();
        animation_player.play(node).repeat();

        commands.entity(cctv_camera_id).insert((
            name,
            target_id,
            AnimationGraphHandle(graphs.add(graph)),
            animation_player,
            AnimatedBy(cctv_camera_id),
        ));
        transform.rotation = start;
    }
}
