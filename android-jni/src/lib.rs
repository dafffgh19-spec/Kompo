use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint};
use jni::JNIEnv;
use kompo::board::{Board, Undo};
use kompo::types::*;
use kompo::{analysis, engine, game};
use std::sync::{Mutex, OnceLock};

struct GameState {
    initial: Board,
    board: Board,
    history: Vec<(Move, Undo)>,
}

impl GameState {
    fn fresh(fen: Option<&str>) -> GameState {
        let board = match fen {
            Some(f) => Board::from_fen(f).unwrap_or_else(|_| Board::new()),
            None => Board::new(),
        };
        GameState {
            initial: board.clone(),
            board,
            history: Vec::new(),
        }
    }
}

fn state() -> &'static Mutex<GameState> {
    static STATE: OnceLock<Mutex<GameState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(GameState::fresh(None)))
}

fn read_string<'local>(env: &mut JNIEnv<'local>, s: &JString<'local>) -> String {
    env.get_string(s)
        .map(|v| v.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn make_string<'local>(env: &mut JNIEnv<'local>, value: &str) -> JString<'local> {
    env.new_string(value).expect("gagal membuat JString")
}

fn uci_of(m: Move) -> String {
    let mut uci = format!("{}{}", square_name(m.from), square_name(m.to));
    if let Some(p) = m.promotion {
        uci.push(p.fen_char_upper().to_ascii_lowercase());
    }
    uci
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_newGame<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    if let Ok(mut st) = state().lock() {
        *st = GameState::fresh(None);
    }
    let _ = &mut env;
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_newGameFen<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    fen: JString<'local>,
) {
    let fen = read_string(&mut env, &fen);
    if let Ok(mut st) = state().lock() {
        *st = GameState::fresh(Some(&fen));
    }
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_fen<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> JString<'local> {
    let fen = state()
        .lock()
        .map(|st| st.board.to_fen())
        .unwrap_or_default();
    make_string(&mut env, &fen)
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_legalMoves<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> JString<'local> {
    let joined = state()
        .lock()
        .map(|st| {
            st.board
                .generate_legal()
                .iter()
                .map(|m| uci_of(*m))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    make_string(&mut env, &joined)
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_makeMove<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    uci: JString<'local>,
) -> jboolean {
    let input = read_string(&mut env, &uci);
    let mut st = match state().lock() {
        Ok(st) => st,
        Err(_) => return 0,
    };
    match game::parse_uci_move(&st.board, &input) {
        Some(m) => {
            let undo = st.board.make_move(m);
            st.history.push((m, undo));
            1
        }
        None => 0,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_aiMove<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    depth: jint,
) -> JString<'local> {
    let depth = depth.clamp(1, 8) as u8;
    let mut st = match state().lock() {
        Ok(st) => st,
        Err(_) => return make_string(&mut env, ""),
    };
    let mut b = st.board.clone();
    let result = engine::search(&mut b, depth, Some(8000));
    match result.best_move {
        Some(m) => {
            let undo = st.board.make_move(m);
            st.history.push((m, undo));
            make_string(&mut env, &uci_of(m))
        }
        None => make_string(&mut env, ""),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_undo<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    if let Ok(mut st) = state().lock() {
        if let Some((m, undo)) = st.history.pop() {
            st.board.unmake_move(m, undo);
        }
    }
    let _ = &mut env;
}

fn status_string(st: &GameState) -> String {
    let b = &st.board;
    if b.generate_legal().is_empty() {
        return if b.in_check(b.side_to_move) {
            match b.side_to_move {
                Color::White => "checkmate_black".to_string(),
                Color::Black => "checkmate_white".to_string(),
            }
        } else {
            "stalemate".to_string()
        };
    }
    if b.halfmove >= 100 {
        return "draw_50".to_string();
    }
    if b.in_check(b.side_to_move) {
        return match b.side_to_move {
            Color::White => "check_white".to_string(),
            Color::Black => "check_black".to_string(),
        };
    }
    match b.side_to_move {
        Color::White => "ok_white".to_string(),
        Color::Black => "ok_black".to_string(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_status<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> JString<'local> {
    let status = state()
        .lock()
        .map(|st| status_string(&st))
        .unwrap_or_default();
    make_string(&mut env, &status)
}

#[no_mangle]
pub extern "system" fn Java_com_kompo_chess_NativeChess_analyze<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    depth: jint,
) -> JString<'local> {
    let report = state().lock().ok().and_then(|st| {
        let moves: Vec<Move> = st.history.iter().map(|(m, _)| *m).collect();
        if moves.is_empty() {
            return None;
        }
        Some(analysis::analyze_game(
            &st.initial,
            &moves,
            depth.clamp(1, 6) as u8,
        ))
    });
    let text = match report {
        Some(report) => {
            let mut out = String::new();
            for r in &report.moves {
                out.push_str(&format!(
                    "{}. {} {} — {} ({:.1}%)\n",
                    r.number,
                    r.color.name(),
                    r.san,
                    r.classification.label(),
                    r.accuracy
                ));
            }
            out.push_str(&format!(
                "\nAkurasi Putih: {:.1}%\nAkurasi Hitam: {:.1}%",
                report.white_accuracy, report.black_accuracy
            ));
            out
        }
        None => "Belum ada langkah untuk dianalisis.".to_string(),
    };
    make_string(&mut env, &text)
}
