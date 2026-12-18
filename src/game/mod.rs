pub mod audio;
pub mod board_view;
pub mod bot_system;
pub mod input;
pub mod ui;

use bevy::prelude::*;
use bevy::text::FontSource;

use crate::core::board::Board;
use crate::core::types::{CellCoord, GameConfig, GameMode, GameOutcome, Player};

pub const UNDO_LIMIT: u8 = 3;

/// Nhóm hệ thống xử lý luật chơi, chạy trước phần hiển thị để hình ảnh bám sát trạng thái.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameUpdateSet;

pub fn ui_font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families("'Noto Sans', 'DejaVu Sans', 'Liberation Sans', sans-serif"),
        font_size: FontSize::Px(size),
        ..default()
    }
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveRecord {
    pub coord: CellCoord,
    pub player: Player,
}

#[derive(Resource, Debug, Clone)]
pub struct ActiveGame {
    pub config: GameConfig,
    pub board: Board,
    pub current_player: Player,
    pub outcome: GameOutcome,
    pub last_move: Option<CellCoord>,
    pub hovered_cell: Option<CellCoord>,
    pub history: Vec<MoveRecord>,
    undo_remaining: [u8; 2],
}

impl Default for ActiveGame {
    fn default() -> Self {
        Self::new(GameConfig::default())
    }
}

impl ActiveGame {
    pub fn new(config: GameConfig) -> Self {
        Self {
            config,
            board: Board::new(),
            current_player: Player::X,
            outcome: GameOutcome::InProgress,
            last_move: None,
            hovered_cell: None,
            history: Vec::new(),
            undo_remaining: [UNDO_LIMIT; 2],
        }
    }

    pub fn bot_player(&self) -> Option<Player> {
        self.config.bot_player()
    }

    pub fn is_human_turn(&self) -> bool {
        self.bot_player() != Some(self.current_player)
    }

    pub fn undo_remaining(&self, player: Player) -> u8 {
        self.undo_remaining[player_slot(player)]
    }

    /// Người sở hữu lượt Hoàn tác hiện tại: người đang đi ở chế độ 2 người,
    /// hoặc luôn là người chơi ở chế độ đấu với Bot.
    pub fn undo_actor(&self) -> Player {
        match self.config.mode {
            GameMode::TwoPlayers => self.current_player,
            GameMode::VsBot => self.config.human_player,
        }
    }

    pub fn undo_quota(&self) -> u8 {
        self.undo_remaining(self.undo_actor())
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty() && self.undo_quota() > 0
    }

    fn consume_undo(&mut self, player: Player) {
        let slot = player_slot(player);
        self.undo_remaining[slot] = self.undo_remaining[slot].saturating_sub(1);
    }

    pub fn restart_message(&self) -> StartNewGameMessage {
        StartNewGameMessage {
            config: self.config,
        }
    }
}

