use crate::analysis::{self, move_to_san};
use crate::board::{Board, Undo};
use crate::engine;
use crate::types::*;
use crate::ui;
use std::io::{self, Write};

pub struct Game {
    pub initial: Board,
    pub board: Board,
    pub history: Vec<(Move, Undo, String)>,
    pub player_color: Color,
    pub ai_depth: u8,
    pub analysis_depth: u8,
}

impl Game {
    pub fn new(player_color: Color, ai_depth: u8, analysis_depth: u8, fen: Option<String>) -> Game {
        let board = match &fen {
            Some(f) => Board::from_fen(f).expect("FEN tidak valid"),
            None => Board::new(),
        };
        Game {
            initial: board.clone(),
            board,
            history: Vec::new(),
            player_color,
            ai_depth,
            analysis_depth,
        }
    }

    pub fn play(&mut self) {
        println!("=== KOMPO CHESS ===");
        println!("Kamu bermain sebagai {}. Ketik 'help' untuk bantuan.", self.player_color.name());
        loop {
            println!();
            print!("{}", ui::render_board(&self.board));
            if let Some(status) = self.status() {
                println!("{}", status);
                self.maybe_analyze();
                return;
            }
            if self.board.side_to_move == self.player_color {
                if !self.player_turn() {
                    return;
                }
            } else {
                self.ai_turn();
            }
        }
    }

    fn status(&self) -> Option<String> {
        let legal = self.board.generate_legal();
        if legal.is_empty() {
            if self.board.in_check(self.board.side_to_move) {
                let winner = self.board.side_to_move.opposite();
                Some(format!("Skakmat! {} menang.", winner.name()))
            } else {
                Some("Pat (stalemate). Remis.".to_string())
            }
        } else if self.board.halfmove >= 100 {
            Some("Aturan 50 langkah tercapai. Remis.".to_string())
        } else if self.board.in_check(self.board.side_to_move) {
            Some(format!(
                "{} dalam posisi skak!",
                self.board.side_to_move.name()
            ))
        } else {
            None
        }
    }

    fn player_turn(&mut self) -> bool {
        print!(
            "Giliranmu ({}): ",
            self.board.side_to_move.name()
        );
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            return false;
        }
        let input = line.trim();
        match input.to_lowercase().as_str() {
            "quit" | "exit" => return false,
            "resign" => {
                println!("Kamu menyerah. AI menang.");
                self.maybe_analyze();
                return false;
            }
            "help" => {
                print_help();
                return true;
            }
            "legal" | "moves" => {
                let legal = self.board.generate_legal();
                let sans: Vec<String> = legal.iter().map(|m| move_to_san(&self.board, *m, &legal)).collect();
                println!("Langkah legal: {}", sans.join(", "));
                return true;
            }
            "hint" => {
                let mut b = self.board.clone();
                let result = engine::search(&mut b, self.ai_depth.max(3), Some(3000));
                match result.best_move {
                    Some(m) => {
                        let legal = self.board.generate_legal();
                        println!(
                            "Saran: {} (eval {})",
                            move_to_san(&self.board, m, &legal),
                            ui::format_eval_white(result.score * self.board.side_to_move.sign())
                        );
                    }
                    None => println!("Tidak ada langkah tersedia."),
                }
                return true;
            }
            "eval" => {
                let cp = engine::evaluate(&self.board);
                println!("Evaluasi (putih): {}", ui::format_eval_white(cp));
                return true;
            }
            "fen" => {
                println!("FEN: {}", self.board.to_fen());
                return true;
            }
            "undo" => {
                let steps = if self.board.side_to_move == self.player_color { 2 } else { 1 };
                for _ in 0..steps {
                    if let Some((m, undo, _)) = self.history.pop() {
                        self.board.unmake_move(m, undo);
                    }
                }
                return true;
            }
            "" => return true,
            _ => {}
        }
        match parse_uci_move(&self.board, input) {
            Some(m) => {
                let legal = self.board.generate_legal();
                let san = move_to_san(&self.board, m, &legal);
                let undo = self.board.make_move(m);
                self.history.push((m, undo, san));
            }
            None => {
                println!("Langkah tidak valid: {}. Contoh format: e2e4, e7e8q", input);
            }
        }
        true
    }

    fn ai_turn(&mut self) {
        println!("AI ({}) sedang berpikir...", self.board.side_to_move.name());
        let start = std::time::Instant::now();
        let mut b = self.board.clone();
        let result = engine::search(&mut b, self.ai_depth, Some(4000));
        match result.best_move {
            Some(m) => {
                let legal = self.board.generate_legal();
                let san = move_to_san(&self.board, m, &legal);
                println!(
                    "AI memilih: {} (depth {}, eval {}, {} node, {:.1}s)",
                    san,
                    result.depth,
                    ui::format_eval_white(result.score * self.board.side_to_move.sign()),
                    result.nodes,
                    start.elapsed().as_secs_f64()
                );
                let undo = self.board.make_move(m);
                self.history.push((m, undo, san));
            }
            None => {}
        }
    }

    fn maybe_analyze(&self) {
        if self.history.is_empty() {
            return;
        }
        print!("Jalankan analisis akurasi? (y/n): ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        if line.trim().to_lowercase().starts_with('y') {
            let moves: Vec<Move> = self.history.iter().map(|(m, _, _)| *m).collect();
            println!("Menganalisis {} langkah (depth {})...", moves.len(), self.analysis_depth);
            let report = analysis::analyze_game(&self.initial, &moves, self.analysis_depth);
            ui::print_report(&report);
        }
    }
}

pub fn parse_uci_move(board: &Board, input: &str) -> Option<Move> {
    let input = input.trim().to_lowercase();
    if input.len() < 4 {
        return None;
    }
    let from = parse_square(&input[0..2])?;
    let to = parse_square(&input[2..4])?;
    let promotion = input.chars().nth(4).and_then(|c| PieceType::from_char(c));
    board.generate_legal().into_iter().find(|m| {
        m.from == from
            && m.to == to
            && (m.promotion == promotion || (promotion.is_none() && m.promotion.is_some()))
    })
}

fn print_help() {
    println!("Perintah:");
    println!("  e2e4          mainkan langkah (format UCI)");
    println!("  e7e8q         promosi pion ke ratu");
    println!("  legal         daftar semua langkah legal");
    println!("  hint          minta saran langkah dari AI");
    println!("  eval          tampilkan evaluasi posisi");
    println!("  fen           tampilkan FEN posisi");
    println!("  undo          batalkan langkah terakhir");
    println!("  resign        menyerah");
    println!("  quit          keluar");
}
