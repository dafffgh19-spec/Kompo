use crate::board::Board;
use crate::types::*;
use std::time::{Duration, Instant};

pub const MATE: i32 = 100_000;
const MATE_THRESHOLD: i32 = MATE - 1000;

const PAWN_VAL: i32 = 100;
const KNIGHT_VAL: i32 = 320;
const BISHOP_VAL: i32 = 330;
const ROOK_VAL: i32 = 500;
const QUEEN_VAL: i32 = 900;

pub fn piece_value(kind: PieceType) -> i32 {
    match kind {
        PieceType::Pawn => PAWN_VAL,
        PieceType::Knight => KNIGHT_VAL,
        PieceType::Bishop => BISHOP_VAL,
        PieceType::Rook => ROOK_VAL,
        PieceType::Queen => QUEEN_VAL,
        PieceType::King => 0,
    }
}

const PAWN_PST: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    5, 10, 10, -20, -20, 10, 10, 5,
    5, -5, -10, 0, 0, -10, -5, 5,
    0, 0, 0, 20, 20, 0, 0, 0,
    5, 5, 10, 25, 25, 10, 5, 5,
    10, 10, 20, 30, 30, 20, 20, 10,
    50, 50, 50, 50, 50, 50, 50, 50,
    0, 0, 0, 0, 0, 0, 0, 0,
];

const KNIGHT_PST: [i32; 64] = [
    -50, -40, -30, -30, -30, -30, -40, -50,
    -40, -20, 0, 5, 5, 0, -20, -40,
    -30, 5, 10, 15, 15, 10, 5, -30,
    -30, 0, 15, 20, 20, 15, 0, -30,
    -30, 5, 15, 20, 20, 15, 5, -30,
    -30, 0, 10, 15, 15, 10, 0, -30,
    -40, -20, 0, 0, 0, 0, -20, -40,
    -50, -40, -30, -30, -30, -30, -40, -50,
];

const BISHOP_PST: [i32; 64] = [
    -20, -10, -10, -10, -10, -10, -10, -20,
    -10, 5, 0, 0, 0, 0, 5, -10,
    -10, 10, 10, 10, 10, 10, 10, -10,
    -10, 0, 10, 10, 10, 10, 0, -10,
    -10, 5, 5, 10, 10, 5, 5, -10,
    -10, 0, 5, 10, 10, 5, 0, -10,
    -10, 0, 0, 0, 0, 0, 0, -10,
    -20, -10, -10, -10, -10, -10, -10, -20,
];

const ROOK_PST: [i32; 64] = [
    0, 0, 0, 5, 5, 0, 0, 0,
    -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5,
    -5, 0, 0, 0, 0, 0, 0, -5,
    5, 10, 10, 10, 10, 10, 10, 5,
    0, 0, 0, 0, 0, 0, 0, 0,
];

const QUEEN_PST: [i32; 64] = [
    -20, -10, -10, -5, -5, -10, -10, -20,
    -10, 0, 5, 0, 0, 0, 0, -10,
    -10, 5, 5, 5, 5, 5, 0, -10,
    0, 0, 5, 5, 5, 5, 0, -5,
    -5, 0, 5, 5, 5, 5, 0, -5,
    -10, 0, 5, 5, 5, 5, 0, -10,
    -10, 0, 0, 0, 0, 0, 0, -10,
    -20, -10, -10, -5, -5, -10, -10, -20,
];

const KING_MID_PST: [i32; 64] = [
    20, 30, 10, 0, 0, 10, 30, 20,
    20, 20, 0, 0, 0, 0, 20, 20,
    -10, -20, -20, -20, -20, -20, -20, -10,
    -20, -30, -30, -40, -40, -30, -30, -20,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
];

const KING_END_PST: [i32; 64] = [
    -50, -40, -30, -20, -20, -30, -40, -50,
    -30, -20, -10, 0, 0, -10, -20, -30,
    -30, -10, 20, 30, 30, 20, -10, -30,
    -30, -10, 30, 40, 40, 30, -10, -30,
    -30, -10, 30, 40, 40, 30, -10, -30,
    -30, -10, 20, 30, 30, 20, -10, -30,
    -30, -30, 0, 0, 0, 0, -30, -30,
    -50, -30, -30, -30, -30, -30, -30, -50,
];

