use avian2d::prelude::*;
use bevy::prelude::*;

/// Component which gives a unified interface for controlling an entity's velocity and rotation.
#[derive(Component, Default)]
#[require(
    RigidBody::Kinematic,
    CustomPositionIntegration,
    TransformInterpolation
)]
pub struct CharacterController {
    pub velocity: Vec2,
    pub rotation: f32,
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
        &Position,
        &CharacterController,
        &mut LinearVelocity,
    )>,
    mut rigid_bodies: Query<(&RigidBody, Forces), Without<CharacterController>>,
    mut commands: Commands,
) {
    for (entity, collider, position, controller, mut linear_velocity) in &mut characters {
        let velocity = controller.velocity;
        if !velocity.is_finite() {
            panic!("Entity {entity} has infinite or NaN velocity");
        }
        let rotation = Rotation::radians(controller.rotation);

        let output = move_and_slide.move_and_slide(
            &collider,
            position.0,
            rotation,
            velocity,
            time.delta(),
            &MoveAndSlideConfig::default(),
            &SpatialQueryFilter::from_excluded_entities([entity]),
            |hit| {
                if let Ok((rigid_body, mut forces)) = rigid_bodies.get_mut(hit.entity)
                    && rigid_body.is_dynamic()
                {
                    // Compute the character's velocity relative to the hit object and apply that
                    let into_hit = -**hit.normal;
                    let speed = (velocity - forces.velocity_at_point(hit.point)).dot(into_hit);
                    if speed > 0.0 {
                        // TODO: parametrize the mass constant here (400.0)
                        forces.apply_linear_impulse_at_point(into_hit * speed * 400.0, hit.point);
                    }
                }

                MoveAndSlideHitResponse::Accept
            },
        );

        **linear_velocity = output.projected_velocity;
        // `MoveAndSlide` borrows these components and so we must manually insert them.
        commands
            .entity(entity)
            .insert((Position(output.position), rotation));

        // TODO: implement in place rotation collision
    }
}
