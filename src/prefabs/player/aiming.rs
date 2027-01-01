use bevy::prelude::*;

use crate::{GameInputSystems, prefabs::player::Player};

pub struct AimingPlugin;

impl Plugin for AimingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AimingZoomConfig>()
            .add_systems(PreUpdate, update_aim_status.in_set(GameInputSystems::Apply));
    }
}

#[derive(Component, Default)]
pub struct Aiming;

#[derive(Resource)]
pub struct AimingZoomConfig {
    pub in_time_secs: f32,
    pub out_time_secs: f32,
    pub scale_modifier: f32,
}

impl Default for AimingZoomConfig {
    fn default() -> Self {
        Self {
            in_time_secs: 0.1,
            out_time_secs: 0.05,
            scale_modifier: 0.1,
        }
    }
}

fn update_aim_status(
    mouse: Res<ButtonInput<MouseButton>>,
    player: Query<(Entity, Has<Aiming>), With<Player>>,
    mut commands: Commands,
) {
    let (player_entity, player_is_aiming) =
        player.single().expect("there should only be one player");

    if mouse.pressed(MouseButton::Right) && !player_is_aiming {
        commands.entity(player_entity).insert(Aiming);
    } else if !mouse.pressed(MouseButton::Right) && player_is_aiming {
        commands.entity(player_entity).remove::<Aiming>();
    }
}
