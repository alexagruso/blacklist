use avian2d::prelude::*;
use bevy::prelude::*;

/// Component which gives a unified interface for controlling an entity's velocity and rotation.
#[derive(Component)]
#[require(
    RigidBody::Kinematic,
    CustomPositionIntegration,
    TransformInterpolation
)]
pub struct CharacterController {
    pub velocity: Vec2,
    pub turn: Turn,
    pub mass: f32,
}

impl CharacterController {
    pub fn from_mass(mass: f32) -> Self {
        Self { mass, ..default() }
    }
}

impl Default for CharacterController {
    fn default() -> Self {
        Self {
            velocity: Vec2::ZERO,
            turn: Turn::default(),
            mass: 400.0,
        }
    }
}

pub enum Turn {
    Spin(f32),
    Face(Dir2),
}

impl Default for Turn {
    fn default() -> Self {
        Self::Spin(0.0)
    }
}

pub struct CharacterControllerPlugin;

impl Plugin for CharacterControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, move_character);
    }
}

fn move_character(
    time: Res<Time<Fixed>>,
    move_and_slide: MoveAndSlide,
    mut characters: Query<(
        Entity,
        &Collider,
        &CharacterController,
        &mut Transform,
        &mut LinearVelocity,
    )>,
    mut rigid_bodies: Query<(&RigidBody, Forces), Without<CharacterController>>,
) {
    for (character_id, collider, controller, mut transform, mut linear_velocity) in &mut characters
    {
        let velocity = controller.velocity;
        if !velocity.is_finite() {
            panic!("Entity {character_id} has infinite or NaN velocity");
        }
        let position = transform.translation.xy();
        let rotation = match controller.turn {
            Turn::Spin(speed) => {
                Rotation::from(transform.rotation).add_angle_fast(speed * time.delta_secs())
            }
            Turn::Face(direction) => direction.rotation_from_x().into(),
        };

        let output = move_and_slide.move_and_slide(
            collider,
            position,
            rotation,
            velocity,
            time.delta(),
            &MoveAndSlideConfig::default(),
            &SpatialQueryFilter::from_excluded_entities([character_id]),
            |hit| {
                if let Ok((rigid_body, mut forces)) = rigid_bodies.get_mut(hit.entity)
                    && rigid_body.is_dynamic()
                {
                    // Compute the character's velocity relative to the hit object and apply that
                    let into_hit = -**hit.normal;
                    let speed = (velocity - forces.velocity_at_point(hit.point)).dot(into_hit);
                    if speed > 0.0 {
                        forces.apply_linear_impulse_at_point(
                            into_hit * speed * controller.mass,
                            hit.point,
                        );
                    }
                }

                MoveAndSlideHitResponse::Accept
            },
        );

        **linear_velocity = output.projected_velocity;
        transform.translation = output.position.extend(transform.translation.z);
        transform.rotation = rotation.into();

        // TODO: implement in place rotation collision
    }
}
