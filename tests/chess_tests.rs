use kompo::analysis::{self, Classification};
use kompo::board::Board;
use kompo::engine;
use kompo::game::parse_uci_move;
use kompo::types::*;

#[test]
fn perft_startpos() {
    let board = Board::new();
    assert_eq!(board.perft(1), 20);
    assert_eq!(board.perft(2), 400);
    assert_eq!(board.perft(3), 8_902);
}

#[test]
fn perft_kiwipete_depth2() {
    let board = Board::from_fen(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    )
    .unwrap();
    assert_eq!(board.perft(1), 48);
    assert_eq!(board.perft(2), 2_039);
}

#[test]
fn perft_position3_depth3() {
    let board = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
    assert_eq!(board.perft(1), 14);
    assert_eq!(board.perft(2), 191);
    assert_eq!(board.perft(3), 2_812);
}

#[test]
fn castling_rights_update() {
    let mut board = Board::new();
    for uci in ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", "e1g1"] {
        let m = parse_uci_move(&board, uci).expect(uci);
        board.make_move(m);
    }
    assert_eq!(board.castling & kompo::board::CASTLE_WK, 0);
    assert_eq!(board.castling & kompo::board::CASTLE_WQ, 0);
    let legal = board.generate_legal();
    assert!(!legal.iter().any(|m| m.is_castle));
}

#[test]
fn en_passant_capture() {
    let mut board = Board::from_fen("4k3/pppppppp/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
    for uci in ["e2e4", "a7a6", "e4e5", "d7d5"] {
        let m = parse_uci_move(&board, uci).expect(uci);
        board.make_move(m);
    }
    assert!(board.ep_square.is_some());
    let m = parse_uci_move(&board, "e5d6").expect("en passant harus legal");
    assert!(m.is_en_passant);
    board.make_move(m);
    assert_eq!(
        board.piece_at(43),
        Some(Piece { color: Color::White, kind: PieceType::Pawn })
    );
    assert_eq!(board.piece_at(35), None);
}

#[test]
fn promotion_works() {
    let mut board = Board::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
    let m = parse_uci_move(&board, "a7a8q").expect("promosi harus legal");
    board.make_move(m);
    assert_eq!(
        board.piece_at(56),
        Some(Piece { color: Color::White, kind: PieceType::Queen })
    );
}

#[test]
fn fools_mate_detected() {
    let mut board = Board::new();
    for uci in ["f2f3", "e7e5", "g2g4", "d8h4"] {
        let m = parse_uci_move(&board, uci).expect(uci);
        board.make_move(m);
    }
    assert!(board.in_check(Color::White));
    assert!(board.generate_legal().is_empty());
}

#[test]
fn stalemate_detected() {
    let board = Board::from_fen("5k2/5P2/5K2/8/8/8/8/8 b - - 0 1").unwrap();
    assert!(!board.in_check(Color::Black));
    assert!(board.generate_legal().is_empty());
}

#[test]
fn engine_finds_mate_in_one() {
    let mut board = Board::from_fen("6k1/5ppp/8/8/8/8/5PPP/4R1K1 w - - 0 1").unwrap();
    let result = engine::search(&mut board, 3, None);
    let best = result.best_move.expect("harus ada langkah");
    assert_eq!((best.from, best.to), (4, 60));
    assert!(engine::is_mate_score(result.score));
}

#[test]
fn engine_prefers_winning_material() {
    let mut board = Board::from_fen("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1").unwrap();
    let result = engine::search(&mut board, 4, None);
    let best = result.best_move.expect("harus ada langkah");
    assert_eq!((best.from, best.to), (11, 35));
    assert!(result.score > 0);
}

#[test]
fn classify_thresholds() {
    assert_eq!(
        analysis::classify(5, true, false, false, 0),
        Classification::Best
    );
    assert_eq!(
        analysis::classify(20, false, true, false, 100),
        Classification::Great
    );
    assert_eq!(
        analysis::classify(25, false, false, false, 0),
        Classification::Excellent
    );
    assert_eq!(
        analysis::classify(60, false, false, false, 0),
        Classification::Good
    );
    assert_eq!(
        analysis::classify(120, false, false, false, 0),
        Classification::Inaccuracy
    );
    assert_eq!(
        analysis::classify(250, false, false, false, 0),
        Classification::Mistake
    );
    assert_eq!(
        analysis::classify(500, false, false, false, 0),
        Classification::Blunder
    );
}

#[test]
fn brilliant_requires_sacrifice_and_good_eval() {
    assert_eq!(
        analysis::classify(0, true, false, true, 100),
        Classification::Brilliant
    );
    assert_eq!(
        analysis::classify(0, true, false, true, -500),
        Classification::Best
    );
}

#[test]
fn accuracy_bounds() {
    assert!(analysis::move_accuracy(0.0, 0.0) > 99.0);
    assert!(analysis::move_accuracy(100.0, 0.0) < 1.0);
    assert!(analysis::move_accuracy(50.0, 49.0) > 90.0);
}

#[test]
fn analyze_game_produces_report() {
    let start = Board::new();
    let mut board = start.clone();
    let mut moves = Vec::new();
    for uci in ["f2f3", "e7e5", "g2g4", "d8h4"] {
        let m = parse_uci_move(&board, uci).expect(uci);
        board.make_move(m);
        moves.push(m);
    }
    let report = analysis::analyze_game(&start, &moves, 3);
    assert_eq!(report.moves.len(), 4);
    for r in &report.moves {
        assert!((0.0..=100.0).contains(&r.accuracy));
    }
    assert!(report.moves[3].classification == Classification::Best
        || report.moves[3].classification == Classification::Brilliant);
}

#[test]
fn fen_roundtrip() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 3 12";
    let board = Board::from_fen(fen).unwrap();
    assert_eq!(board.to_fen(), fen);
}
