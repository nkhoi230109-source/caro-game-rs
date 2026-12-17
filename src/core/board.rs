use super::types::{BOARD_SIZE, CellCoord, GameOutcome, Player, WIN_LENGTH, WinLine};

const CELL_COUNT: usize = BOARD_SIZE * BOARD_SIZE;

const DIRECTIONS: [(isize, isize); 4] = [
    (0, 1),  // Ngang
    (1, 0),  // Dọc
    (1, 1),  // Chéo chính
    (1, -1), // Chéo phụ
];

#[derive(Debug, Clone)]
pub struct Board {
    cells: [Option<Player>; CELL_COUNT],
    /// Số quân đã đánh trong bán kính Chebyshev 1 quanh mỗi ô.
    near1: [u8; CELL_COUNT],
    /// Số quân đã đánh trong bán kính Chebyshev 2 quanh mỗi ô.
    near2: [u8; CELL_COUNT],
    move_count: usize,
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub fn new() -> Self {
        Self {
            cells: [None; CELL_COUNT],
            near1: [0; CELL_COUNT],
            near2: [0; CELL_COUNT],
            move_count: 0,
        }
    }

    #[inline]
    pub fn in_bounds(row: isize, col: isize) -> bool {
        (0..BOARD_SIZE as isize).contains(&row) && (0..BOARD_SIZE as isize).contains(&col)
    }

    #[inline]
    fn idx(coord: CellCoord) -> usize {
        coord.row * BOARD_SIZE + coord.col
    }

    #[inline]
    pub fn cells(&self) -> &[Option<Player>; CELL_COUNT] {
        &self.cells
    }

    #[inline]
    pub fn get(&self, coord: CellCoord) -> Option<Player> {
        self.cells[Self::idx(coord)]
    }

    #[inline]
    pub fn is_empty(&self, coord: CellCoord) -> bool {
        self.get(coord).is_none()
    }

    #[inline]
    pub fn move_count(&self) -> usize {
        self.move_count
    }

    #[inline]
    pub fn is_full(&self) -> bool {
        self.move_count >= CELL_COUNT
    }

    pub fn place_stone(
        &mut self,
        coord: CellCoord,
        player: Player,
    ) -> Result<GameOutcome, &'static str> {
        if coord.row >= BOARD_SIZE || coord.col >= BOARD_SIZE {
            return Err("Tọa độ nằm ngoài bàn cờ");
        }
        let idx = Self::idx(coord);
        if self.cells[idx].is_some() {
            return Err("Ô đã có quân");
        }
        self.cells[idx] = Some(player);
        self.move_count += 1;
        self.adjust_neighbor_counts(coord, 1);

