use bevy::{
    app::AppExit,
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button, observe},
};

use crate::core::types::{Difficulty, GameConfig, GameMode, GameOutcome, Player, coord_label};
use crate::game::{
    ActiveGame, AppState, GameUpdateSet, StartNewGameMessage, UndoRequestMessage, ui_font,
};

const BG_OVERLAY: Color = Color::srgba(0.045, 0.06, 0.095, 0.93);
const CARD_BG: Color = Color::srgb(0.11, 0.14, 0.20);
const CARD_BORDER: Color = Color::srgb(0.24, 0.30, 0.42);
const HUD_BG: Color = Color::srgba(0.10, 0.13, 0.19, 0.96);

const TEXT_MAIN: Color = Color::srgb(0.94, 0.96, 1.0);
const TEXT_MUTED: Color = Color::srgb(0.62, 0.68, 0.79);
const TEXT_DIM: Color = Color::srgb(0.46, 0.52, 0.63);
const X_COLOR: Color = Color::srgb(0.96, 0.42, 0.47);
const O_COLOR: Color = Color::srgb(0.38, 0.68, 0.98);
const DRAW_COLOR: Color = Color::srgb(0.96, 0.80, 0.34);

const BTN_PRIMARY: Color = Color::srgb(0.22, 0.42, 0.78);
const BTN_PRIMARY_HOVER: Color = Color::srgb(0.28, 0.50, 0.88);
const BTN_OPTION: Color = Color::srgb(0.15, 0.19, 0.27);
const BTN_OPTION_HOVER: Color = Color::srgb(0.21, 0.27, 0.38);
const BTN_SELECTED: Color = Color::srgb(0.22, 0.42, 0.78);
const BTN_SELECTED_HOVER: Color = Color::srgb(0.29, 0.51, 0.89);
const BTN_NEUTRAL: Color = Color::srgb(0.19, 0.23, 0.32);
const BTN_NEUTRAL_HOVER: Color = Color::srgb(0.27, 0.32, 0.43);
const BTN_UNDO: Color = Color::srgb(0.20, 0.31, 0.47);
const BTN_UNDO_HOVER: Color = Color::srgb(0.27, 0.41, 0.60);
const BTN_DISABLED: Color = Color::srgb(0.12, 0.15, 0.21);
const BTN_PRESS: Color = Color::srgb(0.12, 0.26, 0.48);
const SELECTED_BORDER: Color = Color::srgba(0.58, 0.78, 1.0, 0.85);

#[derive(Resource, Debug, Clone, Copy, Default)]
struct MenuSelection {
    config: GameConfig,
    help_open: bool,
}

#[derive(Component)]
struct HudStatusText;

#[derive(Component)]
struct HudMoveCountText;

#[derive(Component)]
struct HudModeText;

#[derive(Component)]
struct UndoButton;

#[derive(Component)]
struct UndoButtonText;

#[derive(Component)]
struct BotOptionsPanel;

#[derive(Component)]
struct HelpOverlay;

#[derive(Component)]
struct MenuHintText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum MenuChoice {
    Mode(GameMode),
    Difficulty(Difficulty),
    Side(Player),
}

#[derive(Component, Clone, Copy)]
struct ButtonPalette {
    normal: Color,
    hover: Color,
    press: Color,
}

type HudStatusQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextColor),
    (
        With<HudStatusText>,
        Without<HudMoveCountText>,
        Without<HudModeText>,
    ),
>;

type HudMoveQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<HudMoveCountText>,
        Without<HudStatusText>,
        Without<HudModeText>,
    ),
>;

type HudModeQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<HudModeText>,
        Without<HudStatusText>,
        Without<HudMoveCountText>,
    ),
>;

type ButtonStyleQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &'static ButtonPalette,
        &'static mut BackgroundColor,
    ),
>;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuSelection>()
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(OnEnter(AppState::GameOver), spawn_game_over)
            .add_systems(
                Update,
                (
                    handle_menu_shortcuts.run_if(in_state(AppState::Menu)),
                    sync_menu_ui.run_if(in_state(AppState::Menu)),
                    update_hud_status
                        .run_if(in_state(AppState::Playing))
                        .after(GameUpdateSet),
                    update_undo_buttons.after(GameUpdateSet),
                    style_buttons,
                )
                    .chain(),
            );
    }
}

