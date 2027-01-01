use avian2d::prelude::*;
use bevy::{app::PluginGroupBuilder, input::InputSystems, prelude::*};

use crate::{
    character::CharacterControllerPlugin,
    nav_grid::NavGridPlugin,
    precompute::CursorWorldPositionPlugin,
    prefabs::{
        PrefabPlugins, door::Door, enemy::Enemy, obstacle::Obstacle, player::Player,
        surveillance_camera::SurveillanceCamera,
    },
    view_cone::ViewConePlugin,
};

pub mod character;
pub mod debug;
pub mod nav_grid;
pub mod prefabs;
pub mod view_cone;

pub struct GamePlugins;

impl PluginGroup for GamePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(SpawnPlugin)
            .add(CharacterControllerPlugin)
            .add(ViewConePlugin)
            .add(NavGridPlugin)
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
            (
                spawn_camera,
                spawn_player,
                spawn_obstacles,
                spawn_door,
                spawn_enemy,
                spawn_surveillance_camera,
            ),
        );
    }
}

#[derive(Component)]
#[component(storage = "SparseSet")]
pub struct MainCamera;

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera));
}

fn spawn_player(mut commands: Commands) {
    commands.spawn(Player::default());
}

fn spawn_obstacles(mut commands: Commands) {
    commands.spawn((
        Obstacle,
        Obstacle::create_transform(vec2(250.0, 0.0), vec2(100.0, 500.0), 15.0),
    ));
    commands.spawn((
        Obstacle,
        Obstacle::create_transform(vec2(-250.0, 0.0), vec2(100.0, 500.0), -15.0),
    ));

    commands.spawn((
        Obstacle,
        Obstacle::create_transform(vec2(-50.0, -100.0), vec2(20.0, 100.0), 0.0),
    ));
    commands.spawn((
        Obstacle,
        Obstacle::create_transform(vec2(50.0, -100.0), vec2(20.0, 100.0), 0.0),
    ));
}

fn spawn_door(mut commands: Commands) {
    commands.spawn((
        Door,
        Transform::from_xyz(0.0, -250.0, 0.0).with_scale(vec3(120.0, 20.0, 1.0)),
    ));
}

fn spawn_enemy(mut commands: Commands) {
    commands.spawn((
        Enemy::default(),
        Transform::from_translation(vec2(500.0, 100.0).extend(0.0))
            .with_scale(vec2(25.0, 25.0).extend(1.0)),
    ));
}

fn spawn_surveillance_camera(mut commands: Commands) {
    commands.spawn(SurveillanceCamera::default());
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

#[derive(PhysicsLayer, Default)]
pub enum GameLayer {
    #[default]
    Default,
    BlocksSight,
}

impl GameLayer {
    pub fn opaque() -> CollisionLayers {
        CollisionLayers::new([Self::Default, Self::BlocksSight], LayerMask::ALL)
    }
}
