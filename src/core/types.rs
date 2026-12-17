pub const BOARD_SIZE: usize = 20;
pub const WIN_LENGTH: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Player {
    X,
    O,
}

impl Player {
    #[inline]
    pub fn opponent(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Player::X => "X",
            Player::O => "O",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameMode {
    #[default]
    TwoPlayers,
    VsBot,
}

impl GameMode {
    pub fn label(self) -> &'static str {
        match self {
            GameMode::TwoPlayers => "2 Người (Local)",
            GameMode::VsBot => "Chơi với Bot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "Dễ",
            Difficulty::Medium => "Trung bình",
            Difficulty::Hard => "Khó",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Difficulty::Easy => "Bot chỉ nhìn trước 1 nước, dễ bị đánh bại bằng đòn đôi.",
            Difficulty::Medium => "Bot tính trước 2 nước, phản xạ tốt trước các đòn cơ bản.",
            Difficulty::Hard => "Bot tính trước nhiều nước, ưu tiên tấn công và chặn đòn hiểm.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameConfig {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    /// Quân của người chơi khi đấu với Bot (X luôn đi trước).
    pub human_player: Player,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::TwoPlayers,
            difficulty: Difficulty::Medium,
            human_player: Player::X,
        }
    }
}

impl GameConfig {
    pub fn bot_player(self) -> Option<Player> {
        match self.mode {
            GameMode::TwoPlayers => None,
            GameMode::VsBot => Some(self.human_player.opponent()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellCoord {
    pub row: usize,
    pub col: usize,
}

impl CellCoord {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

/// Tọa độ hiển thị thân thiện: cột A–T, hàng 1–20 (ví dụ "H10").
pub fn coord_label(coord: CellCoord) -> String {
    let col = (b'A' + coord.col as u8) as char;
    format!("{}{}", col, coord.row + 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinLine {
    pub start: CellCoord,
    pub end: CellCoord,
    pub winner: Player,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameOutcome {
    #[default]
    InProgress,
    Won(WinLine),
    Draw,
}
