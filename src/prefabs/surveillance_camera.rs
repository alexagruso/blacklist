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

const SURVEILLANCE_CAMERA_COLOR: Color = Color::srgb(0.4, 0.4, 0.3);
const SURVEILLANCE_CAMERA_SEARCHING_COLOR: Color = Color::srgb(0.3, 0.4, 0.65);
// const SURVEILLANCE_CAMERA_CAUGHT_COLOR: Color = Color::srgb(0.8, 0.3, 0.2);

#[derive(Component)]
pub struct SurveillanceCamera {
    start_offset: f32,
    end_offset: f32,
    turn_secs: f32,
    pause_secs: f32,
}

impl Default for SurveillanceCamera {
    fn default() -> Self {
        Self {
            start_offset: FRAC_PI_2,
            end_offset: -FRAC_PI_2,
            turn_secs: 4.0,
            pause_secs: 2.5,
        }
    }
}

impl Prefab for SurveillanceCamera {
    type Assets = SurveillanceCameraAssets;

    fn into_bundle(&self, assets: &Self::Assets) -> impl Bundle {
        (
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
            children![ViewCone::new(
                100.0,
                45.0,
                SURVEILLANCE_CAMERA_SEARCHING_COLOR
            )],
        )
    }
}

#[derive(Resource)]
pub struct SurveillanceCameraAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for SurveillanceCameraAssets {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world.add_asset(Rectangle::new(75.0, 25.0)),
            material: world.add_asset(SURVEILLANCE_CAMERA_COLOR),
        }
    }
}

pub struct SurveillanceCameraPlugin;

impl Plugin for SurveillanceCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(prefab_plugin::<SurveillanceCamera>)
            .add_systems(PostUpdate, create_surveillance_camera_animation);
    }
}

fn create_surveillance_camera_animation(
    mut surveillance_cameras: Query<
        (Entity, &SurveillanceCamera, &mut Transform),
        Added<SurveillanceCamera>,
    >,
    mut clips: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut commands: Commands,
) {
    for (surveillance_camera_id, surveillance_camera, mut transform) in &mut surveillance_cameras {
        let name = Name::new(format!(
            "surveillance camera animation {surveillance_camera_id}"
        ));
        let target_id = AnimationTargetId::from_name(&name);

        let start = transform.rotation * Quat::from_rotation_z(surveillance_camera.start_offset);
        let end = transform.rotation * Quat::from_rotation_z(surveillance_camera.end_offset);
        let turn_secs = surveillance_camera.turn_secs;
        let pause_secs = surveillance_camera.pause_secs;

        let Ok(angle_curve) = AnimatableKeyframeCurve::new([
            (0.0, start),
            (turn_secs, end),
            (turn_secs + pause_secs, end),
            (2.0 * turn_secs + pause_secs, start),
            (2.0 * turn_secs + 2.0 * pause_secs, start),
        ]) else {
            warn!("surveillance camera {surveillance_camera_id} has invalid timings");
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

        commands.entity(surveillance_camera_id).insert((
            name,
            target_id,
            AnimationGraphHandle(graphs.add(graph)),
            animation_player,
            AnimatedBy(surveillance_camera_id),
        ));
        transform.rotation = start;
    }
}
