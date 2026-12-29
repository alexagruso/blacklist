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
        app.add_systems(FixedUpdate, character_collision_response);
    }
}

fn character_collision_response(
    time: Res<Time<Fixed>>,
    move_and_slide: MoveAndSlide,
    _spatial_query: SpatialQuery,
    mut characters: Query<(
        Entity,
        &Collider,
        &Position,
        &CharacterController,
        &mut LinearVelocity,
    )>,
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
            |_hit| MoveAndSlideHitResponse::Accept,
        );

        **linear_velocity = output.projected_velocity;
        // `MoveAndSlide` borrows these components and so we must manually insert them.
        commands
            .entity(entity)
            .insert((Position(output.position), rotation));

        // TODO: implement in place rotation collision
    }
}
