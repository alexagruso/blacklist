use std::f32::consts::FRAC_PI_2;

use avian2d::prelude::*;
use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::helpers::convex_hull_from_mesh;

const SHADER_PATH: &str = "shaders/view_cone.wesl";

#[derive(Component)]
#[require(Transform, Sensor, CollidingEntities)]
pub struct ViewCone {
    pub radius: f32,
    pub angle: f32,
    // TODO: change this to just use `Color`
    pub color: LinearRgba,
}

impl ViewCone {
    pub fn new(radius: f32, angle: f32, color: LinearRgba) -> Self {
        Self {
            radius,
            angle: angle.to_radians(),
            color,
        }
    }
}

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
            .add_systems(Update, update_view_cone_color);
    }
}

fn create_view_cone_assets(
    new_view_cones: Query<(Entity, &ViewCone), Added<ViewCone>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ViewConeMaterial>>,
) {
    for (
        entity,
        ViewCone {
            radius,
            angle,
            color,
        },
    ) in &new_view_cones
    {
        let mesh = CircularSector::new(*radius, angle / 2.0)
            .mesh()
            .build()
            .rotated_by(Quat::from_rotation_z(-FRAC_PI_2));
        commands.entity(entity).insert((
            convex_hull_from_mesh(&mesh).expect("Sector mesh should have nonzero area"),
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(ViewConeMaterial { color: *color })),
        ));
    }
}

fn update_view_cone_color(
    view_cones: Query<(&ViewCone, &MeshMaterial2d<ViewConeMaterial>), Changed<ViewCone>>,
    mut materials: ResMut<Assets<ViewConeMaterial>>,
) {
    for (view_cone, material) in &view_cones {
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.color = view_cone.color;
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
