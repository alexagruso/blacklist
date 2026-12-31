#[allow(unused_imports)]
use avian2d::prelude::*;
use bevy::{app::PluginGroupBuilder, input::InputSystems, prelude::*};

use crate::{
    character::CharacterControllerPlugin,
    precompute::CursorWorldPositionPlugin,
    prefabs::{PrefabPlugins, door::DoorAssets, obstacle::ObstacleAssets, player::PlayerAssets},
    view_cone::{ViewCone, ViewConePlugin},
};

pub mod character;
pub mod debug;
pub mod prefabs;
pub mod view_cone;

pub struct GamePlugins;

impl PluginGroup for GamePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(SpawnPlugin)
            .add(CharacterControllerPlugin)
            .add(ViewConePlugin)
            .add(GameSystemsPlugin)
            .add(CursorWorldPositionPlugin)
            .add_group(PrefabPlugins)
    }
}

// TODO: find a home for all of this world generation code even if I have to label it debug
struct SpawnPlugin;

impl Plugin for SpawnPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Gravity::ZERO).add_systems(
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
    commands.spawn((
        player_assets.into_bundle(),
        children![ViewCone::new(
            200.0,
            45.0,
            Color::srgba(1.0, 1.0, 1.0, 0.5).into()
        )],
    ));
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

pub mod helpers {
    use avian2d::prelude::*;
    use bevy::prelude::*;

    pub fn convex_hull_from_mesh(mesh: &Mesh) -> Option<Collider> {
        let vertices: Vec<Vec2> = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)?
            .as_float3()?
            .iter()
            .map(|&[x, y, _]| vec2(x, y))
            .collect();
        Collider::convex_hull(&vertices)
    }
}