fn spawn_menu(mut commands: Commands, selection: Res<MenuSelection>) {
    commands.spawn((
        DespawnOnExit(AppState::Menu),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(BG_OVERLAY),
        children![
            menu_card(selection.config),
            help_overlay(selection.help_open),
        ],
    ));
}

fn menu_card(config: GameConfig) -> impl Bundle {
    let panel_display = if config.mode == GameMode::VsBot {
        Display::Flex
    } else {
        Display::None
    };

    (
        Node {
            width: px(584),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            padding: UiRect::axes(px(32), px(28)),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(20)),
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(CARD_BG),
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.55),
            px(0),
            px(12),
            px(0),
            px(32),
        ),
        children![
            (
                Text::new("CỜ CARO 20×20"),
                ui_font(36.0),
                TextColor(TEXT_MAIN),
            ),
            (Text::new("CHỌN CHẾ ĐỘ"), ui_font(11.5), TextColor(TEXT_DIM),),
            (
                Node {
                    width: percent(100),
                    column_gap: px(14),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![
                    (
                        mode_option_button("2 Người chơi", MenuChoice::Mode(GameMode::TwoPlayers)),
                        observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                            selection.config.mode = GameMode::TwoPlayers;
                        }),
                    ),
                    (
                        mode_option_button("Đấu với Bot", MenuChoice::Mode(GameMode::VsBot)),
                        observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                            selection.config.mode = GameMode::VsBot;
                        }),
                    ),
                ],
            ),
            (
                BotOptionsPanel,
                Node {
                    display: panel_display,
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.30, 0.38, 0.52, 0.65)),
                BackgroundColor(Color::srgba(0.06, 0.09, 0.14, 0.55)),
                children![
                    (
                        Node {
                            width: percent(100),
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        },
                        children![
                            option_row_label("Độ khó"),
                            (
                                choice_button("Dễ", MenuChoice::Difficulty(Difficulty::Easy), 82.0),
                                observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                                    selection.config.difficulty = Difficulty::Easy;
                                }),
                            ),
                            (
                                choice_button(
                                    "Trung bình",
                                    MenuChoice::Difficulty(Difficulty::Medium),
                                    82.0,
                                ),
                                observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                                    selection.config.difficulty = Difficulty::Medium;
                                }),
                            ),
                            (
                                choice_button(
                                    "Khó",
                                    MenuChoice::Difficulty(Difficulty::Hard),
                                    82.0
                                ),
                                observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                                    selection.config.difficulty = Difficulty::Hard;
                                }),
                            ),
                        ],
                    ),
                    (
                        Node {
                            width: percent(100),
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        },
                        children![
                            option_row_label("Phe của bạn"),
                            (
                                choice_button("X (Đi trước)", MenuChoice::Side(Player::X), 126.0,),
                                observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                                    selection.config.human_player = Player::X;
                                }),
                            ),
                            (
                                choice_button("O (Đi sau)", MenuChoice::Side(Player::O), 126.0,),
                                observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                                    selection.config.human_player = Player::O;
                                }),
                            ),
                        ],
                    ),
                    (
                        MenuHintText,
                        Text::new(menu_hint(config)),
                        ui_font(11.5),
                        TextColor(TEXT_DIM),
                    ),
                ],
            ),
            (
                primary_button("Bắt đầu chơi", percent(100)),
                observe(
                    |_: On<Activate>,
                     selection: Res<MenuSelection>,
                     mut start: MessageWriter<StartNewGameMessage>| {
                        start.write(StartNewGameMessage {
                            config: selection.config,
                        });
                    },
                ),
            ),
            (
                Node {
                    width: percent(100),
                    column_gap: px(14),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![
                    (
                        secondary_button("Hướng dẫn", 252.0),
                        observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                            selection.help_open = true;
                        }),
                    ),
                    (
                        secondary_button("Thoát game", 252.0),
                        observe(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                            exit.write(AppExit::Success);
                        }),
                    ),
                ],
            ),
            (
                Text::new(
                    "Chuột trái: đặt quân   •   R: chơi lại   •   U: hoàn tác   •   Esc: menu",
                ),
                ui_font(11.5),
                TextColor(TEXT_DIM),
            ),
        ],
    )
}

