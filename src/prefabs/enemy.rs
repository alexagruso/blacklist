use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};

use avian2d::collision::collider::{Collider, CollidingEntities};
use bevy::prelude::*;

use crate::{character::CharacterController, prefabs::player::Player, view_cone::ViewCone};

const SEARCH_COLOR: Color = Color::srgb(0.7, 0.8, 0.3);
const CHASE_COLOR: Color = Color::srgb(0.9, 0.3, 0.3);

#[derive(Component)]
pub struct Enemy {
    /// Angle of the view sector in radians
    fov: f32,
    /// Radius of the view sector
    range: f32,
    rotate_speed: f32,
    chase_speed: f32,
}

impl Default for Enemy {
    fn default() -> Self {
        Self {
            fov: FRAC_PI_8,
            range: 250.0,
            rotate_speed: FRAC_PI_4,
            chase_speed: 100.0,
        }
    }
}

#[derive(Component, Clone, Default, PartialEq)]
pub enum EnemyState {
    #[default]
    Searching,
    Chasing(Dir2),
}

#[derive(Resource)]
pub struct EnemyAssets {
    mesh: Handle<Mesh>,
    // TODO: make an enemy material
    material: Handle<ColorMaterial>,
}

impl EnemyAssets {
    pub fn into_bundle(&self) -> impl Bundle {
        let enemy = Enemy::default();
        (
            CharacterController::default(),
            EnemyState::default(),
            Collider::circle(25.0),
            Mesh2d(self.mesh.clone()),
            MeshMaterial2d(self.material.clone()),
            children![ViewCone {
                radius: enemy.range,
                angle: enemy.fov,
                color: SEARCH_COLOR.into(),
            },],
            enemy,
        )
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, enemy_setup)
            .add_systems(Startup, spawn_enemy)
            .add_systems(
                Update,
                (detect_player, move_enemy, update_enemy_view_cone).chain(),
            );
    }
}

fn enemy_setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(EnemyAssets {
        mesh: meshes.add(Circle::new(25.0)),
        material: materials.add(Color::srgb(0.3, 1.0, 0.1)),
    });
}

// TODO: move to spawn plugin
fn spawn_enemy(enemy_assets: Res<EnemyAssets>, mut commands: Commands) {
    commands.spawn((
        enemy_assets.into_bundle(),
        Transform::from_translation(vec2(500.0, 100.0).extend(0.0)),
    ));
}

fn detect_player(
    players: Query<&Transform, With<Player>>,
    view_cones: Query<&CollidingEntities, With<ViewCone>>,
    mut enemies: Query<(&Children, &Transform, &mut EnemyState)>,
) {
    for (children, enemy_transform, mut state) in &mut enemies {
        let player_position: Option<Vec2> = view_cones
            .iter_many(children)
            .matched()
            .flat_map(|colliding| colliding.iter())
            .find_map(|&entity| players.get(entity).ok())
            .map(|player_transform| player_transform.translation.xy());
        *state = if let Some(player_position) = player_position {
            // TODO: more robust error handling here
            let direction = Dir2::new(player_position - enemy_transform.translation.xy())
                .expect("distance from enemy to player shouldn't be zero");
            // Faces directly towards the player's center
            EnemyState::Chasing(direction)
        } else {
            EnemyState::Searching
        };
    }
}

fn move_enemy(
    time: Res<Time>,
    mut enemies: Query<(&Enemy, &EnemyState, &mut CharacterController)>,
) {
    for (enemy, state, mut controller) in &mut enemies {
        let delta = time.delta_secs();
        match state {
            EnemyState::Searching => {
                controller.velocity = Vec2::ZERO;
                controller.rotation += enemy.rotate_speed * delta;
            }
            EnemyState::Chasing(direction) => {
                controller.velocity = *direction * enemy.chase_speed;
                controller.rotation = -direction.angle_to(Vec2::X);
            }
        }
    }
}

fn update_enemy_view_cone(
    enemies: Query<(&EnemyState, &Children)>,
    mut view_cones: Query<&mut ViewCone>,
) {
    for (state, children) in &enemies {
        let color = match state {
            EnemyState::Searching => SEARCH_COLOR,
            EnemyState::Chasing(_) => CHASE_COLOR,
        };

        for child in children {
            if let Ok(mut view_cone) = view_cones.get_mut(*child)
                && view_cone.color != color.into()
            {
                view_cone.color = color.into();
            }
        }
    }
}
