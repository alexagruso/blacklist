use std::f32::consts::FRAC_PI_2;

use avian2d::prelude::*;
use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{GameLayer, helpers::convex_hull_from_mesh};

const SHADER_PATH: &str = "shaders/view_cone.wesl";

#[derive(Component)]
#[require(Transform, Sensor, CollidingEntities, InView)]
pub struct ViewCone {
    pub radius: f32,
    pub angle: f32,
    pub color: Color,
}

impl ViewCone {
    pub fn new(radius: f32, angle: f32, color: Color) -> Self {
        Self {
            radius,
            angle: angle.to_radians(),
            color,
        }
    }
}

/// Stores the entities that a given view cone can currently see
#[derive(Component, Default, Deref, DerefMut)]
pub struct InView(Vec<Entity>);

pub struct ViewConePlugin;

impl Plugin for ViewConePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<ViewConeMaterial>::default())
            .add_systems(
                PostUpdate,
                (
                    create_view_cone_assets,
                    cancel_parent_scale.before(TransformSystems::Propagate),
                ),
            )
            .add_systems(Update, update_view_cone_color)
            .add_systems(
                FixedPostUpdate,
                update_in_view.after(PhysicsSystems::StepSimulation),
            );
    }
}

fn create_view_cone_assets(
    new_view_cones: Query<(Entity, &ViewCone), Added<ViewCone>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ViewConeMaterial>>,
) {
    for (entity, view_cone) in &new_view_cones {
        let mesh = CircularSector::new(view_cone.radius, view_cone.angle / 2.0)
            .mesh()
            .build()
            .rotated_by(Quat::from_rotation_z(-FRAC_PI_2));
        commands.entity(entity).insert((
            convex_hull_from_mesh(&mesh).expect("Sector mesh should have nonzero area"),
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(ViewConeMaterial {
                color: view_cone.color.into(),
            })),
        ));
    }
}

fn update_view_cone_color(
    view_cones: Query<(&ViewCone, &MeshMaterial2d<ViewConeMaterial>), Changed<ViewCone>>,
    mut materials: ResMut<Assets<ViewConeMaterial>>,
) {
    for (view_cone, material) in &view_cones {
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.color = view_cone.color.into();
        }
    }
}

fn cancel_parent_scale(
    parents: Query<&Transform, Without<ViewCone>>,
    mut view_cones: Query<(&ChildOf, &mut Transform), With<ViewCone>>,
) {
    for (child_of, mut transform) in &mut view_cones {
        if let Ok(parent) = parents.get(child_of.parent()) {
            let scale = parent.scale.recip();
            if transform.scale != scale {
                transform.scale = scale;
            }
        }
    }
}

fn update_in_view(
    spatial_query: SpatialQuery,
    positions: Query<&Position>,
    mut view_cones: Query<(&Position, &CollidingEntities, &mut InView)>,
) {
    for (eye, colliding_entities, mut in_view) in &mut view_cones {
        in_view.clear();

        for &target_id in colliding_entities.iter() {
            let Ok(position) = positions.get(target_id) else {
                continue;
            };
            let filter = SpatialQueryFilter::from_mask(GameLayer::BlocksSight)
                .with_excluded_entities([target_id]);

            let is_hidden =
                Dir2::new_and_length(position.0 - eye.0).is_ok_and(|(direction, distance)| {
                    spatial_query
                        .cast_ray(eye.0, direction, distance, true, &filter)
                        .is_some()
                });
            if !is_hidden {
                in_view.push(target_id);
            }
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct ViewConeMaterial {
    #[uniform(0)]
    color: LinearRgba,
}

impl Default for ViewConeMaterial {
    fn default() -> Self {
        Self {
            color: LinearRgba::new(1.0, 0.0, 0.0, 1.0),
        }
    }
}

impl Material2d for ViewConeMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