        if let Some(win_line) = self.check_win_at(coord, player) {
            return Ok(GameOutcome::Won(win_line));
        }
        if self.is_full() {
            return Ok(GameOutcome::Draw);
        }
        Ok(GameOutcome::InProgress)
    }

    pub fn undo_stone(&mut self, coord: CellCoord) {
        let idx = Self::idx(coord);
        if self.cells[idx].is_some() {
            self.cells[idx] = None;
            self.move_count -= 1;
            self.adjust_neighbor_counts(coord, -1);
        }
    }

    fn adjust_neighbor_counts(&mut self, coord: CellCoord, delta: i8) {
        let row = coord.row as isize;
        let col = coord.col as isize;

        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = row + dr;
                let nc = col + dc;
                if Self::in_bounds(nr, nc) {
                    let idx = nr as usize * BOARD_SIZE + nc as usize;
                    if delta > 0 {
                        self.near1[idx] += 1;
                    } else {
                        self.near1[idx] -= 1;
                    }
                }
            }
        }

        for dr in -2..=2 {
            for dc in -2..=2 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = row + dr;
                let nc = col + dc;
                if Self::in_bounds(nr, nc) {
                    let idx = nr as usize * BOARD_SIZE + nc as usize;
                    if delta > 0 {
                        self.near2[idx] += 1;
                    } else {
                        self.near2[idx] -= 1;
                    }
                }
            }
        }
    }

    /// Kiểm tra thắng 5 quân liên tiếp đi qua `origin`.
    pub fn check_win_at(&self, origin: CellCoord, player: Player) -> Option<WinLine> {
        for &(dr, dc) in &DIRECTIONS {
            let mut start = origin;
            let mut end = origin;
            let mut count = 1usize;

            // Mở rộng về phía dương
            let mut r = origin.row as isize + dr;
            let mut c = origin.col as isize + dc;
            while Self::in_bounds(r, c) {
                let next = CellCoord::new(r as usize, c as usize);
                if self.get(next) == Some(player) {
                    end = next;
                    count += 1;
                    r += dr;
                    c += dc;
                } else {
                    break;
                }
            }

            // Mở rộng về phía âm
            let mut r = origin.row as isize - dr;
            let mut c = origin.col as isize - dc;
            while Self::in_bounds(r, c) {
                let prev = CellCoord::new(r as usize, c as usize);
                if self.get(prev) == Some(player) {
                    start = prev;
                    count += 1;
                    r -= dr;
                    c -= dc;
                } else {
                    break;
                }
            }

            if count >= WIN_LENGTH {
                return Some(WinLine {
                    start,
                    end,
                    winner: player,
                });
            }
        }
        None
    }

    /// Trả về danh sách các ô trống nằm trong bán kính `radius` quanh các quân đã đánh.
    /// Nhờ bộ đếm lân cận, mỗi lần sinh ứng viên chỉ cần quét 400 ô.
    pub fn candidate_moves(&self, radius: usize) -> Vec<CellCoord> {
        if self.move_count == 0 {
            if radius == 0 {
                return Vec::new();
            }
            let center = BOARD_SIZE / 2;
            return vec![CellCoord::new(center, center)];
        }

        match radius {
            1 => self.collect_candidates(&self.near1),
            2 => self.collect_candidates(&self.near2),
            _ => self.collect_candidates_generic(radius),
        }
    }

    fn collect_candidates(&self, near: &[u8; CELL_COUNT]) -> Vec<CellCoord> {
        let mut candidates = Vec::new();
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                let idx = row * BOARD_SIZE + col;
                if self.cells[idx].is_none() && near[idx] > 0 {
                    candidates.push(CellCoord::new(row, col));
                }
            }
        }
        candidates
    }

    fn collect_candidates_generic(&self, radius: usize) -> Vec<CellCoord> {
        let mut seen = [false; CELL_COUNT];
        let mut candidates = Vec::new();
        let rad = radius as isize;

        for r in 0..BOARD_SIZE {
            for c in 0..BOARD_SIZE {
                if self.cells[r * BOARD_SIZE + c].is_none() {
                    continue;
                }
                for dr in -rad..=rad {
                    for dc in -rad..=rad {
                        let nr = r as isize + dr;
                        let nc = c as isize + dc;
                        if Self::in_bounds(nr, nc) {
                            let idx = nr as usize * BOARD_SIZE + nc as usize;
                            if !seen[idx] && self.cells[idx].is_none() {
                                seen[idx] = true;
                                candidates.push(CellCoord::new(nr as usize, nc as usize));
                            }
                        }
                    }
                }
            }
        }
        candidates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_horizontal_and_diagonal_wins() {
        let mut board = Board::new();
        for c in 3..8 {
            let outcome = board.place_stone(CellCoord::new(10, c), Player::X).unwrap();
            if c < 7 {
                assert_eq!(outcome, GameOutcome::InProgress);
            } else {
                assert!(matches!(outcome, GameOutcome::Won(w) if w.winner == Player::X));
            }
        }

        let mut diag = Board::new();
        for i in 0..5 {
            let outcome = diag.place_stone(CellCoord::new(i, i), Player::O).unwrap();
            if i == 4 {
                assert!(matches!(outcome, GameOutcome::Won(w) if w.winner == Player::O));
            }
        }
    }

    #[test]
    fn detects_anti_diagonal_and_vertical_wins() {
        let mut board = Board::new();
        for i in 0..5 {
            board
                .place_stone(CellCoord::new(4 + i, 12 - i), Player::X)
                .unwrap();
        }
        let outcome = board.place_stone(CellCoord::new(9, 7), Player::X).unwrap();
        assert!(matches!(outcome, GameOutcome::Won(w) if w.winner == Player::X));

        let mut vertical = Board::new();
        for r in 0..4 {
            vertical
                .place_stone(CellCoord::new(r, 6), Player::O)
                .unwrap();
        }
        assert_eq!(
            vertical
                .place_stone(CellCoord::new(4, 6), Player::O)
                .unwrap(),
            GameOutcome::Won(WinLine {
                start: CellCoord::new(0, 6),
                end: CellCoord::new(4, 6),
                winner: Player::O,
            })
        );
    }

    #[test]
    fn rejects_occupied_cell_and_out_of_bounds() {
        let mut board = Board::new();
        board.place_stone(CellCoord::new(5, 5), Player::X).unwrap();
        assert!(board.place_stone(CellCoord::new(5, 5), Player::O).is_err());
        assert!(board.place_stone(CellCoord::new(20, 0), Player::O).is_err());
    }

    #[test]
    fn undo_restores_move_count_and_candidates() {
        let mut board = Board::new();
        assert_eq!(board.candidate_moves(2), vec![CellCoord::new(10, 10)]);

        let stone = CellCoord::new(4, 4);
        board.place_stone(stone, Player::X).unwrap();
        assert_eq!(board.move_count(), 1);
        let candidates = board.candidate_moves(1);
        assert_eq!(candidates.len(), 8);
        assert!(!candidates.contains(&stone));
        assert!(candidates.contains(&CellCoord::new(3, 3)));

        board.undo_stone(stone);
        assert_eq!(board.move_count(), 0);
        assert!(board.is_empty(stone));
        assert_eq!(board.candidate_moves(1), vec![CellCoord::new(10, 10)]);
        assert_eq!(board.candidate_moves(2), vec![CellCoord::new(10, 10)]);
    }
}
