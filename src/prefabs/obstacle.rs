use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    GameLayer,
    prefabs::{Prefab, prefab_plugin},
};

const OBSTACLE_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);

#[derive(Component)]
pub struct Obstacle;

impl Obstacle {
    /// Helper function for more concisely setting transform values
    pub fn create_transform(position: Vec2, size: Vec2, rotation: f32) -> Transform {
        Transform::from_translation(position.extend(0.0))
            .with_scale(size.extend(1.0))
            .with_rotation(Quat::from_rotation_z(rotation.to_radians()))
    }
}

impl Prefab for Obstacle {
    type Assets = ObstacleAssets;

    fn into_bundle(&self, assets: &Self::Assets) -> impl Bundle {
        (
            RigidBody::Static,
            Collider::rectangle(1.0, 1.0),
            GameLayer::opaque(),
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
        )
    }
}

#[derive(Resource)]
pub struct ObstacleAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for ObstacleAssets {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world.add_asset(Rectangle::new(1.0, 1.0)),
            material: world.add_asset(OBSTACLE_COLOR),
        }
    }
}

pub struct ObstaclePlugin;

impl Plugin for ObstaclePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(prefab_plugin::<Obstacle>);
    }
}