pub fn evaluate(board: &Board) -> i32 {
    let mut score = 0;
    let mut bishop_count = [0i32; 2];
    let mut non_pawn_material = 0;
    let mut white_king: Option<u8> = None;
    let mut black_king: Option<u8> = None;

    for sq in 0..64u8 {
        let piece = match board.piece_at(sq) {
            Some(p) => p,
            None => continue,
        };
        let index = if piece.color == Color::White {
            sq as usize
        } else {
            (sq ^ 56) as usize
        };
        let sign = piece.color.sign();
        match piece.kind {
            PieceType::Pawn => score += sign * (piece_value(piece.kind) + PAWN_PST[index]),
            PieceType::Knight => score += sign * (piece_value(piece.kind) + KNIGHT_PST[index]),
            PieceType::Bishop => {
                score += sign * (piece_value(piece.kind) + BISHOP_PST[index]);
                bishop_count[match piece.color {
                    Color::White => 0,
                    Color::Black => 1,
                }] += 1;
            }
            PieceType::Rook => score += sign * (piece_value(piece.kind) + ROOK_PST[index]),
            PieceType::Queen => score += sign * (piece_value(piece.kind) + QUEEN_PST[index]),
            PieceType::King => match piece.color {
                Color::White => white_king = Some(sq),
                Color::Black => black_king = Some(sq),
            },
        }
        if piece.kind != PieceType::Pawn && piece.kind != PieceType::King {
            non_pawn_material += piece_value(piece.kind);
        }
    }

    if bishop_count[0] >= 2 {
        score += 30;
    }
    if bishop_count[1] >= 2 {
        score -= 30;
    }

    let endgame = non_pawn_material < 1500;
    let table = if endgame { &KING_END_PST } else { &KING_MID_PST };
    if let Some(ksq) = white_king {
        score += table[ksq as usize];
    }
    if let Some(ksq) = black_king {
        score -= table[(ksq ^ 56) as usize];
    }

    score
}

pub fn evaluate_side(board: &Board) -> i32 {
    evaluate(board) * board.side_to_move.sign()
}

#[derive(Clone, Debug)]
pub struct SearchResult {
    pub best_move: Option<Move>,
    pub score: i32,
    pub depth: u8,
    pub nodes: u64,
    pub pv: Vec<Move>,
}

struct Engine {
    nodes: u64,
    deadline: Option<Instant>,
}

pub fn search(board: &mut Board, max_depth: u8, time_ms: Option<u64>) -> SearchResult {
    let mut engine = Engine {
        nodes: 0,
        deadline: time_ms.map(|ms| Instant::now() + Duration::from_millis(ms)),
    };
    let root_moves = board.generate_legal();
    if root_moves.is_empty() {
        return SearchResult {
            best_move: None,
            score: 0,
            depth: 0,
            nodes: 0,
            pv: Vec::new(),
        };
    }
    let mut best_result = SearchResult {
        best_move: Some(root_moves[0]),
        score: i32::MIN,
        depth: 0,
        nodes: 0,
        pv: Vec::new(),
    };
    for depth in 1..=max_depth {
        let mut alpha = -2 * MATE;
        let beta = 2 * MATE;
        let mut best_score = -2 * MATE - 1;
        let mut best_move = root_moves[0];
        let mut best_pv: Vec<Move> = Vec::new();
        let mut ordered = root_moves.clone();
        if let Some(prev) = best_result.best_move {
            if let Some(pos) = ordered.iter().position(|m| *m == prev) {
                ordered.swap(0, pos);
            }
        }
        let mut aborted = false;
        for m in ordered {
            if engine.time_up() {
                aborted = true;
                break;
            }
            let undo = board.make_move(m);
            let (s, mut pv) = engine.negamax(board, depth - 1, -beta, -alpha, 1);
            let score = -s;
            board.unmake_move(m, undo);
            if score > best_score {
                best_score = score;
                best_move = m;
                pv.insert(0, m);
                best_pv = pv;
            }
            if score > alpha {
                alpha = score;
            }
        }
        if aborted && best_result.depth > 0 {
            break;
        }
        best_result = SearchResult {
            best_move: Some(best_move),
            score: best_score,
            depth,
            nodes: engine.nodes,
            pv: best_pv,
        };
        if best_score.abs() > MATE_THRESHOLD {
            break;
        }
    }
    best_result.nodes = engine.nodes;
    best_result
}

fn move_order_score(board: &Board, m: Move) -> i32 {
    let mut score = 0;
    if let Some(victim) = board.piece_at(m.to) {
        let attacker = board
            .piece_at(m.from)
            .map(|p| p.kind)
            .unwrap_or(PieceType::Pawn);
        score += 100 + 10 * piece_value(victim.kind) - piece_value(attacker);
    }
    if m.is_en_passant {
        score += 100 + 10 * PAWN_VAL - PAWN_VAL;
    }
    if let Some(promo) = m.promotion {
        score += piece_value(promo);
    }
    score
}

