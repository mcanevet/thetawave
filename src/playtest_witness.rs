//! Game-owned numeric gameplay witness for scripted journey scenarios.
//!
//! `PlaytestProgress.stage` is updated only by the real gameplay-entry and
//! player-movement systems:
//! - stage 0 at boot;
//! - stage 1 once `OnEnter(AppStates::Game)` has spawned the play world and
//!   the selected player;
//! - stage 2 once the real player movement system has consumed a movement
//!   command in that state and the selected player's position has moved more
//!   than `MOVE_EPSILON` from the position recorded at the first consumed
//!   command, with stage already 1.
//!
//! The harness never infers these stages; it only reads the reflected value.

use bevy::prelude::*;
use thetawave_interface::player::{PlayerComponent, PlayerIDComponent};
use thetawave_interface::states::AppStates;

use crate::GameEnterSet;

const MOVE_EPSILON: f32 = 0.25;

/// Reflected numeric witness read by journey scenarios via `resource_check`.
#[derive(Resource, Reflect, Default, Debug)]
#[reflect(Resource)]
pub struct PlaytestProgress {
    pub stage: u8,
}

/// Position of the selected player recorded at the first consumed movement
/// command in the current gameplay entry.
#[derive(Resource, Default, Debug)]
pub struct PlaytestMovementBaseline {
    pub position: Option<Vec3>,
}

pub(super) struct PlaytestWitnessPlugin;

impl Plugin for PlaytestWitnessPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<PlaytestProgress>()
            .init_resource::<PlaytestProgress>()
            .init_resource::<PlaytestMovementBaseline>()
            .add_systems(
                OnEnter(AppStates::Game),
                mark_gameplay_entered.in_set(GameEnterSet::BuildUi),
            )
            .add_systems(OnExit(AppStates::Game), reset_witness);
        #[cfg(feature = "playtest")]
        app.init_resource::<bevy_playtest::report::InputConsumptionWitness>();
    }
}

/// Runs in the real `OnEnter(AppStates::Game)` schedule after the play world
/// and player are spawned. Only advances by +1 and only if a player exists.
fn mark_gameplay_entered(
    players: Query<&PlayerIDComponent, With<PlayerComponent>>,
    mut progress: ResMut<PlaytestProgress>,
    mut baseline: ResMut<PlaytestMovementBaseline>,
) {
    if players.iter().next().is_none() {
        return;
    }
    if progress.stage == 0 {
        progress.stage = 1;
    }
    baseline.position = None;
}

fn reset_witness(
    mut progress: ResMut<PlaytestProgress>,
    mut baseline: ResMut<PlaytestMovementBaseline>,
) {
    progress.stage = 0;
    baseline.position = None;
}

/// Called from the real player movement system when it consumes a non-zero
/// movement command. Advancing stage 2 requires baseline and progress stage 1.
pub(super) fn observe_consumed_movement(
    player_id: &PlayerIDComponent,
    transform: &Transform,
    progress: &mut PlaytestProgress,
    baseline: &mut PlaytestMovementBaseline,
) {
    if !matches!(player_id, PlayerIDComponent::One) {
        return;
    }
    let start = *baseline.position.get_or_insert(transform.translation);
    if progress.stage == 1 && transform.translation.distance(start) > MOVE_EPSILON {
        progress.stage = 2;
    }
}