fn help_overlay(open: bool) -> impl Bundle {
    (
        HelpOverlay,
        Node {
            display: if open { Display::Flex } else { Display::None },
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.82)),
        children![(
            Node {
                width: px(560),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(12),
                padding: UiRect::all(px(28)),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            BorderColor::all(CARD_BORDER),
            BackgroundColor(CARD_BG),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.55),
                px(0),
                px(10),
                px(0),
                px(28),
            ),
            children![
                (
                    Text::new("Hướng dẫn chơi"),
                    ui_font(25.0),
                    TextColor(TEXT_MAIN),
                ),
                (
                    Text::new(
                        "• Nối 5 quân liên tiếp theo hàng ngang, dọc hoặc chéo.\n• Cột A–T và hàng 1–20 quanh bàn giúp bạn xác định từng ô.\n• Ô vàng đánh dấu nước gần nhất; ô sáng là vị trí đang rê chuột.\n• Khi ván kết thúc, đường kẻ màu sẽ nối 5 quân thắng.",
                    ),
                    ui_font(13.5),
                    TextColor(TEXT_MUTED),
                ),
                (Text::new("PHÍM TẮT"), ui_font(11.5), TextColor(TEXT_DIM),),
                (
                    Text::new(
                        "R — Chơi lại ván mới với cùng cấu hình\nU / Ctrl+Z — Hoàn tác nước đi\nEsc — Về Menu chính",
                    ),
                    ui_font(13.5),
                    TextColor(TEXT_MUTED),
                ),
                (
                    Text::new(
                        "Mỗi bên có 3 lần Hoàn tác. Khi đấu với Bot, Hoàn tác sẽ lùi cả nước của Bot để bạn đánh lại.",
                    ),
                    ui_font(12.0),
                    TextColor(TEXT_DIM),
                ),
                (
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(px(4)),
                        ..default()
                    },
                    children![(
                        primary_button("Đã hiểu", px(180)),
                        observe(|_: On<Activate>, mut selection: ResMut<MenuSelection>| {
                            selection.help_open = false;
                        }),
                    )],
                ),
            ],
        )],
    )
}

fn option_row_label(label: &str) -> impl Bundle {
    (
        Text::new(label),
        ui_font(12.5),
        TextColor(TEXT_MUTED),
        Node {
            width: px(98),
            ..default()
        },
    )
}

fn mode_option_button(label: &str, choice: MenuChoice) -> impl Bundle {
    (
        Button,
        choice,
        ButtonPalette {
            normal: BTN_OPTION,
            hover: BTN_OPTION_HOVER,
            press: BTN_PRESS,
        },
        Hovered::default(),
        Node {
            width: px(252),
            height: px(54),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(11)),
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(BTN_OPTION),
        children![(Text::new(label), ui_font(16.5), TextColor(TEXT_MAIN),)],
    )
}

fn choice_button(label: &str, choice: MenuChoice, width: f32) -> impl Bundle {
    (
        Button,
        choice,
        ButtonPalette {
            normal: BTN_OPTION,
            hover: BTN_OPTION_HOVER,
            press: BTN_PRESS,
        },
        Hovered::default(),
        Node {
            width: px(width),
            height: px(38),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(BTN_OPTION),
        children![(Text::new(label), ui_font(12.5), TextColor(TEXT_MAIN),)],
    )
}

fn primary_button(label: &str, width: Val) -> impl Bundle {
    (
        Button,
        ButtonPalette {
            normal: BTN_PRIMARY,
            hover: BTN_PRIMARY_HOVER,
            press: BTN_PRESS,
        },
        Hovered::default(),
        Node {
            width,
            height: px(50),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.18)),
        BackgroundColor(BTN_PRIMARY),
        children![(Text::new(label), ui_font(17.5), TextColor(Color::WHITE),)],
    )
}

