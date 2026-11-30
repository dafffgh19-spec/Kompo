use kompo::board::Board;
use kompo::{analysis, game, types::*};
use kompo::ui;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut color = Color::White;
    let mut ai_depth: u8 = 4;
    let mut analysis_depth: u8 = 3;
    let mut fen: Option<String> = None;
    let mut analyze_moves: Option<String> = None;
    let mut perft_depth: Option<u32> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_usage();
                return;
            }
            "--color" | "-c" => {
                i += 1;
                color = match args.get(i).map(|s| s.to_lowercase()).as_deref() {
                    Some("black") | Some("hitam") | Some("b") => Color::Black,
                    _ => Color::White,
                };
            }
            "--depth" | "-d" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<u8>().ok()) {
                    ai_depth = v.clamp(1, 8);
                }
            }
            "--analysis-depth" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<u8>().ok()) {
                    analysis_depth = v.clamp(1, 8);
                }
            }
            "--fen" | "-f" => {
                i += 1;
                fen = args.get(i).map(|s| s.to_string());
            }
            "--analyze" | "-a" => {
                i += 1;
                analyze_moves = args.get(i).map(|s| s.to_string());
            }
            "--perft" | "-p" => {
                i += 1;
                perft_depth = args.get(i).and_then(|s| s.parse().ok());
            }
            other => {
                eprintln!("Argumen tidak dikenal: {}", other);
                print_usage();
                std::process::exit(1);
            }
        }
        i += 1;
    }

    if let Some(depth) = perft_depth {
        run_perft(fen.as_deref(), depth);
        return;
    }

    if let Some(moves_str) = analyze_moves {
        run_analyze(fen.as_deref(), &moves_str, analysis_depth);
        return;
    }

    let mut g = game::Game::new(color, ai_depth, analysis_depth, fen);
    g.play();
}

fn run_perft(fen: Option<&str>, depth: u32) {
    let board = match fen {
        Some(f) => Board::from_fen(f).expect("FEN tidak valid"),
        None => Board::new(),
    };
    for d in 1..=depth {
        let start = std::time::Instant::now();
        let nodes = board.perft(d);
        println!("perft({}) = {} ({:.2}s)", d, nodes, start.elapsed().as_secs_f64());
    }
}

fn run_analyze(fen: Option<&str>, moves_str: &str, depth: u8) {
    let start_board = match fen {
        Some(f) => match Board::from_fen(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("FEN tidak valid: {}", e);
                std::process::exit(1);
            }
        },
        None => Board::new(),
    };
    let mut board = start_board.clone();
    let mut moves: Vec<Move> = Vec::new();
    for token in moves_str.split_whitespace() {
        match game::parse_uci_move(&board, token) {
            Some(m) => {
                board.make_move(m);
                moves.push(m);
            }
            None => {
                eprintln!("Langkah tidak valid: {}", token);
                std::process::exit(1);
            }
        }
    }
    if moves.is_empty() {
        eprintln!("Tidak ada langkah untuk dianalisis.");
        std::process::exit(1);
    }
    println!("Menganalisis {} langkah (depth {})...", moves.len(), depth);
    let report = analysis::analyze_game(&start_board, &moves, depth);
    ui::print_report(&report);
}

fn print_usage() {
    println!("KOMPO CHESS - Game catur berbasis Rust");
    println!();
    println!("Penggunaan:");
    println!("  kompo                                main lawan AI (kamu putih)");
    println!("  kompo --color black                  main sebagai hitam");
    println!("  kompo --depth 5                      kekuatan AI (depth pencarian)");
    println!("  kompo --fen \"<FEN>\"                  mulai dari posisi tertentu");
    println!("  kompo --perft 4                      uji generator langkah");
    println!("  kompo --analyze \"e2e4 e7e5 g1f3\"     analisis daftar langkah");
    println!("  kompo --analyze \"...\" --fen \"<FEN>\"  analisis dari posisi kustom");
}
