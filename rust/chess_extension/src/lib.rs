pub mod ai;
pub mod save;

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
    board: Board,
    game_uuid: String,
}

#[godot_api]
impl IRefCounted for ChessSession {
    fn init(base: Base<RefCounted>) -> Self {
        let game = Game::new();
        let board = game.current_position();
        let game_uuid = uuid::Uuid::new_v4().to_string();

        Self { base, game, board, game_uuid }
    }
}

#[godot_api]
impl ChessSession {
    #[func]
    fn new_game(&mut self) {
        self.game = Game::new();
        self.board = self.game.current_position();
        self.game_uuid = uuid::Uuid::new_v4().to_string()
    }

    #[func]
    fn get_fen(&self) -> String {
        self.board.to_string()
    }

    #[func]
    fn get_move(&self) -> GString {
        choose_pleco_move(&self.board).map(GString::from)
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
        self.board = self.game.current_position();

    }


    #[func]
    fn save(&self, path: String) {
        save_game_to_db(self.game_uuid.as_str(), &self.board, path.as_str());
    }
    

    // Add methods such as make_move() and get_legal_targets() here.
}