impl Engine {
    fn time_up(&self) -> bool {
        match self.deadline {
            Some(deadline) => Instant::now() >= deadline,
            None => false,
        }
    }

    fn negamax(
        &mut self,
        board: &mut Board,
        depth: u8,
        mut alpha: i32,
        beta: i32,
        ply: u32,
    ) -> (i32, Vec<Move>) {
        self.nodes += 1;
        if self.time_up() {
            return (evaluate_side(board), Vec::new());
        }
        if depth == 0 {
            return (self.quiesce(board, alpha, beta, ply), Vec::new());
        }
        let mut moves = board.generate_pseudo();
        moves.sort_by_key(|m| std::cmp::Reverse(move_order_score(board, *m)));
        let mut legal = 0;
        let mut best = -2 * MATE - 1;
        let mut best_pv: Vec<Move> = Vec::new();
        for m in moves {
            let undo = board.make_move(m);
            let mover = board.side_to_move.opposite();
            if board.in_check(mover) {
                board.unmake_move(m, undo);
                continue;
            }
            legal += 1;
            let (s, mut pv) = self.negamax(board, depth - 1, -beta, -alpha, ply + 1);
            let score = -s;
            board.unmake_move(m, undo);
            if score > best {
                best = score;
                pv.insert(0, m);
                best_pv = pv;
            }
            if best > alpha {
                alpha = best;
            }
            if alpha >= beta {
                break;
            }
        }
        if legal == 0 {
            if board.in_check(board.side_to_move) {
                return (-MATE + ply as i32, Vec::new());
            }
            return (0, Vec::new());
        }
        (best, best_pv)
    }

    fn quiesce(&mut self, board: &mut Board, mut alpha: i32, beta: i32, ply: u32) -> i32 {
        self.nodes += 1;
        if ply > 32 || self.time_up() {
            return evaluate_side(board);
        }
        let in_check = board.in_check(board.side_to_move);
        let stand_pat = evaluate_side(board);
        if !in_check {
            if stand_pat >= beta {
                return stand_pat;
            }
            if stand_pat > alpha {
                alpha = stand_pat;
            }
        }
        let mut ordered: Vec<Move> = if in_check {
            board.generate_legal()
        } else {
            board
                .generate_pseudo()
                .into_iter()
                .filter(|m| board.is_capture(*m) || m.promotion.is_some())
                .collect()
        };
        ordered_quiesce_moves(board, &mut ordered);
        let mut best = if in_check { -2 * MATE } else { stand_pat };
        let mut legal = 0;
        for m in ordered {
            let undo = board.make_move(m);
            let mover = board.side_to_move.opposite();
            if board.in_check(mover) {
                board.unmake_move(m, undo);
                continue;
            }
            legal += 1;
            let score = -self.quiesce(board, -beta, -alpha, ply + 1);
            board.unmake_move(m, undo);
            if score > best {
                best = score;
            }
            if best > alpha {
                alpha = best;
            }
            if alpha >= beta {
                break;
            }
        }
        if in_check && legal == 0 {
            return -MATE + ply as i32;
        }
        best
    }
}

fn ordered_quiesce_moves(board: &Board, moves: &mut Vec<Move>) {
    moves.sort_by_key(|m| std::cmp::Reverse(move_order_score(board, *m)));
}

pub fn count_moves_within(board: &Board, depth: u8, within: i32) -> usize {
    let mut count = 0;
    let mut b = board.clone();
    for m in board.generate_legal() {
        let undo = b.make_move(m);
        let result = search(&mut b, depth, None);
        let score = -result.score;
        b.unmake_move(m, undo);
        if score >= -within {
            count += 1;
            if count > 1 {
                return count;
            }
        }
    }
    count
}

pub fn material_diff(board: &Board, color: Color) -> i32 {
    let mut diff = 0;
    for piece in board.squares.iter().flatten() {
        if piece.kind == PieceType::King {
            continue;
        }
        let v = piece_value(piece.kind);
        diff += if piece.color == color { v } else { -v };
    }
    diff
}

pub fn is_mate_score(score: i32) -> bool {
    score.abs() > MATE_THRESHOLD
}

pub fn mate_in_moves(score: i32) -> i32 {
    (MATE - score.abs() + 1) / 2
}
