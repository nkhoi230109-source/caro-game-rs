mod core;
mod game;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use game::GameCorePlugin;
use game::audio::GameAudioPlugin;
use game::board_view::BoardPlugin;
use game::bot_system::BotPlugin;
use game::input::InputPlugin;
use game::ui::UiPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Cờ Caro 20×20 — Rust + Bevy".to_string(),
                resolution: WindowResolution::new(840, 760),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.08, 0.10, 0.14)))
        .add_plugins((
            GameCorePlugin,
            BoardPlugin,
            InputPlugin,
            BotPlugin,
            UiPlugin,
            GameAudioPlugin,
        ))
        .run();
}
