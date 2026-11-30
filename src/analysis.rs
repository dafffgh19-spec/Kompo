use crate::board::{file_of, rank_of, Board};
use crate::engine::{count_moves_within, is_mate_score, material_diff, search};
use crate::types::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Classification {
    Brilliant,
    Great,
    Best,
    Excellent,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl Classification {
    pub fn label(self) -> &'static str {
        match self {
            Classification::Brilliant => "Brilliant!!",
            Classification::Great => "Great!",
            Classification::Best => "Best",
            Classification::Excellent => "Excellent",
            Classification::Good => "Good",
            Classification::Inaccuracy => "Inaccuracy?!",
            Classification::Mistake => "Mistake?",
            Classification::Blunder => "Blunder??",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Classification::Brilliant => "!!",
            Classification::Great => "!",
            Classification::Best => "*",
            Classification::Excellent => "+",
            Classification::Good => "=",
            Classification::Inaccuracy => "?!",
            Classification::Mistake => "?",
            Classification::Blunder => "??",
        }
    }
}

pub fn classify(
    cp_loss: i32,
    matches_best: bool,
    unique_best: bool,
    sacrifice: bool,
    eval_before: i32,
) -> Classification {
    if cp_loss <= 25 {
        if sacrifice && eval_before > -300 {
            return Classification::Brilliant;
        }
        if unique_best && eval_before > 50 {
            return Classification::Great;
        }
    }
    if cp_loss <= 10 || matches_best {
        return Classification::Best;
    }
    if cp_loss <= 30 {
        Classification::Excellent
    } else if cp_loss <= 75 {
        Classification::Good
    } else if cp_loss <= 150 {
        Classification::Inaccuracy
    } else if cp_loss <= 300 {
        Classification::Mistake
    } else {
        Classification::Blunder
    }
}

fn win_percent(cp: f64) -> f64 {
    let clamped = cp.clamp(-1500.0, 1500.0);
    50.0 + 50.0 * (2.0 / (1.0 + (-0.00368208 * clamped).exp()) - 1.0)
}

pub fn move_accuracy(win_before: f64, win_after: f64) -> f64 {
    let drop = (win_before - win_after).max(0.0);
    (103.1668 * (-0.04354 * drop).exp() - 3.1669).clamp(0.0, 100.0)
}

#[derive(Clone, Debug)]
pub struct MoveReport {
    pub number: u32,
    pub color: Color,
    pub san: String,
    pub classification: Classification,
    pub cp_loss: i32,
    pub accuracy: f64,
    pub eval_after_cp: i32,
}

#[derive(Clone, Debug)]
pub struct GameReport {
    pub moves: Vec<MoveReport>,
    pub white_accuracy: f64,
    pub black_accuracy: f64,
}

pub fn is_sacrifice(board_before: &Board, m: Move) -> bool {
    let mover = board_before.side_to_move;
    let mut b = board_before.clone();
    let mat_before = material_diff(&b, mover);
    let undo = b.make_move(m);
    let reply = search(&mut b, 2, None);
    let mat_after = match reply.best_move {
        Some(rm) => {
            let u2 = b.make_move(rm);
            let mat = material_diff(&b, mover);
            b.unmake_move(rm, u2);
            mat
        }
        None => mat_before,
    };
    b.unmake_move(m, undo);
    mat_before - mat_after >= 150
}

