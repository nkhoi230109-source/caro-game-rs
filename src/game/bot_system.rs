use bevy::prelude::*;

use crate::core::bot::choose_move;
use crate::core::types::GameOutcome;
use crate::game::{ActiveGame, AppState, GameUpdateSet, MoveAttemptMessage};

#[derive(Resource)]
struct BotThinkTimer(Timer);

impl Default for BotThinkTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.28, TimerMode::Once))
    }
}

pub struct BotPlugin;

impl Plugin for BotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BotThinkTimer>().add_systems(
            Update,
            run_bot_turn
                .run_if(in_state(AppState::Playing))
                .before(GameUpdateSet),
        );
    }
}

fn run_bot_turn(
    time: Res<Time>,
    game: Res<ActiveGame>,
    mut timer: ResMut<BotThinkTimer>,
    mut move_writer: MessageWriter<MoveAttemptMessage>,
) {
    let Some(bot) = game.bot_player() else {
        timer.0.reset();
        return;
    };

    if game.current_player != bot || game.outcome != GameOutcome::InProgress {
        timer.0.reset();
        return;
    }

    timer.0.tick(time.delta());
    if timer.0.just_finished() {
        if let Some(coord) = choose_move(&game.board, bot, game.config.difficulty) {
            move_writer.write(MoveAttemptMessage { coord, player: bot });
        }
        timer.0.reset();
    }
}