fn secondary_button(label: &str, width: f32) -> impl Bundle {
    (
        Button,
        ButtonPalette {
            normal: BTN_NEUTRAL,
            hover: BTN_NEUTRAL_HOVER,
            press: BTN_PRESS,
        },
        Hovered::default(),
        Node {
            width: px(width),
            height: px(44),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(9)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(BTN_NEUTRAL),
        children![(Text::new(label), ui_font(14.5), TextColor(TEXT_MAIN),)],
    )
}

fn small_button(label: &str) -> impl Bundle {
    (
        Button,
        ButtonPalette {
            normal: BTN_NEUTRAL,
            hover: BTN_NEUTRAL_HOVER,
            press: BTN_PRESS,
        },
        Hovered::default(),
        Node {
            height: px(32),
            padding: UiRect::horizontal(px(11)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(BTN_NEUTRAL),
        children![(Text::new(label), ui_font(12.5), TextColor(TEXT_MAIN),)],
    )
}

fn undo_button() -> impl Bundle {
    (
        UndoButton,
        Button,
        ButtonPalette {
            normal: BTN_DISABLED,
            hover: BTN_DISABLED,
            press: BTN_DISABLED,
        },
        Hovered::default(),
        InteractionDisabled,
        Node {
            height: px(32),
            padding: UiRect::horizontal(px(11)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(CARD_BORDER),
        BackgroundColor(BTN_DISABLED),
        children![(
            UndoButtonText,
            Text::new("Hoàn tác (U)"),
            ui_font(12.5),
            TextColor(TEXT_DIM),
        )],
    )
}

fn spawn_hud(mut commands: Commands, game: Res<ActiveGame>) {
    let (status, status_color) = hud_status(&game);

    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Node {
            width: percent(100),
            padding: UiRect::axes(px(18), px(10)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: px(800),
                height: px(60),
                padding: UiRect::horizontal(px(16)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(13)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(12),
                ..default()
            },
            BorderColor::all(CARD_BORDER),
            BackgroundColor(HUD_BG),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.35),
                px(0),
                px(4),
                px(0),
                px(14),
            ),
            children![
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        ..default()
                    },
                    children![
                        (
                            HudModeText,
                            Text::new(hud_mode_label(&game)),
                            ui_font(13.0),
                            TextColor(TEXT_MUTED),
                        ),
                        (
                            HudMoveCountText,
                            Text::new(hud_move_text(&game)),
                            ui_font(11.5),
                            TextColor(TEXT_DIM),
                        ),
                    ],
                ),
                (
                    HudStatusText,
                    Text::new(status),
                    ui_font(17.0),
                    TextColor(status_color),
                ),
                (
                    Node {
                        column_gap: px(8),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        (
                            undo_button(),
                            observe(|_: On<Activate>, mut undo: MessageWriter<UndoRequestMessage>| {
                                undo.write(UndoRequestMessage);
                            }),
                        ),
                        (
                            small_button("Chơi lại (R)"),
                            observe(
                                |_: On<Activate>,
                                 game: Res<ActiveGame>,
                                 mut start: MessageWriter<StartNewGameMessage>| {
                                    start.write(game.restart_message());
                                }
                            ),
                        ),
                        (
                            small_button("Menu (Esc)"),
                            observe(|_: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                                next.set(AppState::Menu);
                            }),
                        ),
                    ],
                ),
            ],
        )],
    ));
}