pub fn move_to_san(board: &Board, m: Move, legal: &[Move]) -> String {
    let piece = match board.piece_at(m.from) {
        Some(p) => p,
        None => return square_name(m.to),
    };
    let mut san = String::new();
    if m.is_castle {
        san = if file_of(m.to) == 6 {
            "O-O".to_string()
        } else {
            "O-O-O".to_string()
        };
    } else if piece.kind == PieceType::Pawn {
        if board.is_capture(m) {
            san.push((b'a' + file_of(m.from)) as char);
            san.push('x');
        }
        san.push_str(&square_name(m.to));
        if let Some(promo) = m.promotion {
            san.push('=');
            san.push(promo.fen_char_upper());
        }
    } else {
        san.push(piece.kind.fen_char_upper());
        let others: Vec<&Move> = legal
            .iter()
            .filter(|x| {
                *x != &m
                    && x.to == m.to
                    && x.from != m.from
                    && board.piece_at(x.from).map(|p| p.kind) == Some(piece.kind)
            })
            .collect();
        if !others.is_empty() {
            let same_file = others.iter().any(|x| file_of(x.from) == file_of(m.from));
            let same_rank = others.iter().any(|x| rank_of(x.from) == rank_of(m.from));
            if !same_file {
                san.push((b'a' + file_of(m.from)) as char);
            } else if !same_rank {
                san.push((b'1' + rank_of(m.from)) as char);
            } else {
                san.push_str(&square_name(m.from));
            }
        }
        if board.is_capture(m) {
            san.push('x');
        }
        san.push_str(&square_name(m.to));
    }
    let mut b = board.clone();
    b.make_move(m);
    if b.generate_legal().is_empty() {
        if b.in_check(b.side_to_move) {
            san.push('#');
        }
    } else if b.in_check(b.side_to_move) {
        san.push('+');
    }
    san
}

pub fn analyze_game(start: &Board, moves: &[Move], depth: u8) -> GameReport {
    let mut board = start.clone();
    let mut reports: Vec<MoveReport> = Vec::new();
    for m in moves {
        let mover = board.side_to_move;
        let legal = board.generate_legal();
        if !legal.contains(m) {
            break;
        }
        let san = move_to_san(&board, *m, &legal);

        let mut before = board.clone();
        let best = search(&mut before, depth, None);
        let eval_before_mover = best.score;

        let matches_best = match best.best_move {
            Some(bm) => bm == *m,
            None => false,
        };

        let board_before = board.clone();
        board.make_move(*m);

        let opponent = board.side_to_move;
        let opponent_in_check = board.in_check(opponent);
        let has_moves = !board.generate_legal().is_empty();
        let mut after = board.clone();
        let reply = search(&mut after, depth, None);

        let eval_after_white: i32 = if !has_moves {
            if opponent_in_check {
                MATE_SCORE * mover.sign()
            } else {
                0
            }
        } else {
            reply.score * opponent.sign()
        };
        let eval_after_mover = eval_after_white * mover.sign();

        let cp_loss = (eval_before_mover - eval_after_mover).max(0);
        let win_before = win_percent(eval_before_mover as f64);
        let win_after = win_percent(eval_after_mover as f64);
        let accuracy = move_accuracy(win_before, win_after);

        let mut unique_best = false;
        let mut sacrifice = false;
        if cp_loss <= 25 {
            unique_best = count_moves_within(&board_before, depth.saturating_sub(1).max(1), 20) == 1;
            sacrifice = is_sacrifice(&board_before, *m);
        }

        let classification = if matches_best && is_mate_score(eval_before_mover) {
            Classification::Best
        } else {
            classify(cp_loss, matches_best, unique_best, sacrifice, eval_before_mover)
        };

        reports.push(MoveReport {
            number: board.fullmove,
            color: mover,
            san,
            classification,
            cp_loss,
            accuracy,
            eval_after_cp: eval_after_white,
        });
    }

    let white_acc: f64 = {
        let vals: Vec<f64> = reports
            .iter()
            .filter(|r| r.color == Color::White)
            .map(|r| r.accuracy)
            .collect();
        if vals.is_empty() {
            0.0
        } else {
            vals.iter().sum::<f64>() / vals.len() as f64
        }
    };
    let black_acc: f64 = {
        let vals: Vec<f64> = reports
            .iter()
            .filter(|r| r.color == Color::Black)
            .map(|r| r.accuracy)
            .collect();
        if vals.is_empty() {
            0.0
        } else {
            vals.iter().sum::<f64>() / vals.len() as f64
        }
    };

    GameReport {
        moves: reports,
        white_accuracy: white_acc,
        black_accuracy: black_acc,
    }
}

const MATE_SCORE: i32 = 100_000;
