use std::f32::consts::PI;

use bevy::ecs::query::With;
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::transform::components::Transform;
use bevy_rapier2d::dynamics::Velocity;
use leafwing_input_manager::prelude::ActionState;

use thetawave_interface::input::PlayerAction;
use thetawave_interface::player::{PlayerComponent, PlayerIDComponent, PlayerMovementComponent};

use crate::game::GameParametersResource;
use crate::playtest_witness::{
    observe_consumed_movement, PlaytestMovementBaseline, PlaytestProgress,
};

/// Move player by modifying velocity with input
pub(in crate::player) fn player_movement_system(
    game_parameters: Res<GameParametersResource>,
    mut player_info: Query<(
        &PlayerMovementComponent,
        &mut Velocity,
        &ActionState<PlayerAction>,
        &Transform,
        &PlayerIDComponent,
    )>,
    mut progress: ResMut<PlaytestProgress>,
    mut baseline: ResMut<PlaytestMovementBaseline>,
    #[cfg(feature = "playtest")] mut consumption: Option<
        ResMut<bevy_playtest::report::InputConsumptionWitness>,
    >,
) {
    for (player_movement, mut vel, action_state, player_transform, player_id) in
        player_info.iter_mut()
    {
        let up = action_state.pressed(&PlayerAction::MoveUp);
        let down = action_state.pressed(&PlayerAction::MoveDown);
        let left = action_state.pressed(&PlayerAction::MoveLeft);
        let right = action_state.pressed(&PlayerAction::MoveRight);

        if !player_movement.movement_enabled {
            continue;
        }
        // convert to axis multipliers
        let x_axis = -(left as i8) + right as i8;
        let y_axis = -(down as i8) + up as i8;
        if x_axis != 0 || y_axis != 0 {
            #[cfg(feature = "playtest")]
            if let Some(witness) = consumption.as_deref_mut() {
                for (pressed, key) in [
                    (up, "KeyW"),
                    (down, "KeyS"),
                    (left, "KeyA"),
                    (right, "KeyD"),
                ] {
                    if pressed {
                        witness.consume(key);
                    }
                }
            }
            observe_consumed_movement(player_id, player_transform, &mut progress, &mut baseline);
        }

        // handle movement in x and y directions — the ONLY displacement
        // site of the journey witness. The `journey_nomove` broken-movement
        // control skips exactly this velocity application; the consumption
        // witness and `observe_consumed_movement` above stay intact, so
        // stage 2 never arrives because the selected player never moves.
        #[cfg(not(feature = "journey_nomove"))]
        {
            // handle movement in x direction
            if x_axis != 0 {
                // accelerate to the player's maximum speed stat
                vel.linear.x += player_movement.acceleration.x * (x_axis as f32);
                if vel.linear.x.abs() > player_movement.speed.x {
                    vel.linear.x = (vel.linear.x / vel.linear.x.abs()) * player_movement.speed.x;
                }
            } else if vel.linear.x.abs() > game_parameters.stop_threshold {
                // decelerate
                vel.linear.x -= player_movement.deceleration.x * (vel.linear.x / vel.linear.x.abs());
            } else {
                vel.linear.x = 0.0;
            }

            // handle movement in y direction
            if y_axis != 0 {
                // accelerate to the player's maximum speed stat
                vel.linear.y += player_movement.acceleration.y * (y_axis as f32);
                if vel.linear.y.abs() > player_movement.speed.y {
                    vel.linear.y = (vel.linear.y / vel.linear.y.abs()) * player_movement.speed.y;
                }
            } else if vel.linear.y.abs() > game_parameters.stop_threshold {
                // decelerate
                vel.linear.y -= player_movement.deceleration.y * (vel.linear.y / vel.linear.y.abs());
            } else {
                vel.linear.y = 0.0;
            }
        }
        #[cfg(feature = "journey_nomove")]
        {
            let _ = (&game_parameters, &mut vel, x_axis, y_axis);
        }
    }
}

/// Tilt facing direction of player based on its velocity
pub(in crate::player) fn player_tilt_system(
    mut player_info: Query<(&Velocity, &mut Transform), With<PlayerComponent>>,
) {
    for (vel, mut player_trans) in player_info.iter_mut() {
        let rotation_amount = -vel.linear.x.atan2(vel.linear.y.abs()) / PI;

        player_trans.rotation.z += rotation_amount * 0.01;
        player_trans.rotation.z *= 0.9;
        player_trans.rotation.z = player_trans.rotation.z.clamp(-0.03, 0.02);
        if player_trans.rotation.z.abs() < 0.001 {
            player_trans.rotation.z = 0.0;
        }
    }
}
