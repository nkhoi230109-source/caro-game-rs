use bevy::prelude::*;

use crate::core::types::{BOARD_SIZE, CellCoord, GameOutcome, Player, WinLine};
use crate::game::{
    ActiveGame, AppState, GameUpdateSet, MoveAppliedMessage, StartNewGameMessage,
    UndoAppliedMessage, ui_font,
};

pub const CELL_SIZE: f32 = 31.0;
pub const BOARD_PIXEL_SIZE: f32 = BOARD_SIZE as f32 * CELL_SIZE;

const BOARD_OFFSET_X: f32 = 14.0;
const BOARD_OFFSET_Y: f32 = -40.0;
const BOARD_HALF: f32 = BOARD_PIXEL_SIZE * 0.5;
const BOARD_TOP: f32 = BOARD_OFFSET_Y + BOARD_HALF;
const BOARD_LEFT: f32 = BOARD_OFFSET_X - BOARD_HALF;

const X_COLOR: Color = Color::srgb(0.88, 0.23, 0.29);
const O_COLOR: Color = Color::srgb(0.16, 0.48, 0.92);
const LABEL_COLOR: Color = Color::srgb(0.62, 0.68, 0.78);
const LABEL_HOVER_COLOR: Color = Color::srgb(0.98, 0.86, 0.55);
const LABEL_LAST_COLOR: Color = Color::srgb(0.98, 0.68, 0.25);

#[derive(Component)]
struct BoardPiece;

#[derive(Component)]
struct HoverHighlight;

#[derive(Component)]
struct LastMoveHighlight;

#[derive(Component)]
struct WinLineMarker;

#[derive(Component)]
struct HoverGhost {
    player: Player,
}

#[derive(Component)]
enum CoordLabel {
    Col(usize),
    Row(usize),
}

#[derive(Resource)]
struct PieceAssets {
    o_mesh: Handle<Mesh>,
    o_material: Handle<ColorMaterial>,
    o_shadow_material: Handle<ColorMaterial>,
}

type HoverCellQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut Visibility,
    ),
    (With<HoverHighlight>, Without<HoverGhost>),
>;

type HoverGhostQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static HoverGhost,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<HoverHighlight>,
>;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_scene).add_systems(
            Update,
            (
                clear_pieces_on_new_game,
                spawn_piece_on_move,
                rebuild_after_undo,
                update_hover_visuals,
                update_last_move_highlight,
                update_coord_labels,
            )
                .chain()
                .after(GameUpdateSet),
        );
    }
}

pub fn cell_to_world(coord: CellCoord) -> Vec2 {
    let x = BOARD_OFFSET_X - BOARD_HALF + (coord.col as f32 + 0.5) * CELL_SIZE;
    let y = BOARD_OFFSET_Y + BOARD_HALF - (coord.row as f32 + 0.5) * CELL_SIZE;
    Vec2::new(x, y)
}

pub fn world_to_cell(world: Vec2) -> Option<CellCoord> {
    let local_x = world.x - BOARD_OFFSET_X + BOARD_HALF;
    let local_y = BOARD_HALF - (world.y - BOARD_OFFSET_Y);

    if !(0.0..BOARD_PIXEL_SIZE).contains(&local_x) || !(0.0..BOARD_PIXEL_SIZE).contains(&local_y) {
        return None;
    }

    let col = (local_x / CELL_SIZE) as usize;
    let row = (local_y / CELL_SIZE) as usize;
    if row < BOARD_SIZE && col < BOARD_SIZE {
        Some(CellCoord::new(row, col))
    } else {
        None
    }
}

fn column_center_x(col: usize) -> f32 {
    BOARD_OFFSET_X - BOARD_HALF + (col as f32 + 0.5) * CELL_SIZE
}