fn spawn_game_over(mut commands: Commands, game: Res<ActiveGame>) {
    let (title, subtitle, color) = game_over_text(&game);

    commands.spawn((
        DespawnOnExit(AppState::GameOver),
        Node {
            width: percent(100),
            padding: UiRect::axes(px(18), px(10)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: px(800),
                min_height: px(64),
                padding: UiRect::horizontal(px(18)),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(13)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(12),
                ..default()
            },
            BorderColor::all(color.with_alpha(0.65)),
            BackgroundColor(HUD_BG),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0),
                px(6),
                px(0),
                px(18),
            ),
            children![
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        ..default()
                    },
                    children![
                        (Text::new(title), ui_font(21.0), TextColor(color),),
                        (Text::new(subtitle), ui_font(11.5), TextColor(TEXT_DIM),),
                    ],
                ),
                (
                    Node {
                        column_gap: px(8),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        (
                            undo_button(),
                            observe(|_: On<Activate>, mut undo: MessageWriter<UndoRequestMessage>| {
                                undo.write(UndoRequestMessage);
                            }),
                        ),
                        (
                            small_button("Chơi lại (R)"),
                            observe(
                                |_: On<Activate>,
                                 game: Res<ActiveGame>,
                                 mut start: MessageWriter<StartNewGameMessage>| {
                                    start.write(game.restart_message());
                                }
                            ),
                        ),
                        (
                            small_button("Về Menu (Esc)"),
                            observe(|_: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                                next.set(AppState::Menu);
                            }),
                        ),
                    ],
                ),
            ],
        )],
    ));
}

fn hud_mode_label(game: &ActiveGame) -> String {
    let config = &game.config;
    match config.mode {
        GameMode::TwoPlayers => format!(
            "{} • Undo X:{} O:{}",
            config.mode.label(),
            game.undo_remaining(Player::X),
            game.undo_remaining(Player::O)
        ),
        GameMode::VsBot => format!(
            "{} • {} • Bạn cầm {}",
            config.mode.label(),
            config.difficulty.label(),
            config.human_player.label()
        ),
    }
}

fn hud_move_text(game: &ActiveGame) -> String {
    match game.last_move {
        Some(coord) => format!(
            "Nước đi: {} • Nước cuối: {}",
            game.board.move_count(),
            coord_label(coord)
        ),
        None => "Nước đi: 0".to_string(),
    }
}

fn hud_status(game: &ActiveGame) -> (String, Color) {
    let color = match game.current_player {
        Player::X => X_COLOR,
        Player::O => O_COLOR,
    };
    let text = match game.config.mode {
        GameMode::TwoPlayers => format!("● Lượt: {}", game.current_player.label()),
        GameMode::VsBot => {
            if game.current_player == game.config.human_player {
                format!("● Lượt: {} — Bạn", game.current_player.label())
            } else {
                format!("● Lượt: {} — Bot đang nghĩ...", game.current_player.label())
            }
        }
    };
    (text, color)
}

fn game_over_text(game: &ActiveGame) -> (String, String, Color) {
    let move_count = game.board.move_count();
    let last_move = game
        .last_move
        .map(|coord| format!(" • Nước cuối: {}", coord_label(coord)))
        .unwrap_or_default();

    match game.outcome {
        GameOutcome::Won(win_line) => {
            let color = match win_line.winner {
                Player::X => X_COLOR,
                Player::O => O_COLOR,
            };
            let title = match game.config.mode {
                GameMode::VsBot if Some(win_line.winner) == game.bot_player() => {
                    format!("Bot ({}) thắng!", win_line.winner.label())
                }
                GameMode::VsBot => format!("Bạn ({}) thắng!", win_line.winner.label()),
                GameMode::TwoPlayers => {
                    format!("Người chơi {} thắng!", win_line.winner.label())
                }
            };
            (title, format!("{move_count} nước đi{last_move}"), color)
        }
        GameOutcome::Draw => (
            "Hòa! Bàn cờ đã kín.".to_string(),
            format!("{move_count} nước đi • Không còn ô trống"),
            DRAW_COLOR,
        ),
        GameOutcome::InProgress => (
            "Ván đấu kết thúc".to_string(),
            format!("{move_count} nước đi"),
            TEXT_MAIN,
        ),
    }
}

fn menu_hint(config: GameConfig) -> String {
    let bot = config.human_player.opponent();
    format!(
        "Bạn cầm {} • Bot cầm {}\n{}",
        config.human_player.label(),
        bot.label(),
        config.difficulty.description()
    )
}

fn handle_menu_shortcuts(keys: Res<ButtonInput<KeyCode>>, mut selection: ResMut<MenuSelection>) {
    if keys.just_pressed(KeyCode::Escape) && selection.help_open {
        selection.help_open = false;
    }
}

