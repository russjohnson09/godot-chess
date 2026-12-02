use chess::{Board, BoardStatus, ChessMove, Color, Game, MoveGen, Piece, Square};


use pleco::{
    bot_prelude::{AlphaBetaSearcher, Searcher},
    Board as PlecoBoard,
};


pub fn choose_pleco_move(chess_board: &chess::Board) -> Option<String> {
    choose_pleco_move_at_depth(chess_board, 4)
}

fn choose_pleco_move_at_depth(chess_board: &chess::Board, depth: u16) -> Option<String> {
    // The `chess` crate's board string may omit FEN's halfmove/fullmove fields.
    let fen = chess_board.to_string();
    let fields: Vec<_> = fen.split_whitespace().collect();
    let fen = if fields.len() == 4 {
        format!("{fen} 0 1")
    } else {
        fen
    };

    let pleco_board = PlecoBoard::from_fen(&fen).ok()?;

    // Avoid asking the searcher for a move in a finished position.
    if pleco_board.generate_moves().is_empty() {
        return None;
    }

    let best = AlphaBetaSearcher::best_move(pleco_board, depth);
    Some(best.stringify())
}