#[derive(Message, Debug, Clone, Copy)]
pub struct MoveAttemptMessage {
    pub coord: CellCoord,
    pub player: Player,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct MoveAppliedMessage {
    pub coord: CellCoord,
    pub player: Player,
    pub outcome: GameOutcome,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct StartNewGameMessage {
    pub config: GameConfig,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct UndoRequestMessage;

#[derive(Message, Debug, Clone, Copy)]
pub struct UndoAppliedMessage;

pub struct GameCorePlugin;

impl Plugin for GameCorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<ActiveGame>()
            .add_message::<MoveAttemptMessage>()
            .add_message::<MoveAppliedMessage>()
            .add_message::<StartNewGameMessage>()
            .add_message::<UndoRequestMessage>()
            .add_message::<UndoAppliedMessage>()
            .add_systems(
                Update,
                (
                    handle_start_new_game,
                    apply_move_attempts.run_if(in_state(AppState::Playing)),
                    handle_undo_requests,
                )
                    .chain()
                    .in_set(GameUpdateSet),
            );
    }
}

fn handle_start_new_game(
    mut starts: MessageReader<StartNewGameMessage>,
    mut game: ResMut<ActiveGame>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if let Some(msg) = starts.read().last() {
        *game = ActiveGame::new(msg.config);
        next_state.set(AppState::Playing);
    }
}

fn apply_move_attempts(
    mut attempts: MessageReader<MoveAttemptMessage>,
    mut applied: MessageWriter<MoveAppliedMessage>,
    mut game: ResMut<ActiveGame>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for msg in attempts.read() {
        if game.outcome != GameOutcome::InProgress
            || msg.player != game.current_player
            || !game.board.is_empty(msg.coord)
        {
            continue;
        }

        let Ok(outcome) = game.board.place_stone(msg.coord, msg.player) else {
            continue;
        };

        game.history.push(MoveRecord {
            coord: msg.coord,
            player: msg.player,
        });
        game.last_move = Some(msg.coord);
        game.hovered_cell = None;
        game.outcome = outcome;
        applied.write(MoveAppliedMessage {
            coord: msg.coord,
            player: msg.player,
            outcome,
        });

        match outcome {
            GameOutcome::InProgress => {
                game.current_player = game.current_player.opponent();
            }
            GameOutcome::Won(_) | GameOutcome::Draw => {
                next_state.set(AppState::GameOver);
            }
        }
    }
}

fn handle_undo_requests(
    mut requests: MessageReader<UndoRequestMessage>,
    mut applied: MessageWriter<UndoAppliedMessage>,
    mut game: ResMut<ActiveGame>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let in_game = matches!(state.get(), AppState::Playing | AppState::GameOver);
    if requests.read().last().is_none() || !in_game {
        return;
    }

    if !try_undo(&mut game) {
        return;
    }

    applied.write(UndoAppliedMessage);
    if *state.get() == AppState::GameOver {
        next_state.set(AppState::Playing);
    }
}

fn try_undo(game: &mut ActiveGame) -> bool {
    if !game.can_undo() {
        return false;
    }
    let actor = game.undo_actor();
    if !undo_moves(game) {
        return false;
    }
    game.consume_undo(actor);
    true
}

fn player_slot(player: Player) -> usize {
    match player {
        Player::X => 0,
        Player::O => 1,
    }
}

fn undo_moves(game: &mut ActiveGame) -> bool {
    let mut undone = false;

    match game.config.mode {
        GameMode::TwoPlayers => {
            if let Some(last) = game.history.pop() {
                game.board.undo_stone(last.coord);
                game.current_player = last.player;
                undone = true;
            }
        }
        GameMode::VsBot => {
            let human = game.config.human_player;
            // Hoàn tác cho tới khi lượt chơi quay lại người chơi.
            while let Some(last) = game.history.pop() {
                game.board.undo_stone(last.coord);
                game.current_player = last.player;
                undone = true;
                if last.player == human {
                    break;
                }
            }
        }
    }

    if undone {
        game.outcome = GameOutcome::InProgress;
        game.last_move = game.history.last().map(|record| record.coord);
        game.hovered_cell = None;
    }
    undone
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::Difficulty;

    fn place(game: &mut ActiveGame, player: Player, row: usize, col: usize) {
        let coord = CellCoord::new(row, col);
        let outcome = game.board.place_stone(coord, player).unwrap();
        game.history.push(MoveRecord { coord, player });
        game.last_move = Some(coord);
        game.outcome = outcome;
        if outcome == GameOutcome::InProgress {
            game.current_player = player.opponent();
        }
    }

    fn bot_config(human_player: Player) -> GameConfig {
        GameConfig {
            mode: GameMode::VsBot,
            difficulty: Difficulty::Medium,
            human_player,
        }
    }

    #[test]
    fn two_players_have_separate_undo_pools() {
        let mut game = ActiveGame::new(GameConfig::default());
        assert_eq!(game.undo_remaining(Player::X), UNDO_LIMIT);
        assert_eq!(game.undo_remaining(Player::O), UNDO_LIMIT);

        place(&mut game, Player::X, 10, 10);
        assert_eq!(game.current_player, Player::O);
        assert!(try_undo(&mut game));
        assert_eq!(game.undo_remaining(Player::O), 2);
        assert_eq!(game.undo_remaining(Player::X), 3);
        assert_eq!(game.current_player, Player::X);
        assert_eq!(game.board.move_count(), 0);

        place(&mut game, Player::X, 10, 10);
        place(&mut game, Player::O, 10, 11);
        assert_eq!(game.current_player, Player::X);
        assert!(try_undo(&mut game));
        assert_eq!(game.undo_remaining(Player::X), 2);
        assert_eq!(game.undo_remaining(Player::O), 2);
        assert_eq!(game.current_player, Player::O);
        assert_eq!(game.board.move_count(), 1);
    }

    #[test]
    fn bot_mode_uses_human_undo_budget_for_the_whole_round() {
        let mut game = ActiveGame::new(bot_config(Player::X));
        place(&mut game, Player::X, 10, 10);
        place(&mut game, Player::O, 10, 11);
        assert!(try_undo(&mut game));
        assert_eq!(game.undo_remaining(Player::X), 2);
        assert_eq!(game.undo_remaining(Player::O), 3);
        assert_eq!(game.board.move_count(), 0);
        assert_eq!(game.current_player, Player::X);

        let mut human_second = ActiveGame::new(bot_config(Player::O));
        place(&mut human_second, Player::X, 10, 10);
        assert!(try_undo(&mut human_second));
        assert_eq!(human_second.undo_remaining(Player::O), 2);
        assert_eq!(human_second.board.move_count(), 0);
    }

    #[test]
    fn undo_is_blocked_after_limit_is_reached() {
        let mut game = ActiveGame::new(bot_config(Player::X));
        for i in 0..UNDO_LIMIT {
            place(&mut game, Player::X, 10, 10 + i as usize);
            place(&mut game, Player::O, 5, 5 + i as usize);
            assert!(try_undo(&mut game));
        }
        assert_eq!(game.undo_remaining(Player::X), 0);

        place(&mut game, Player::X, 10, 10);
        place(&mut game, Player::O, 5, 5);
        assert!(!game.can_undo());
        assert!(!try_undo(&mut game));
        assert_eq!(game.board.move_count(), 2);
        assert_eq!(game.undo_remaining(Player::X), 0);
    }
}
