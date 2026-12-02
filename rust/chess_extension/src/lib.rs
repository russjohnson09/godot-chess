pub mod ai;
pub mod save;
pub mod moves;

use godot::prelude::*;
use chess::{Board, Game, ChessMove};

use crate::ai::{choose_pleco_move};
use crate::save::{save_game_to_db};


struct ChessExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ChessExtension {}

// #[class(init)] tries to create every field with Default::default(). Since chess::Game doesn’t implement Default, provide a custom initializer instead:

#[derive(GodotClass)]
#[class(base = RefCounted)]
struct ChessSession {
    //base is the GDExtension link to the Godot object that your Rust class extends—in this case, RefCounted. 
    // It lets godot-rust connect your Rust instance to Godot’s object lifecycle and base-class functionality.
    base: Base<RefCounted>,
    game: Game,
    game_uuid: String,
}

#[godot_api]
impl IRefCounted for ChessSession {
    fn init(base: Base<RefCounted>) -> Self {
        let game = Game::new();
        let game_uuid = uuid::Uuid::new_v4().to_string();

        Self { base, game, game_uuid }
    }
}

#[godot_api]
impl ChessSession {
    #[func]
    fn new_game(&mut self) {
        self.game = Game::new();
        self.game_uuid = uuid::Uuid::new_v4().to_string()
    }

    #[func]
    fn set_fen(&mut self, fen: GString) -> bool {
        let fen = fen.to_string();

        match fen.parse::<Game>() {
            Ok(game) => {
                self.game = game;
                true
            }
            Err(err) => {
                godot_error!("Invalid FEN: {err}");
                false
            }
        }
    }

    #[func]
    fn get_fen(&self) -> String {
        let board = self.game.current_position();
        board.to_string()
    }

    #[func]
    fn is_in_check(&self) -> bool {
        self.game.current_position().checkers().popcnt() > 0
    }

    #[func]
    fn is_checkmate(&self) -> bool {
        let board = self.game.current_position();
        let in_check = board.checkers().popcnt() > 0;

        in_check && chess::MoveGen::new_legal(&board).next().is_none()
    }

    #[func]
    fn get_move(&self) -> GString {
        let board = self.game.current_position();
        choose_pleco_move(&board).map(GString::from)
        .unwrap_or_default()
    }

    #[func]
    fn apply_move(&mut self, uci_move: String) {
        let Ok(chess_move) = uci_move.parse::<ChessMove>() else {
            godot_error!("Invalid UCI move");
            return;
        };
        godot_print!("Move: {chess_move:?}");

        // println!("{chess_move:?}");
        self.game.make_move(chess_move);
    }


    #[func]
    fn save(&self, path: String) {
        let board = self.game.current_position();
        save_game_to_db(self.game_uuid.as_str(), &board, path.as_str());
    }
    
    #[func]
    fn legal_moves_from(&self, row: i64, col: i64) -> PackedStringArray {
        let board = self.game.current_position();
        let moves = crate::moves::legal_moves_from(&board, row as usize, col as usize);

        let mut result = PackedStringArray::new();
        for chess_move in moves {
            result.push(&GString::from(chess_move.as_str()));
        }

        result
    }

    #[func]
    fn get_side_to_move(&self) -> GString {
        match self.game.current_position().side_to_move() {
            chess::Color::White => GString::from("w"),
            chess::Color::Black => GString::from("b"),
        }
    }
}