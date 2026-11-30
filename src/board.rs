use crate::types::*;
use std::fmt;

pub const CASTLE_WK: u8 = 1;
pub const CASTLE_WQ: u8 = 2;
pub const CASTLE_BK: u8 = 4;
pub const CASTLE_BQ: u8 = 8;

const CASTLE_MASK: [u8; 64] = build_castle_mask();

const fn build_castle_mask() -> [u8; 64] {
    let mut mask = [0xFu8; 64];
    mask[4] = 0xF & !(CASTLE_WK | CASTLE_WQ);
    mask[0] = 0xF & !CASTLE_WQ;
    mask[7] = 0xF & !CASTLE_WK;
    mask[60] = 0xF & !(CASTLE_BK | CASTLE_BQ);
    mask[56] = 0xF & !CASTLE_BQ;
    mask[63] = 0xF & !CASTLE_BK;
    mask
}

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2),
];
const KING_OFFSETS: [(i8, i8); 8] = [
    (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1),
];
const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Debug)]
pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub side_to_move: Color,
    pub castling: u8,
    pub ep_square: Option<u8>,
    pub halfmove: u32,
    pub fullmove: u32,
}

#[derive(Clone, Debug)]
pub struct Undo {
    pub castling: u8,
    pub ep: Option<u8>,
    pub halfmove: u32,
    pub fullmove: u32,
    pub captured: Option<(u8, Piece)>,
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_fen())
    }
}

fn offset_square(sq: u8, df: i8, dr: i8) -> Option<u8> {
    let file = file_of(sq) as i8 + df;
    let rank = rank_of(sq) as i8 + dr;
    if file < 0 || file > 7 || rank < 0 || rank > 7 {
        return None;
    }
    Some((rank as u8) * 8 + file as u8)
}

pub fn rank_of(sq: u8) -> u8 {
    sq / 8
}

pub fn file_of(sq: u8) -> u8 {
    sq % 8
}