fn sync_menu_ui(
    selection: Res<MenuSelection>,
    mut choices: Query<(&MenuChoice, &mut ButtonPalette, &mut BorderColor)>,
    mut panels: Query<&mut Node, (With<BotOptionsPanel>, Without<HelpOverlay>)>,
    mut overlays: Query<&mut Node, (With<HelpOverlay>, Without<BotOptionsPanel>)>,
    mut hints: Query<&mut Text, With<MenuHintText>>,
) {
    let config = selection.config;

    for (choice, mut palette, mut border) in &mut choices {
        let selected = match *choice {
            MenuChoice::Mode(mode) => mode == config.mode,
            MenuChoice::Difficulty(difficulty) => difficulty == config.difficulty,
            MenuChoice::Side(side) => side == config.human_player,
        };
        let (normal, hover) = if selected {
            (BTN_SELECTED, BTN_SELECTED_HOVER)
        } else {
            (BTN_OPTION, BTN_OPTION_HOVER)
        };
        *palette = ButtonPalette {
            normal,
            hover,
            press: BTN_PRESS,
        };
        *border = BorderColor::all(if selected {
            SELECTED_BORDER
        } else {
            CARD_BORDER
        });
    }

    let panel_display = if config.mode == GameMode::VsBot {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panels {
        if node.display != panel_display {
            node.display = panel_display;
        }
    }

    let overlay_display = if selection.help_open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut overlays {
        if node.display != overlay_display {
            node.display = overlay_display;
        }
    }

    if let Ok(mut text) = hints.single_mut() {
        let hint = menu_hint(config);
        if **text != hint {
            **text = hint;
        }
    }
}

fn update_hud_status(
    game: Res<ActiveGame>,
    mut status_query: HudStatusQuery,
    mut move_query: HudMoveQuery,
    mut mode_query: HudModeQuery,
) {
    if let Ok((mut text, mut color)) = status_query.single_mut() {
        let (status, next_color) = hud_status(&game);
        if **text != status {
            **text = status;
        }
        if color.0 != next_color {
            color.0 = next_color;
        }
    }

    if let Ok(mut text) = move_query.single_mut() {
        let next = hud_move_text(&game);
        if **text != next {
            **text = next;
        }
    }

    if let Ok(mut text) = mode_query.single_mut() {
        let next = hud_mode_label(&game);
        if **text != next {
            **text = next;
        }
    }
}

fn update_undo_buttons(
    game: Res<ActiveGame>,
    state: Res<State<AppState>>,
    mut commands: Commands,
    mut buttons: Query<(Entity, &mut ButtonPalette, Has<InteractionDisabled>), With<UndoButton>>,
    mut labels: Query<(&mut Text, &mut TextColor), With<UndoButtonText>>,
) {
    let enabled = game.can_undo() && matches!(state.get(), AppState::Playing | AppState::GameOver);
    let label = format!("Hoàn tác (U) • {}", game.undo_quota());

    for (entity, mut palette, disabled) in &mut buttons {
        *palette = if enabled {
            ButtonPalette {
                normal: BTN_UNDO,
                hover: BTN_UNDO_HOVER,
                press: BTN_PRESS,
            }
        } else {
            ButtonPalette {
                normal: BTN_DISABLED,
                hover: BTN_DISABLED,
                press: BTN_DISABLED,
            }
        };

        if enabled && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !enabled && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }

    for (mut text, mut color) in &mut labels {
        if **text != label {
            **text = label.clone();
        }
        let next = if enabled { TEXT_MAIN } else { TEXT_DIM };
        if color.0 != next {
            color.0 = next;
        }
    }
}

fn style_buttons(mut query: ButtonStyleQuery) {
    for (hovered, pressed, disabled, palette, mut background) in &mut query {
        let color = if disabled {
            palette.normal
        } else if pressed {
            palette.press
        } else if hovered.get() {
            palette.hover
        } else {
            palette.normal
        };
        *background = BackgroundColor(color);
    }
}