fn row_center_y(row: usize) -> f32 {
    BOARD_OFFSET_Y + BOARD_HALF - (row as f32 + 0.5) * CELL_SIZE
}

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    // Đổ bóng mềm phía sau bàn cờ
    commands.spawn((
        Sprite {
            color: Color::srgba(0.0, 0.0, 0.0, 0.45),
            custom_size: Some(Vec2::splat(BOARD_PIXEL_SIZE + 34.0)),
            ..default()
        },
        Transform::from_xyz(BOARD_OFFSET_X + 6.0, BOARD_OFFSET_Y - 8.0, -4.0),
    ));

    // Khung viền gỗ đậm
    commands.spawn((
        Sprite {
            color: Color::srgb(0.24, 0.17, 0.12),
            custom_size: Some(Vec2::splat(BOARD_PIXEL_SIZE + 22.0)),
            ..default()
        },
        Transform::from_xyz(BOARD_OFFSET_X, BOARD_OFFSET_Y, -3.0),
    ));

    // Nền bàn cờ gỗ sáng
    commands.spawn((
        Sprite {
            color: Color::srgb(0.93, 0.85, 0.70),
            custom_size: Some(Vec2::splat(BOARD_PIXEL_SIZE + 6.0)),
            ..default()
        },
        Transform::from_xyz(BOARD_OFFSET_X, BOARD_OFFSET_Y, -2.5),
    ));

    // Tô màu caro nhẹ xen kẽ từng ô để dễ gióng hàng trên bàn 20x20
    let light_cell = Color::srgb(0.94, 0.87, 0.73);
    let dark_cell = Color::srgb(0.90, 0.82, 0.67);
    for row in 0..BOARD_SIZE {
        for col in 0..BOARD_SIZE {
            let pos = cell_to_world(CellCoord::new(row, col));
            let color = if (row + col) % 2 == 0 {
                light_cell
            } else {
                dark_cell
            };
            commands.spawn((
                Sprite {
                    color,
                    custom_size: Some(Vec2::splat(CELL_SIZE)),
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, -2.0),
            ));
        }
    }

    // Các đường lưới 20x20
    let line_color = Color::srgba(0.38, 0.29, 0.19, 0.55);
    let border_color = Color::srgb(0.30, 0.22, 0.14);
    for i in 0..=BOARD_SIZE {
        let offset = -BOARD_HALF + i as f32 * CELL_SIZE;
        let is_edge = i == 0 || i == BOARD_SIZE;
        let thickness = if is_edge { 2.5 } else { 1.0 };
        let color = if is_edge { border_color } else { line_color };

        commands.spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::new(thickness, BOARD_PIXEL_SIZE)),
                ..default()
            },
            Transform::from_xyz(BOARD_OFFSET_X + offset, BOARD_OFFSET_Y, -1.0),
        ));

        commands.spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::new(BOARD_PIXEL_SIZE, thickness)),
                ..default()
            },
            Transform::from_xyz(BOARD_OFFSET_X, BOARD_OFFSET_Y + offset, -1.0),
        ));
    }

    // Chấm định vị (star points) giúp canh hướng trên bàn cờ lớn
    let dot_mesh = meshes.add(Circle::new(3.0));
    let dot_mat = materials.add(ColorMaterial::from_color(Color::srgba(
        0.35, 0.25, 0.15, 0.55,
    )));
    for &(row, col) in &[(3, 3), (3, 16), (16, 3), (16, 16), (9, 9), (10, 10)] {
        let pos = cell_to_world(CellCoord::new(row, col));
        commands.spawn((
            Mesh2d(dot_mesh.clone()),
            MeshMaterial2d(dot_mat.clone()),
            Transform::from_xyz(pos.x, pos.y, -0.5),
        ));
    }

    // Tọa độ cột A–T và hàng 1–20
    for col in 0..BOARD_SIZE {
        let letter = (b'A' + col as u8) as char;
        commands.spawn((
            CoordLabel::Col(col),
            Text2d::new(letter.to_string()),
            ui_font(13.0),
            TextColor(LABEL_COLOR),
            Transform::from_xyz(column_center_x(col), BOARD_TOP + 17.0, 0.0),
        ));
    }
    for row in 0..BOARD_SIZE {
        commands.spawn((
            CoordLabel::Row(row),
            Text2d::new((row + 1).to_string()),
            ui_font(13.0),
            TextColor(LABEL_COLOR),
            Transform::from_xyz(BOARD_LEFT - 18.0, row_center_y(row), 0.0),
        ));
    }

    // Ô highlight khi rê chuột
    commands.spawn((
        HoverHighlight,
        Sprite {
            color: Color::srgba(0.88, 0.25, 0.30, 0.20),
            custom_size: Some(Vec2::splat(CELL_SIZE - 3.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.5),
        Visibility::Hidden,
    ));

    // Ô highlight nước đi cuối cùng
    commands.spawn((
        LastMoveHighlight,
        Sprite {
            color: Color::srgba(0.98, 0.74, 0.18, 0.38),
            custom_size: Some(Vec2::splat(CELL_SIZE - 2.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.4),
        Visibility::Hidden,
    ));

    // Quân mờ xem trước khi rê chuột
    let ghost_arm = Vec2::new(CELL_SIZE * 0.62, 4.0);
    for angle in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
        commands.spawn((
            HoverGhost { player: Player::X },
            Sprite {
                color: Color::srgba(0.88, 0.23, 0.29, 0.42),
                custom_size: Some(ghost_arm),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 1.2).with_rotation(Quat::from_rotation_z(angle)),
            Visibility::Hidden,
        ));
    }

    let o_mesh = meshes.add(Annulus::new(CELL_SIZE * 0.22, CELL_SIZE * 0.36));
    let o_material = materials.add(ColorMaterial::from_color(O_COLOR));
    let o_shadow_material =
        materials.add(ColorMaterial::from_color(Color::srgba(0.0, 0.0, 0.0, 0.16)));
    let ghost_o_material = materials.add(ColorMaterial::from_color(Color::srgba(
        0.16, 0.48, 0.92, 0.42,
    )));

    commands.spawn((
        HoverGhost { player: Player::O },
        Mesh2d(o_mesh.clone()),
        MeshMaterial2d(ghost_o_material.clone()),
        Transform::from_xyz(0.0, 0.0, 1.2),
        Visibility::Hidden,
    ));

    commands.insert_resource(PieceAssets {
        o_mesh,
        o_material,
        o_shadow_material,
    });
}

fn spawn_piece(commands: &mut Commands, assets: &PieceAssets, pos: Vec2, player: Player) {
    match player {
        Player::X => {
            let shadow_color = Color::srgba(0.0, 0.0, 0.0, 0.18);
            let arm = Vec2::new(CELL_SIZE * 0.70, 4.2);
            for angle in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
                commands.spawn((
                    BoardPiece,
                    Sprite {
                        color: shadow_color,
                        custom_size: Some(arm),
                        ..default()
                    },
                    Transform::from_xyz(pos.x + 1.0, pos.y - 1.5, 0.9)
                        .with_rotation(Quat::from_rotation_z(angle)),
                ));
                commands.spawn((
                    BoardPiece,
                    Sprite {
                        color: X_COLOR,
                        custom_size: Some(arm),
                        ..default()
                    },
                    Transform::from_xyz(pos.x, pos.y, 1.0)
                        .with_rotation(Quat::from_rotation_z(angle)),
                ));
            }
        }
        Player::O => {
            commands.spawn((
                BoardPiece,
                Mesh2d(assets.o_mesh.clone()),
                MeshMaterial2d(assets.o_shadow_material.clone()),
                Transform::from_xyz(pos.x + 1.0, pos.y - 1.5, 0.9),
            ));
            commands.spawn((
                BoardPiece,
                Mesh2d(assets.o_mesh.clone()),
                MeshMaterial2d(assets.o_material.clone()),
                Transform::from_xyz(pos.x, pos.y, 1.0),
            ));
        }
    }
}

fn clear_pieces_on_new_game(
    mut starts: MessageReader<StartNewGameMessage>,
    mut commands: Commands,
    pieces: Query<Entity, With<BoardPiece>>,
    win_lines: Query<Entity, With<WinLineMarker>>,
) {
    if starts.read().next().is_none() {
        return;
    }
    for entity in &pieces {
        commands.entity(entity).despawn();
    }
    for entity in &win_lines {
        commands.entity(entity).despawn();
    }
}

fn spawn_piece_on_move(
    mut applied: MessageReader<MoveAppliedMessage>,
    game: Res<ActiveGame>,
    assets: Res<PieceAssets>,
    mut commands: Commands,
) {
    for msg in applied.read() {
        // Nếu nước đi đã bị hoàn tác ngay trong cùng khung hình thì bỏ qua.
        if game.board.get(msg.coord) != Some(msg.player) {
            continue;
        }

        spawn_piece(&mut commands, &assets, cell_to_world(msg.coord), msg.player);

        if let GameOutcome::Won(win_line) = msg.outcome {
            spawn_win_line(&mut commands, win_line);
        }
    }
}

fn rebuild_after_undo(
    mut undone: MessageReader<UndoAppliedMessage>,
    game: Res<ActiveGame>,
    assets: Res<PieceAssets>,
    mut commands: Commands,
    pieces: Query<Entity, With<BoardPiece>>,
    win_lines: Query<Entity, With<WinLineMarker>>,
) {
    if undone.read().next().is_none() {
        return;
    }

    for entity in &pieces {
        commands.entity(entity).despawn();
    }
    for entity in &win_lines {
        commands.entity(entity).despawn();
    }

    for row in 0..BOARD_SIZE {
        for col in 0..BOARD_SIZE {
            let coord = CellCoord::new(row, col);
            if let Some(player) = game.board.get(coord) {
                spawn_piece(&mut commands, &assets, cell_to_world(coord), player);
            }
        }
    }
}

fn spawn_win_line(commands: &mut Commands, win_line: WinLine) {
    let start = cell_to_world(win_line.start);
    let end = cell_to_world(win_line.end);
    let delta = end - start;
    let length = delta.length() + CELL_SIZE * 0.65;
    let angle = delta.y.atan2(delta.x);
    let mid = (start + end) * 0.5;

    let color = match win_line.winner {
        Player::X => Color::srgba(0.95, 0.20, 0.26, 0.95),
        Player::O => Color::srgba(0.14, 0.52, 0.96, 0.95),
    };

    commands.spawn((
        WinLineMarker,
        Sprite {
            color: color.with_alpha(0.24),
            custom_size: Some(Vec2::new(length, 18.0)),
            ..default()
        },
        Transform::from_xyz(mid.x, mid.y, 1.8).with_rotation(Quat::from_rotation_z(angle)),
    ));

    commands.spawn((
        WinLineMarker,
        Sprite {
            color,
            custom_size: Some(Vec2::new(length, 7.2)),
            ..default()
        },
        Transform::from_xyz(mid.x, mid.y, 2.0).with_rotation(Quat::from_rotation_z(angle)),
    ));

    commands.spawn((
        WinLineMarker,
        Sprite {
            color: Color::srgba(1.0, 0.97, 0.88, 0.92),
            custom_size: Some(Vec2::new(length - 4.0, 2.4)),
            ..default()
        },
        Transform::from_xyz(mid.x, mid.y, 2.1).with_rotation(Quat::from_rotation_z(angle)),
    ));
}

fn update_hover_visuals(
    game: Res<ActiveGame>,
    state: Res<State<AppState>>,
    mut cell_query: HoverCellQuery,
    mut ghost_query: HoverGhostQuery,
) {
    let active = *state.get() == AppState::Playing
        && game.outcome == GameOutcome::InProgress
        && game.is_human_turn();
    let hovered = if active {
        game.hovered_cell
            .filter(|coord| game.board.is_empty(*coord))
    } else {
        None
    };

    let Some(coord) = hovered else {
        if let Ok((_, _, mut visibility)) = cell_query.single_mut() {
            *visibility = Visibility::Hidden;
        }
        for (_, _, mut visibility) in &mut ghost_query {
            *visibility = Visibility::Hidden;
        }
        return;
    };

    let pos = cell_to_world(coord);
    if let Ok((mut transform, mut sprite, mut visibility)) = cell_query.single_mut() {
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        sprite.color = match game.current_player {
            Player::X => Color::srgba(0.88, 0.23, 0.29, 0.22),
            Player::O => Color::srgba(0.16, 0.48, 0.92, 0.22),
        };
        *visibility = Visibility::Visible;
    }

    for (ghost, mut transform, mut visibility) in &mut ghost_query {
        if ghost.player == game.current_player {
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

fn update_last_move_highlight(
    game: Res<ActiveGame>,
    state: Res<State<AppState>>,
    mut query: Query<(&mut Transform, &mut Visibility), With<LastMoveHighlight>>,
) {
    if !game.is_changed() && !state.is_changed() {
        return;
    }

    let Ok((mut transform, mut visibility)) = query.single_mut() else {
        return;
    };

    if *state.get() == AppState::Menu {
        *visibility = Visibility::Hidden;
        return;
    }

    if let Some(coord) = game.last_move {
        let pos = cell_to_world(coord);
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        *visibility = Visibility::Visible;
    } else {
        *visibility = Visibility::Hidden;
    }
}

fn update_coord_labels(
    game: Res<ActiveGame>,
    state: Res<State<AppState>>,
    mut labels: Query<(&CoordLabel, &mut TextColor)>,
) {
    if !game.is_changed() && !state.is_changed() {
        return;
    }

    let hovered = if *state.get() == AppState::Playing {
        game.hovered_cell
    } else {
        None
    };
    let last_move = if *state.get() == AppState::Menu {
        None
    } else {
        game.last_move
    };

    for (label, mut color) in &mut labels {
        let is_hovered = match *label {
            CoordLabel::Col(col) => hovered.is_some_and(|coord| coord.col == col),
            CoordLabel::Row(row) => hovered.is_some_and(|coord| coord.row == row),
        };
        let is_last = match *label {
            CoordLabel::Col(col) => last_move.is_some_and(|coord| coord.col == col),
            CoordLabel::Row(row) => last_move.is_some_and(|coord| coord.row == row),
        };

        let next = if is_hovered {
            LABEL_HOVER_COLOR
        } else if is_last {
            LABEL_LAST_COLOR
        } else {
            LABEL_COLOR
        };
        if color.0 != next {
            color.0 = next;
        }
    }
}
