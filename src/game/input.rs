use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::core::types::GameOutcome;
use crate::game::board_view::world_to_cell;
use crate::game::{
    ActiveGame, AppState, GameUpdateSet, MoveAttemptMessage, StartNewGameMessage,
    UndoRequestMessage,
};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                handle_board_pointer.run_if(in_state(AppState::Playing)),
                handle_shortcuts,
            )
                .before(GameUpdateSet),
        );
    }
}

fn handle_board_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera_query: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut game: ResMut<ActiveGame>,
    mut move_writer: MessageWriter<MoveAttemptMessage>,
) {
    let (camera, camera_transform) = *camera_query;
    let Some(cursor_pos) = window.cursor_position() else {
        if game.hovered_cell.is_some() {
            game.hovered_cell = None;
        }
        return;
    };

    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        if game.hovered_cell.is_some() {
            game.hovered_cell = None;
        }
        return;
    };

    let can_interact = game.outcome == GameOutcome::InProgress && game.is_human_turn();
    let new_hover = if can_interact {
        world_to_cell(world_pos).filter(|coord| game.board.is_empty(*coord))
    } else {
        None
    };

    if game.hovered_cell != new_hover {
        game.hovered_cell = new_hover;
    }

    let click = new_hover.filter(|_| mouse.just_pressed(MouseButton::Left) && can_interact);
    if let Some(coord) = click {
        move_writer.write(MoveAttemptMessage {
            coord,
            player: game.current_player,
        });
    }
}

fn handle_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    game: Res<ActiveGame>,
    mut start_writer: MessageWriter<StartNewGameMessage>,
    mut undo_writer: MessageWriter<UndoRequestMessage>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::KeyR)
        && matches!(state.get(), AppState::Playing | AppState::GameOver)
    {
        start_writer.write(game.restart_message());
    }

    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let undo_pressed =
        keys.just_pressed(KeyCode::KeyU) || (ctrl && keys.just_pressed(KeyCode::KeyZ));
    if undo_pressed && matches!(state.get(), AppState::Playing | AppState::GameOver) {
        undo_writer.write(UndoRequestMessage);
    }

    if keys.just_pressed(KeyCode::Escape)
        && matches!(state.get(), AppState::Playing | AppState::GameOver)
    {
        next_state.set(AppState::Menu);
    }
}
