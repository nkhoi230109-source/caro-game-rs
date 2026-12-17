use std::cmp::Reverse;

use super::board::Board;
use super::types::{BOARD_SIZE, CellCoord, Difficulty, GameOutcome, Player, WIN_LENGTH};

const WIN_SCORE: i32 = 10_000_000;
const DIRECTIONS: [(isize, isize); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];

#[derive(Debug, Clone, Copy)]
struct SearchConfig {
    depth: u8,
    root_candidates: usize,
    inner_candidates: usize,
}

impl SearchConfig {
    fn for_difficulty(difficulty: Difficulty) -> Self {
        match difficulty {
            Difficulty::Easy => Self {
                depth: 1,
                root_candidates: 6,
                inner_candidates: 4,
            },
            Difficulty::Medium => Self {
                depth: 2,
                root_candidates: 10,
                inner_candidates: 6,
            },
            Difficulty::Hard => Self {
                depth: 4,
                root_candidates: 12,
                inner_candidates: 8,
            },
        }
    }
}

/// Chọn nước đi tốt nhất cho `bot` theo độ khó đã chọn.
pub fn choose_move(board: &Board, bot: Player, difficulty: Difficulty) -> Option<CellCoord> {
    let config = SearchConfig::for_difficulty(difficulty);
    let candidates = board.candidate_moves(2);
    if candidates.is_empty() {
        return None;
    }
    if candidates.len() == 1 {
        return Some(candidates[0]);
    }

    let human = bot.opponent();
    let mut work = board.clone();

    // 1. Thắng ngay nếu có nước tạo 5.
    for &coord in &candidates {
        let wins = matches!(work.place_stone(coord, bot), Ok(GameOutcome::Won(_)));
        work.undo_stone(coord);
        if wins {
            return Some(coord);
        }
    }

    // 2. Chặn ngay nếu đối thủ sắp thắng ở lượt kế.
    let mut blocking_moves = Vec::new();
    for &coord in &candidates {
        let blocks = matches!(work.place_stone(coord, human), Ok(GameOutcome::Won(_)));
        work.undo_stone(coord);
        if blocks {
            blocking_moves.push((
                evaluate_point(&work, coord, bot) + center_bias(coord),
                coord,
            ));
        }
    }
    if !blocking_moves.is_empty() {
        blocking_moves.sort_by_key(|entry| Reverse(entry.0));
        return Some(blocking_moves[0].1);
    }

    // 3. Sắp xếp ứng viên theo điểm cục bộ để Alpha-Beta cắt tỉa hiệu quả.
    let mut scored: Vec<(i32, CellCoord)> = candidates
        .into_iter()
        .map(|coord| {
            let attack = evaluate_point(&work, coord, bot);
            let defense = evaluate_point(&work, coord, human);
            let score = attack * 11 / 10 + defense + center_bias(coord);
            (score, coord)
        })
        .collect();
    scored.sort_by_key(|entry| Reverse(entry.0));
    scored.truncate(config.root_candidates);

    let mut best_coord = scored[0].1;
    let mut best_val = i32::MIN + 1;
    let mut alpha = i32::MIN + 1;
    let beta = i32::MAX - 1;

    for &(_, coord) in &scored {
        match work.place_stone(coord, bot) {
            Ok(GameOutcome::Won(_)) => {
                work.undo_stone(coord);
                return Some(coord);
            }
            Ok(_) => {
                let val = alphabeta(
                    &mut work,
                    config.depth - 1,
                    alpha,
                    beta,
                    false,
                    bot,
                    config.inner_candidates,
                );
                work.undo_stone(coord);
                if val > best_val {
                    best_val = val;
                    best_coord = coord;
                }
                alpha = alpha.max(best_val);
            }
            Err(_) => {}
        }
    }

    Some(best_coord)
}

#[allow(clippy::too_many_arguments)]
fn alphabeta(
    board: &mut Board,
    depth: u8,
    mut alpha: i32,
    mut beta: i32,
    maximizing: bool,
    bot: Player,
    inner_candidates: usize,
) -> i32 {
    if board.is_full() {
        return 0;
    }
    if depth == 0 {
        return evaluate_board(board, bot);
    }

    let current = if maximizing { bot } else { bot.opponent() };
    let opponent = current.opponent();
    let candidates = board.candidate_moves(1);
    if candidates.is_empty() {
        return evaluate_board(board, bot);
    }

    let mut scored: Vec<(i32, CellCoord)> = candidates
        .into_iter()
        .map(|coord| {
            let attack = evaluate_point(board, coord, current);
            let defense = evaluate_point(board, coord, opponent);
            (attack * 11 / 10 + defense + center_bias(coord), coord)
        })
        .collect();
    scored.sort_by_key(|entry| Reverse(entry.0));
    scored.truncate(inner_candidates);

    if maximizing {
        let mut value = i32::MIN + 1;
        for &(_, coord) in &scored {
            match board.place_stone(coord, current) {
                Ok(GameOutcome::Won(_)) => {
                    board.undo_stone(coord);
                    return WIN_SCORE + depth as i32;
                }
                Ok(_) => {
                    let child =
                        alphabeta(board, depth - 1, alpha, beta, false, bot, inner_candidates);
                    board.undo_stone(coord);
                    value = value.max(child);
                    alpha = alpha.max(value);
                    if alpha >= beta {
                        break;
                    }
                }
                Err(_) => {}
            }
        }
        value
    } else {
        let mut value = i32::MAX - 1;
        for &(_, coord) in &scored {
            match board.place_stone(coord, current) {
                Ok(GameOutcome::Won(_)) => {
                    board.undo_stone(coord);
                    return -WIN_SCORE - depth as i32;
                }
                Ok(_) => {
                    let child =
                        alphabeta(board, depth - 1, alpha, beta, true, bot, inner_candidates);
                    board.undo_stone(coord);
                    value = value.min(child);
                    beta = beta.min(value);
                    if alpha >= beta {
                        break;
                    }
                }
                Err(_) => {}
            }
        }
        value
    }
}

