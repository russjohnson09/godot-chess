use chess::{Board, Game, ChessMove, Square, MoveGen, Rank, File};


// I want to keep the bulk of the chess logic separate from godot.
// The game lib.rs has its own legal_moves_from which will convert this to a PackedStringArray
pub fn legal_moves_from(chess_board: &chess::Board, row: usize , col: usize) -> Vec<String> {
    let mut destinations: Vec<String> = Vec::new();

    if !(0..8).contains(&row) || !(0..8).contains(&col) {
        return destinations;
    }

    let source = Square::make_square(
        Rank::from_index(7 - row),
        File::from_index(col),
    );

    for chess_move in MoveGen::new_legal(chess_board) {
        if chess_move.get_source() == source {
            destinations.push(chess_move.get_dest().to_string());
        }
    }

    destinations
}