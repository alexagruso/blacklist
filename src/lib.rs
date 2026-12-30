#[allow(unused_imports)]
use avian2d::prelude::*;
use bevy::{
    animation::{AnimatedBy, AnimationTargetId, animated_field},
    app::PluginGroupBuilder,
    input::InputSystems,
    prelude::*,
};

use crate::{
    character::CharacterControllerPlugin,
    door::{DoorAssets, DoorPlugin},
    obstacle::{ObstacleAssets, ObstaclePlugin},
    player::{PlayerAssets, PlayerPlugin, TempFollowPlayerViewCone},
    precompute::CursorWorldPositionPlugin,
    view_cone::{ViewCone, ViewConePlugin},
};

pub mod character;
pub mod debug;
pub mod door;
pub mod obstacle;
pub mod player;
pub mod view_cone;

pub struct GamePlugins;

impl PluginGroup for GamePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(SpawnPlugin)
            .add(PlayerPlugin)
            .add(ObstaclePlugin)
            .add(CharacterControllerPlugin)
            .add(ViewConePlugin)
            .add(SurveillanceCameraPlugin)
            .add(GameSystemsPlugin)
            .add(CursorWorldPositionPlugin)
            .add(DoorPlugin)
    }
}

// TODO: find a home for all of this world generation code even if I have to label it debug
struct SpawnPlugin;

impl Plugin for SpawnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (spawn_camera, spawn_player, spawn_obstacles, spawn_door),
        );

        // NOTE: debug/testing stuff should be added here
    }
}

// TODO: there should be an active camera marker provided by bevy
#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct MainCamera;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera));
}

fn spawn_player(player_assets: Res<PlayerAssets>, mut commands: Commands) {
    commands.spawn(player_assets.into_bundle());
    commands.spawn((ViewCone::new(200.0, 45.0), TempFollowPlayerViewCone));
}

fn spawn_obstacles(obstacle_assets: Res<ObstacleAssets>, mut commands: Commands) {
    commands.spawn(obstacle_assets.into_bundle(vec2(250.0, 0.0), vec2(100.0, 500.0), 15.0));
    commands.spawn(obstacle_assets.into_bundle(vec2(-250.0, 0.0), vec2(100.0, 500.0), -15.0));

    for i in 0..10 {
        commands.spawn(obstacle_assets.into_bundle(
            vec2(0.0, 100.0 + i as f32 * 25.0),
            vec2(250.0, 10.0),
            i as f32 * 18.0,
        ));
    }

    commands.spawn(obstacle_assets.into_bundle(vec2(-50.0, -100.0), vec2(20.0, 100.0), 0.0));
    commands.spawn(obstacle_assets.into_bundle(vec2(50.0, -100.0), vec2(20.0, 100.0), 0.0));
}

fn spawn_door(door_assets: Res<DoorAssets>, mut commands: Commands) {
    commands.spawn(door_assets.into_bundle(vec2(0.0, -250.0), vec2(120.0, 20.0)));
}

// TODO: figure out a better name/location for this and move it out of here
/// Various plugins related to computations that are used often but only need to be performed once per frame
pub mod precompute {
    use bevy::{prelude::*, window::PrimaryWindow};

    use crate::{GameInputSystems, MainCamera};

    /// Contains `Some(Vec2)` if the cursor is contained in the window, and `None` otherwise.
    #[derive(Resource, Default, Deref, DerefMut)]
    pub struct CursorWorldPosition(Option<Vec2>);

    pub struct CursorWorldPositionPlugin;

    impl Plugin for CursorWorldPositionPlugin {
        fn build(&self, app: &mut App) {
            app.init_resource::<CursorWorldPosition>();
            app.add_systems(
                PreUpdate,
                update_cursor_world_position.in_set(GameInputSystems::Prepare),
            );
        }
    }

    fn update_cursor_world_position(
        camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
        window: Single<&Window, With<PrimaryWindow>>,
        mut cursor_world_position: ResMut<CursorWorldPosition>,
    ) {
        **cursor_world_position = None;

        let window_position = match window.cursor_position() {
            Some(position) => position,
            None => return,
        };

        let (camera, camera_transform) = camera.into_inner();
        let world_position = match camera.viewport_to_world_2d(camera_transform, window_position) {
            Ok(position) => position,
            _ => return,
        };

        **cursor_world_position = Some(world_position);
    }
}
// TODO: create a dedicated object/prefab module and move this there
#[derive(Component)]
struct SurveillanceCamera;

struct SurveillanceCameraPlugin;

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

    let entity = commands
        .spawn((
            name,
            Transform::default(),
            Mesh2d(meshes.add(Rectangle::new(75.0, 25.0))),
            MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 1.0))),
            animation_player,
            AnimationGraphHandle(graphs.add(graph)),
            SurveillanceCamera,
            children![ViewCone::new(100.0, 45.0)],
        ))
        .id();
    commands
        .entity(entity)
        .insert((target_id, AnimatedBy(entity)));
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameInputSystems {
    Prepare,
    Apply,
}

pub struct GameSystemsPlugin;

impl Plugin for GameSystemsPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            PreUpdate,
            (GameInputSystems::Prepare, GameInputSystems::Apply)
                .chain()
                .after(InputSystems),
        );
    }
}

#[derive(Component, Default)]
#[relationship_target(relationship = PartOfPrefab, linked_spawn)]
pub struct PrefabParts(Vec<Entity>);

#[derive(Component)]
#[relationship(relationship_target = PrefabParts)]
pub struct PartOfPrefab(pub Entity);