impl Board {
    pub fn new() -> Board {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        Board::from_fen(fen).expect("FEN awal harus valid")
    }

    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(format!("FEN tidak valid: {}", fen));
        }
        let mut squares = [None; 64];
        let ranks: Vec<&str> = parts[0].split('/').collect();
        if ranks.len() != 8 {
            return Err(format!("FEN tidak valid (jumlah baris): {}", fen));
        }
        for (i, row) in ranks.iter().enumerate() {
            let rank = 7 - i as u8;
            let mut file = 0u8;
            for ch in row.chars() {
                if let Some(d) = ch.to_digit(10) {
                    file += d as u8;
                } else {
                    if file > 7 {
                        return Err(format!("FEN tidak valid (file): {}", fen));
                    }
                    let piece =
                        Piece::from_fen_char(ch).ok_or_else(|| format!("bidak tak dikenal: {}", ch))?;
                    squares[(rank * 8 + file) as usize] = Some(piece);
                    file += 1;
                }
            }
        }
        let side_to_move = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(format!("giliran tidak valid: {}", parts[1])),
        };
        let mut castling = 0u8;
        if parts[2] != "-" {
            for ch in parts[2].chars() {
                match ch {
                    'K' => castling |= CASTLE_WK,
                    'Q' => castling |= CASTLE_WQ,
                    'k' => castling |= CASTLE_BK,
                    'q' => castling |= CASTLE_BQ,
                    _ => {}
                }
            }
        }
        let ep_square = if parts[3] == "-" {
            None
        } else {
            Some(parse_square(parts[3]).ok_or_else(|| format!("ep tidak valid: {}", parts[3]))?)
        };
        let halfmove = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let fullmove = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);
        Ok(Board {
            squares,
            side_to_move,
            castling,
            ep_square,
            halfmove,
            fullmove,
        })
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.squares[(rank * 8 + file) as usize] {
                    Some(p) => {
                        if empty > 0 {
                            fen.push_str(&empty.to_string());
                            empty = 0;
                        }
                        fen.push(p.to_fen_char());
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 {
                fen.push_str(&empty.to_string());
            }
            if rank > 0 {
                fen.push('/');
            }
        }
        let side = match self.side_to_move {
            Color::White => "w",
            Color::Black => "b",
        };
        let mut castling = String::new();
        if self.castling & CASTLE_WK != 0 {
            castling.push('K');
        }
        if self.castling & CASTLE_WQ != 0 {
            castling.push('Q');
        }
        if self.castling & CASTLE_BK != 0 {
            castling.push('k');
        }
        if self.castling & CASTLE_BQ != 0 {
            castling.push('q');
        }
        if castling.is_empty() {
            castling.push('-');
        }
        let ep = match self.ep_square {
            Some(sq) => square_name(sq),
            None => "-".to_string(),
        };
        format!(
            "{} {} {} {} {} {}",
            fen, side, castling, ep, self.halfmove, self.fullmove
        )
    }

    pub fn piece_at(&self, sq: u8) -> Option<Piece> {
        self.squares[sq as usize]
    }

    pub fn is_capture(&self, m: Move) -> bool {
        self.piece_at(m.to).is_some() || m.is_en_passant
    }

    pub fn king_square(&self, color: Color) -> Option<u8> {
        self.squares
            .iter()
            .position(|s| matches!(s, Some(p) if p.color == color && p.kind == PieceType::King))
            .map(|i| i as u8)
    }

    pub fn in_check(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(ksq) => self.is_square_attacked(ksq, color.opposite()),
            None => false,
        }
    }

    pub fn is_square_attacked(&self, sq: u8, by: Color) -> bool {
        let (file, rank) = (file_of(sq) as i8, rank_of(sq) as i8);
        match by {
            Color::White => {
                if rank > 0 {
                    if file < 7 {
                        if let Some(p) = self.piece_at(sq - 7) {
                            if p.color == Color::White && p.kind == PieceType::Pawn {
                                return true;
                            }
                        }
                    }
                    if file > 0 {
                        if let Some(p) = self.piece_at(sq - 9) {
                            if p.color == Color::White && p.kind == PieceType::Pawn {
                                return true;
                            }
                        }
                    }
                }
            }
            Color::Black => {
                if rank < 7 {
                    if file > 0 {
                        if let Some(p) = self.piece_at(sq + 7) {
                            if p.color == Color::Black && p.kind == PieceType::Pawn {
                                return true;
                            }
                        }
                    }
                    if file < 7 {
                        if let Some(p) = self.piece_at(sq + 9) {
                            if p.color == Color::Black && p.kind == PieceType::Pawn {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        for (df, dr) in KNIGHT_OFFSETS {
            if let Some(t) = offset_square(sq, df, dr) {
                if let Some(p) = self.piece_at(t) {
                    if p.color == by && p.kind == PieceType::Knight {
                        return true;
                    }
                }
            }
        }
        for (df, dr) in KING_OFFSETS {
            if let Some(t) = offset_square(sq, df, dr) {
                if let Some(p) = self.piece_at(t) {
                    if p.color == by && p.kind == PieceType::King {
                        return true;
                    }
                }
            }
        }
        for (df, dr) in BISHOP_DIRS {
            let mut cur = sq;
            loop {
                match offset_square(cur, df, dr) {
                    Some(next) => {
                        match self.piece_at(next) {
                            Some(p) => {
                                if p.color == by
                                    && (p.kind == PieceType::Bishop || p.kind == PieceType::Queen)
                                {
                                    return true;
                                }
                                break;
                            }
                            None => cur = next,
                        }
                    }
                    None => break,
                }
            }
        }
        for (df, dr) in ROOK_DIRS {
            let mut cur = sq;
            loop {
                match offset_square(cur, df, dr) {
                    Some(next) => {
                        match self.piece_at(next) {
                            Some(p) => {
                                if p.color == by
                                    && (p.kind == PieceType::Rook || p.kind == PieceType::Queen)
                                {
                                    return true;
                                }
                                break;
                            }
                            None => cur = next,
                        }
                    }
                    None => break,
                }
            }
        }
        false
    }

    pub fn generate_pseudo(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(48);
        let side = self.side_to_move;
        for sq in 0..64u8 {
            let piece = match self.piece_at(sq) {
                Some(p) if p.color == side => p,
                _ => continue,
            };
            match piece.kind {
                PieceType::Pawn => self.gen_pawn_moves(sq, piece, &mut moves),
                PieceType::Knight => {
                    for (df, dr) in KNIGHT_OFFSETS {
                        if let Some(to) = offset_square(sq, df, dr) {
                            self.push_if_target_ok(sq, to, piece, None, &mut moves);
                        }
                    }
                }
                PieceType::Bishop => {
                    for (df, dr) in BISHOP_DIRS {
                        self.gen_ray_moves(sq, piece, df, dr, &mut moves);
                    }
                }
                PieceType::Rook => {
                    for (df, dr) in ROOK_DIRS {
                        self.gen_ray_moves(sq, piece, df, dr, &mut moves);
                    }
                }
                PieceType::Queen => {
                    for (df, dr) in BISHOP_DIRS {
                        self.gen_ray_moves(sq, piece, df, dr, &mut moves);
                    }
                    for (df, dr) in ROOK_DIRS {
                        self.gen_ray_moves(sq, piece, df, dr, &mut moves);
                    }
                }
                PieceType::King => {
                    for (df, dr) in KING_OFFSETS {
                        if let Some(to) = offset_square(sq, df, dr) {
                            self.push_if_target_ok(sq, to, piece, None, &mut moves);
                        }
                    }
                    self.gen_castle_moves(sq, &mut moves);
                }
            }
        }
        moves
    }

    fn gen_pawn_moves(&self, sq: u8, piece: Piece, moves: &mut Vec<Move>) {
        let side = piece.color;
        let (dir, start_rank, promo_rank) = match side {
            Color::White => (8i8, 1u8, 7u8),
            Color::Black => (-8i8, 6u8, 0u8),
        };
        let one = sq as i8 + dir;
        if (0..64).contains(&one) {
            let to = one as u8;
            if self.piece_at(to).is_none() {
                if rank_of(to) == promo_rank {
                    for promo in [PieceType::Queen, PieceType::Rook, PieceType::Bishop, PieceType::Knight] {
                        moves.push(Move { from: sq, to, promotion: Some(promo), is_castle: false, is_en_passant: false });
                    }
                } else {
                    moves.push(Move::simple(sq, to));
                }
                if rank_of(sq) == start_rank {
                    let two = (sq as i8 + 2 * dir) as u8;
                    if self.piece_at(two).is_none() {
                        moves.push(Move::simple(sq, two));
                    }
                }
            }
            for df in [-1i8, 1] {
                if let Some(to) = offset_square(sq, df, dir / 8) {
                    if let Some(target) = self.piece_at(to) {
                        if target.color != side {
                            if rank_of(to) == promo_rank {
                                for promo in [PieceType::Queen, PieceType::Rook, PieceType::Bishop, PieceType::Knight] {
                                    moves.push(Move { from: sq, to, promotion: Some(promo), is_castle: false, is_en_passant: false });
                                }
                            } else {
                                moves.push(Move::simple(sq, to));
                            }
                        }
                    } else if self.ep_square == Some(to) {
                        moves.push(Move { from: sq, to, promotion: None, is_castle: false, is_en_passant: true });
                    }
                }
            }
        }
    }

    fn push_if_target_ok(&self, from: u8, to: u8, piece: Piece, promo: Option<PieceType>, moves: &mut Vec<Move>) {
        match self.piece_at(to) {
            Some(p) if p.color == piece.color => {}
            Some(_) | None => moves.push(Move {
                from,
                to,
                promotion: promo,
                is_castle: false,
                is_en_passant: false,
            }),
        }
    }

    fn gen_ray_moves(&self, from: u8, piece: Piece, df: i8, dr: i8, moves: &mut Vec<Move>) {
        let mut cur = from;
        loop {
            let next = match offset_square(cur, df, dr) {
                Some(n) => n,
                None => break,
            };
            match self.piece_at(next) {
                Some(p) => {
                    if p.color != piece.color {
                        moves.push(Move::simple(from, next));
                    }
                    break;
                }
                None => {
                    moves.push(Move::simple(from, next));
                    cur = next;
                }
            }
        }
    }

    fn gen_castle_moves(&self, king_sq: u8, moves: &mut Vec<Move>) {
        let side = self.side_to_move;
        let (home, k_mask, q_mask, rook_k, rook_q) = match side {
            Color::White => (4u8, CASTLE_WK, CASTLE_WQ, 7u8, 0u8),
            Color::Black => (60u8, CASTLE_BK, CASTLE_BQ, 63u8, 56u8),
        };
        if king_sq != home {
            return;
        }
        let opp = side.opposite();
        if self.in_check(side) {
            return;
        }
        if self.castling & k_mask != 0
            && self.piece_at(rook_k) == Some(Piece { color: side, kind: PieceType::Rook })
            && self.piece_at(home + 1).is_none()
            && self.piece_at(home + 2).is_none()
            && !self.is_square_attacked(home + 1, opp)
            && !self.is_square_attacked(home + 2, opp)
        {
            moves.push(Move { from: home, to: home + 2, promotion: None, is_castle: true, is_en_passant: false });
        }
        if self.castling & q_mask != 0
            && self.piece_at(rook_q) == Some(Piece { color: side, kind: PieceType::Rook })
            && self.piece_at(home - 1).is_none()
            && self.piece_at(home - 2).is_none()
            && self.piece_at(home - 3).is_none()
            && !self.is_square_attacked(home - 1, opp)
            && !self.is_square_attacked(home - 2, opp)
        {
            moves.push(Move { from: home, to: home - 2, promotion: None, is_castle: true, is_en_passant: false });
        }
    }

    pub fn generate_legal(&self) -> Vec<Move> {
        let mut out = Vec::new();
        let mut b = self.clone();
        for m in self.generate_pseudo() {
            let undo = b.make_move(m);
            let mover = b.side_to_move.opposite();
            if !b.in_check(mover) {
                out.push(m);
            }
            b.unmake_move(m, undo);
        }
        out
    }

    pub fn make_move(&mut self, m: Move) -> Undo {
        let piece = self.squares[m.from as usize].expect("bidak asal harus ada");
        let is_pawn = piece.kind == PieceType::Pawn;
        let mut captured_sq = m.to;
        if m.is_en_passant {
            captured_sq = if piece.color == Color::White { m.to - 8 } else { m.to + 8 };
        }
        let mut undo = Undo {
            castling: self.castling,
            ep: self.ep_square,
            halfmove: self.halfmove,
            fullmove: self.fullmove,
            captured: None,
        };
        if let Some(cap) = self.squares[captured_sq as usize] {
            undo.captured = Some((captured_sq, cap));
            self.squares[captured_sq as usize] = None;
        }
        self.squares[m.from as usize] = None;
        self.squares[m.to as usize] = Some(match m.promotion {
            Some(k) => Piece { color: piece.color, kind: k },
            None => piece,
        });
        if m.is_castle {
            match (piece.color, m.to) {
                (Color::White, 6) => {
                    self.squares[5] = self.squares[7];
                    self.squares[7] = None;
                }
                (Color::White, 2) => {
                    self.squares[3] = self.squares[0];
                    self.squares[0] = None;
                }
                (Color::Black, 62) => {
                    self.squares[61] = self.squares[63];
                    self.squares[63] = None;
                }
                (Color::Black, 58) => {
                    self.squares[59] = self.squares[56];
                    self.squares[56] = None;
                }
                _ => {}
            }
        }
        self.castling &= CASTLE_MASK[m.from as usize] & CASTLE_MASK[m.to as usize];
        self.ep_square = if is_pawn && (m.to as i16 - m.from as i16).abs() == 16 {
            Some(((m.from as i16 + m.to as i16) / 2) as u8)
        } else {
            None
        };
        self.halfmove = if is_pawn || undo.captured.is_some() {
            0
        } else {
            self.halfmove + 1
        };
        if piece.color == Color::Black {
            self.fullmove += 1;
        }
        self.side_to_move = self.side_to_move.opposite();
        undo
    }

    pub fn unmake_move(&mut self, m: Move, undo: Undo) {
        self.side_to_move = self.side_to_move.opposite();
        let mover = self.side_to_move;
        let piece = self.squares[m.to as usize].expect("bidak tujuan harus ada");
        let original = if m.promotion.is_some() {
            Piece { color: mover, kind: PieceType::Pawn }
        } else {
            piece
        };
        self.squares[m.from as usize] = Some(original);
        self.squares[m.to as usize] = None;
        if let Some((csq, cap)) = undo.captured {
            self.squares[csq as usize] = Some(cap);
        }
        if m.is_castle {
            match (mover, m.to) {
                (Color::White, 6) => {
                    self.squares[7] = self.squares[5];
                    self.squares[5] = None;
                }
                (Color::White, 2) => {
                    self.squares[0] = self.squares[3];
                    self.squares[3] = None;
                }
                (Color::Black, 62) => {
                    self.squares[63] = self.squares[61];
                    self.squares[61] = None;
                }
                (Color::Black, 58) => {
                    self.squares[56] = self.squares[59];
                    self.squares[59] = None;
                }
                _ => {}
            }
        }
        self.castling = undo.castling;
        self.ep_square = undo.ep;
        self.halfmove = undo.halfmove;
        self.fullmove = undo.fullmove;
    }

    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut nodes = 0u64;
        let mut b = self.clone();
        for m in self.generate_legal() {
            let undo = b.make_move(m);
            nodes += b.perft(depth - 1);
            b.unmake_move(m, undo);
        }
        nodes
    }
}
