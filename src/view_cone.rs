use std::f32::consts::FRAC_PI_2;

use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

const SHADER_PATH: &str = "shaders/view_cone.wesl";

#[derive(Component)]
#[require(Transform)]
pub struct ViewCone {
    pub radius: f32,
    pub angle: f32,
}

impl ViewCone {
    pub fn new(radius: f32, angle: f32) -> Self {
        Self {
            radius,
            angle: angle.to_radians(),
        }
    }
}

pub struct ViewConePlugin;

impl Plugin for ViewConePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<ViewConeMaterial>::default())
            .add_systems(PostUpdate, create_view_cone_assets);
    }
}

fn create_view_cone_assets(
    new_view_cones: Query<(Entity, &ViewCone), Added<ViewCone>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ViewConeMaterial>>,
) {
    for (entity, ViewCone { radius, angle }) in &new_view_cones {
        let mesh = Mesh::from(CircularSector::new(*radius, angle / 2.0))
            .rotated_by(Quat::from_rotation_z(-FRAC_PI_2));
        commands.entity(entity).insert((
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(ViewConeMaterial::default())),
        ));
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
