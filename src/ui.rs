use crate::analysis::GameReport;
use crate::board::{rank_of, Board};
use crate::engine::{is_mate_score, mate_in_moves};
use crate::types::*;

pub fn piece_glyph(p: Piece) -> char {
    match (p.color, p.kind) {
        (Color::White, PieceType::Pawn) => '♙',
        (Color::White, PieceType::Knight) => '♘',
        (Color::White, PieceType::Bishop) => '♗',
        (Color::White, PieceType::Rook) => '♖',
        (Color::White, PieceType::Queen) => '♕',
        (Color::White, PieceType::King) => '♔',
        (Color::Black, PieceType::Pawn) => '♟',
        (Color::Black, PieceType::Knight) => '♞',
        (Color::Black, PieceType::Bishop) => '♝',
        (Color::Black, PieceType::Rook) => '♜',
        (Color::Black, PieceType::Queen) => '♛',
        (Color::Black, PieceType::King) => '♚',
    }
}

pub fn render_board(board: &Board) -> String {
    let mut out = String::new();
    out.push_str("  +------------------------+\n");
    for rank in (0..8).rev() {
        out.push_str(&format!("{} |", rank + 1));
        for file in 0..8 {
            let sq = rank * 8 + file;
            match board.squares[sq as usize] {
                Some(p) => {
                    out.push(' ');
                    out.push(piece_glyph(p));
                    out.push(' ');
                }
                None => out.push_str(" . "),
            }
        }
        out.push_str(" |\n");
    }
    out.push_str("  +------------------------+\n");
    out.push_str("    a  b  c  d  e  f  g  h\n");
    out
}

pub fn format_eval_white(cp: i32) -> String {
    if is_mate_score(cp) {
        let n = mate_in_moves(cp);
        return format!("{}M{}", if cp > 0 { "+" } else { "-" }, n);
    }
    format!("{:+.2}", cp as f64 / 100.0)
}

pub fn rank_label(sq: u8) -> u8 {
    rank_of(sq) + 1
}

pub fn print_report(report: &GameReport) {
    println!();
    println!("================ LAPORAN ANALISIS ================");
    println!(
        "{:<4} {:<6} {:<12} {:<14} {:>8} {:>8}",
        "No", "Warna", "Langkah", "Penilaian", "Loss", "Akurasi"
    );
    println!("--------------------------------------------------");
    for r in &report.moves {
        println!(
            "{:<4} {:<6} {:<12} {:<14} {:>6}cp {:>7.1}%",
            r.number,
            r.color.name(),
            r.san,
            r.classification.label(),
            r.cp_loss,
            r.accuracy
        );
    }
    println!("--------------------------------------------------");
    println!(
        "Akurasi  Putih: {:.1}%   |   Hitam: {:.1}%",
        report.white_accuracy, report.black_accuracy
    );

    let count = |c: crate::analysis::Classification, color: Color| -> usize {
        report
            .moves
            .iter()
            .filter(|r| r.color == color && r.classification == c)
            .count()
    };
    for color in [Color::White, Color::Black] {
        println!("{}: Brilliant={} Great={} Best={} Excellent={} Good={} Inaccuracy={} Mistake={} Blunder={}",
            color.name(),
            count(crate::analysis::Classification::Brilliant, color),
            count(crate::analysis::Classification::Great, color),
            count(crate::analysis::Classification::Best, color),
            count(crate::analysis::Classification::Excellent, color),
            count(crate::analysis::Classification::Good, color),
            count(crate::analysis::Classification::Inaccuracy, color),
            count(crate::analysis::Classification::Mistake, color),
            count(crate::analysis::Classification::Blunder, color),
        );
    }
    println!("==================================================");
}
