// TODO: rename to CctvCamera

use bevy::{
    animation::{AnimatedBy, AnimationTargetId, animated_field},
    prelude::*,
};

use crate::view_cone::ViewCone;

#[derive(Component)]
pub struct SurveillanceCamera;

pub struct SurveillanceCameraPlugin;

impl Plugin for SurveillanceCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, surveillance_camera_animation_setup);
    }
}

fn surveillance_camera_animation_setup(
    mut clips: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
) {
    let name = Name::new("surveillance_camera_rotation");
    let target_id = AnimationTargetId::from_name(&name);

    let start = Quat::from_rotation_z(0.0);
    let end = Quat::from_rotation_z(90.0_f32.to_radians());
    let turn_duration = 2.0;
    let pause_duration = 1.5;

    let angle_curve = AnimatableKeyframeCurve::new([
        (0.0, start),
        (turn_duration, end),
        (turn_duration + pause_duration, end),
        (2.0 * turn_duration + pause_duration, start),
        (2.0 * turn_duration + 2.0 * pause_duration, start),
    ])
    .unwrap();

    let mut clip = AnimationClip::default();
    clip.add_curve_to_target(
        target_id,
        AnimatableCurve::new(animated_field!(Transform::rotation), angle_curve),
    );

    let (graph, node) = AnimationGraph::from_clip(clips.add(clip));
    let mut animation_player = AnimationPlayer::default();
    animation_player.play(node).repeat();

    // TODO: move this to the spawn plugin
    let entity = commands
        .spawn((
            name,
            Transform::default(),
            Mesh2d(meshes.add(Rectangle::new(75.0, 25.0))),
            MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 1.0))),
            animation_player,
            AnimationGraphHandle(graphs.add(graph)),
            SurveillanceCamera,
            children![ViewCone::new(
                100.0,
                45.0,
                Color::srgba(0.9, 0.3, 0.25, 0.5).into()
            )],
        ))
        .id();
    commands
        .entity(entity)
        .insert((target_id, AnimatedBy(entity)));
}
