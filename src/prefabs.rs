use bevy::{app::PluginGroupBuilder, prelude::*};

use crate::prefabs::{
    door::DoorPlugin, enemy::EnemyPlugin, obstacle::ObstaclePlugin, player::PlayerPlugin,
    surveillance_camera::SurveillanceCameraPlugin,
};

pub mod door;
pub mod enemy;
pub mod obstacle;
pub mod player;
pub mod surveillance_camera;

pub struct PrefabPlugins;

impl PluginGroup for PrefabPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(DoorPlugin)
            .add(PlayerPlugin)
            .add(ObstaclePlugin)
            .add(SurveillanceCameraPlugin)
            .add(EnemyPlugin)
    }
}

/// Marks an entity as being the root of a prefab. Contains the id of each part entity.
#[derive(Component, Default)]
#[relationship_target(relationship = PartOfPrefab, linked_spawn)]
pub struct PrefabParts(Vec<Entity>);

/// Marks an entity as being a part of a prefab. Contains the id of the root entity.
#[derive(Component)]
#[relationship(relationship_target = PrefabParts)]
pub struct PartOfPrefab(pub Entity);
