use avian2d::prelude::*;
use bevy::prelude::*;

use crate::prefabs::{PartOfPrefab, PrefabParts};

#[derive(Component)]
pub struct Door {
    position: Vec2,
    hinge_offset: Vec2,
}

pub struct DoorPlugin;

#[derive(Resource)]
pub struct DoorAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

impl DoorAssets {
    pub fn into_bundle(&self, position: Vec2, size: Vec2) -> impl Bundle {
        let offset = vec2((size.y - size.x) / 2.0, 0.0);
        (
            Door {
                position,
                hinge_offset: offset,
            },
            RigidBody::Dynamic,
            TransformInterpolation,
            PrefabParts::default(),
            AngularDamping(7.0),
            Collider::rectangle(1.0, 1.0),
            Transform::from_translation(position.extend(0.0)).with_scale(size.extend(1.0)),
            Mesh2d(self.mesh.clone()),
            MeshMaterial2d(self.material.clone()),
        )
    }
}

impl Plugin for DoorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, door_setup)
            .add_systems(Update, create_door_joint);
    }
}

fn door_setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(DoorAssets {
        mesh: meshes.add(Rectangle::new(1.0, 1.0)),
        material: materials.add(Color::srgb(0.05, 0.3, 0.9)),
    });
}

fn create_door_joint(new_doors: Query<(Entity, &Door), Added<Door>>, mut commands: Commands) {
    for (door_id, door) in &new_doors {
        let hinge_id = commands
            .spawn((
                RigidBody::Static,
                Transform::from_translation((door.position + door.hinge_offset).extend(0.0)),
                PartOfPrefab(door_id),
            ))
            .id();
        commands.spawn((
            RevoluteJoint::new(hinge_id, door_id)
                .with_local_anchor2(door.hinge_offset)
                .with_angle_limits(-1.6, 1.6),
            PartOfPrefab(door_id),
        ));
    }
}
