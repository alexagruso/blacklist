use avian2d::prelude::*;
use bevy::prelude::*;

use crate::{
    GameLayer,
    prefabs::{PartOfPrefab, Prefab, PrefabParts, prefab_plugin},
};

#[derive(Component)]
pub struct Door;

impl Prefab for Door {
    type Assets = DoorAssets;

    fn into_bundle(&self, assets: &Self::Assets) -> impl Bundle {
        (
            RigidBody::Dynamic,
            TransformInterpolation,
            PrefabParts::default(),
            GameLayer::opaque(),
            AngularDamping(7.0),
            Collider::rectangle(1.0, 1.0),
            Mesh2d(assets.mesh.clone()),
            MeshMaterial2d(assets.material.clone()),
        )
    }
}

#[derive(Resource)]
pub struct DoorAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl FromWorld for DoorAssets {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world.add_asset(Rectangle::new(1.0, 1.0)),
            material: world.add_asset(Color::srgb(0.05, 0.3, 0.9)),
        }
    }
}

pub struct DoorPlugin;

impl Plugin for DoorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(prefab_plugin::<Door>)
            .add_systems(Update, create_door_joint);
    }
}

fn create_door_joint(new_doors: Query<(Entity, &Transform), Added<Door>>, mut commands: Commands) {
    for (door_id, transform) in &new_doors {
        let size = transform.scale.xy();
        let offset = vec2((size.y - size.x) / 2.0, 0.0);
        let hinge_id = commands
            .spawn((
                RigidBody::Static,
                Transform::from_translation(
                    transform.translation + transform.rotation * offset.extend(0.0),
                )
                .with_rotation(transform.rotation),
                PartOfPrefab(door_id),
            ))
            .id();
        commands.spawn((
            RevoluteJoint::new(hinge_id, door_id)
                .with_local_anchor2(offset)
                .with_angle_limits(-1.6, 1.6),
            PartOfPrefab(door_id),
        ));
    }
}
