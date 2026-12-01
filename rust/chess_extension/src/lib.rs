use godot::prelude::*;
use chess::{Board, Game};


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
}

#[godot_api]
impl IRefCounted for ChessSession {
    fn init(base: Base<RefCounted>) -> Self {
        let game = Game::new();
        let board = game.current_position();

        Self { base, game, board }
    }
}

#[godot_api]
impl ChessSession {
    #[func]
    fn new_game(&mut self) {
        self.game = Game::new();
        self.board = self.game.current_position();
    }

    #[func]
    fn get_fen(&self) -> String {
        self.board.to_string()
    }

    // Add methods such as make_move() and get_legal_targets() here.
}