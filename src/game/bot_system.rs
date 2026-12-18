use std::time::Duration;

use bevy::prelude::*;

use crate::core::bot::choose_move;
use crate::core::types::{Difficulty, GameOutcome};
use crate::game::{ActiveGame, AppState, GameUpdateSet, MoveAttemptMessage};

const BOT_DELAY_SEED: u64 = 0xA5A5_5A5A_1234_5678;

fn think_delay_bounds(difficulty: Difficulty) -> (f32, f32) {
    match difficulty {
        Difficulty::Easy => (0.55, 0.90),
        Difficulty::Medium => (0.70, 1.10),
        Difficulty::Hard => (0.85, 1.30),
    }
}

#[derive(Resource)]
struct BotThinkTimer {
    timer: Timer,
    armed: bool,
    rng_state: u64,
}

impl Default for BotThinkTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.0, TimerMode::Once),
            armed: false,
            rng_state: BOT_DELAY_SEED,
        }
    }
}

impl BotThinkTimer {
    fn next_unit(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / 16_777_216.0
    }

    /// Bắt đầu một lượt suy nghĩ mới với thời gian chờ ngẫu nhiên theo độ khó,
    /// để Bot không đi ngay lập tức sau khi người chơi vừa đặt quân.
    fn arm(&mut self, difficulty: Difficulty) {
        let (min, max) = think_delay_bounds(difficulty);
        let delay = min + self.next_unit() * (max - min);
        self.timer.set_duration(Duration::from_secs_f32(delay));
        self.timer.reset();
        self.armed = true;
    }

    fn disarm(&mut self) {
        self.armed = false;
        self.timer.reset();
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
        timer.disarm();
        return;
    };

    if game.current_player != bot || game.outcome != GameOutcome::InProgress {
        timer.disarm();
        return;
    }

    if !timer.armed {
        timer.arm(game.config.difficulty);
    }

    timer.timer.tick(time.delta());
    if timer.timer.just_finished() {
        timer.disarm();
        if let Some(coord) = choose_move(&game.board, bot, game.config.difficulty) {
            move_writer.write(MoveAttemptMessage { coord, player: bot });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn think_delay_is_within_difficulty_bounds() {
        let mut timer = BotThinkTimer::default();
        for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            let (min, max) = think_delay_bounds(difficulty);
            for _ in 0..32 {
                timer.arm(difficulty);
                let secs = timer.timer.duration().as_secs_f32();
                assert!(
                    (min..=max).contains(&secs),
                    "{difficulty:?}: {secs}s not in {min}..={max}"
                );
                assert!(timer.armed);
            }
        }
    }

    #[test]
    fn think_delay_varies_between_moves() {
        let mut timer = BotThinkTimer::default();
        timer.arm(Difficulty::Medium);
        let first = timer.timer.duration();
        timer.arm(Difficulty::Medium);
        let second = timer.timer.duration();
        assert_ne!(first, second);
    }
}