fn evaluate_board(board: &Board, bot: Player) -> i32 {
    let cells = board.cells();
    let mut total = 0i32;

    for r in 0..BOARD_SIZE {
        for c in 0..BOARD_SIZE {
            let Some(player) = cells[r * BOARD_SIZE + c] else {
                continue;
            };
            let sign = if player == bot { 1 } else { -1 };

            for &(dr, dc) in &DIRECTIONS {
                let prev_r = r as isize - dr;
                let prev_c = c as isize - dc;
                // Chỉ tính từ đầu đoạn liên tiếp để tránh đếm trùng.
                if Board::in_bounds(prev_r, prev_c)
                    && cells[prev_r as usize * BOARD_SIZE + prev_c as usize] == Some(player)
                {
                    continue;
                }

                let mut len = 1usize;
                let mut nr = r as isize + dr;
                let mut nc = c as isize + dc;
                while Board::in_bounds(nr, nc)
                    && cells[nr as usize * BOARD_SIZE + nc as usize] == Some(player)
                {
                    len += 1;
                    nr += dr;
                    nc += dc;
                }

                let open_start = Board::in_bounds(prev_r, prev_c)
                    && cells[prev_r as usize * BOARD_SIZE + prev_c as usize].is_none();
                let open_end = Board::in_bounds(nr, nc)
                    && cells[nr as usize * BOARD_SIZE + nc as usize].is_none();
                let open_ends = open_start as u8 + open_end as u8;

                total += sign * pattern_score(len, open_ends);
            }
        }
    }
    total
}

fn evaluate_point(board: &Board, coord: CellCoord, player: Player) -> i32 {
    let cells = board.cells();
    let mut score = 0i32;

    for &(dr, dc) in &DIRECTIONS {
        let mut count = 1usize;
        let mut open_ends = 0u8;

        let mut r = coord.row as isize + dr;
        let mut c = coord.col as isize + dc;
        while Board::in_bounds(r, c) && cells[r as usize * BOARD_SIZE + c as usize] == Some(player)
        {
            count += 1;
            r += dr;
            c += dc;
        }
        if Board::in_bounds(r, c) && cells[r as usize * BOARD_SIZE + c as usize].is_none() {
            open_ends += 1;
        }

        let mut r = coord.row as isize - dr;
        let mut c = coord.col as isize - dc;
        while Board::in_bounds(r, c) && cells[r as usize * BOARD_SIZE + c as usize] == Some(player)
        {
            count += 1;
            r -= dr;
            c -= dc;
        }
        if Board::in_bounds(r, c) && cells[r as usize * BOARD_SIZE + c as usize].is_none() {
            open_ends += 1;
        }

        score += pattern_score(count, open_ends);
    }
    score
}

#[inline]
fn pattern_score(len: usize, open_ends: u8) -> i32 {
    if len >= WIN_LENGTH {
        return WIN_SCORE;
    }
    match (len, open_ends) {
        (4, 2) => 300_000,
        (4, 1) => 25_000,
        (3, 2) => 12_000,
        (3, 1) => 1_200,
        (2, 2) => 350,
        (2, 1) => 60,
        (1, 2) => 10,
        _ => 1,
    }
}

#[inline]
fn center_bias(coord: CellCoord) -> i32 {
    let center = (BOARD_SIZE as i32) / 2;
    let dist = (coord.row as i32 - center).abs() + (coord.col as i32 - center).abs();
    ((BOARD_SIZE as i32) - dist).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bot_opens_at_center_on_empty_board() {
        let board = Board::new();
        let chosen = choose_move(&board, Player::X, Difficulty::Hard).unwrap();
        assert_eq!(chosen, CellCoord::new(BOARD_SIZE / 2, BOARD_SIZE / 2));
    }

    #[test]
    fn bot_takes_immediate_win() {
        let mut board = Board::new();
        for c in 5..9 {
            board.place_stone(CellCoord::new(10, c), Player::O).unwrap();
        }
        let chosen = choose_move(&board, Player::O, Difficulty::Medium).unwrap();
        assert!(chosen == CellCoord::new(10, 4) || chosen == CellCoord::new(10, 9));
    }

    #[test]
    fn bot_blocks_opponent_four() {
        let mut board = Board::new();
        for c in 4..8 {
            board.place_stone(CellCoord::new(8, c), Player::X).unwrap();
        }
        let chosen = choose_move(&board, Player::O, Difficulty::Easy).unwrap();
        assert!(chosen == CellCoord::new(8, 3) || chosen == CellCoord::new(8, 8));
    }

    #[test]
    fn hard_bot_blocks_open_three() {
        let mut board = Board::new();
        for c in 5..8 {
            board.place_stone(CellCoord::new(10, c), Player::X).unwrap();
        }
        let chosen = choose_move(&board, Player::O, Difficulty::Hard).unwrap();
        assert!(
            chosen == CellCoord::new(10, 4) || chosen == CellCoord::new(10, 8),
            "Hard bot phải chặn đầu ba quân mở, nhưng chọn {chosen:?}"
        );
    }

    #[test]
    fn all_difficulties_return_valid_empty_cell() {
        let mut board = Board::new();
        board
            .place_stone(CellCoord::new(10, 10), Player::X)
            .unwrap();
        for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            let chosen = choose_move(&board, Player::O, difficulty).unwrap();
            assert!(chosen.row < BOARD_SIZE && chosen.col < BOARD_SIZE);
            assert!(board.is_empty(chosen));
        }
    }
}
