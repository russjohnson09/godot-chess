use chess::{Board, BoardStatus, ChessMove, Color, Game, MoveGen, Piece, Square};
use eframe::egui;


use pleco::{
    bot_prelude::{AlphaBetaSearcher, Searcher},
    Board as PlecoBoard,
};

fn choose_pleco_move(chess_board: &chess::Board, depth: u16) -> Option<String> {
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


// https://en.wikipedia.org/wiki/Forsyth%E2%80%93Edwards_Notation

// https://github.com/christianytan/fenpix

// https://www.chessvariants.com/d.font/
// https://www.dafont.com/chess.font
// https://www.ffonts.net/Chess-Regular.font.download
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Rust Chess",
        options,
        Box::new(|_cc| Ok(Box::new(ChessApp::default()))),
    )
}

struct ChessApp {
    game_uuid: String,
    fonts_loaded: bool,
    board: Board,
    game: Game,
    selected: Option<Square>,
    legal_targets: Vec<Square>,
}

impl Default for ChessApp {
    fn default() -> Self {
        Self {
            game_uuid: uuid::Uuid::new_v4().to_string(),
            board: Board::default(),
            game: Game::new(),
            selected: None,
            legal_targets: Vec::new(),
            fonts_loaded: false,
        }
    }
}

impl ChessApp {
    fn clear_selection(&mut self) {
        self.selected = None;
        self.legal_targets.clear();
    }

    fn click_square(&mut self, square: Square) {
        // TODO player / cpu can be black or white right now player is always white
        if Color::White != self.board.side_to_move() {
            println!("not your move");
            return;
        }
        // println!("click_square");
        let side_to_move = self.board.side_to_move();
        let color_on = self.board.color_on(square);
        println!("click_square: {square} {color_on:?} {side_to_move:?}");
        // println!("{square:?}");
        // println!("click_square: {square}");
        // println!("click_square: {from}");
        // println!("click_square: {self.selected}");

        // run if self.selected is set, sets the self.selected value to from not by reference
        // So this only runs after a piece is selected
        if let Some(from) = self.selected {
            // Clicking a legal destination makes the move.
            if self.legal_targets.contains(&square) {
                let promotion = if self.board.piece_on(from) == Some(Piece::Pawn)
                    && matches!(
                        (self.board.color_on(from), square.get_rank().to_index()),
                        (Some(Color::White), 7) | (Some(Color::Black), 0)
                    ) {
                    Some(Piece::Queen)
                } else {
                    None
                };
                // Default promotion choice: queen.
                let chess_move = ChessMove::new(from, square, promotion);
                self.game.make_move(chess_move);
                self.board = self.game.current_position();
                self.clear_selection();
                println!("legal move made");
                // println!("{:?}", self.board);
                // let fen = format!("{:?}", self.game.current_position());
                let fen = self.game.current_position().to_string();

                println!("{fen}");
                for action in self.game.actions() {
                    println!("{action:?}");
                }

                // let uci_move = self.choose_move(fen.as_str());

                // println!("{uci_move:?}");
                // choose_pleco_move
                if let Some(uci_move) = choose_pleco_move(&self.board, 4) {
                    println!("Pleco chose: {uci_move}");
                    // Apply the move to your `chess` crate board here.
                    let chess_move: ChessMove = uci_move.parse()
                        .expect("Invalid UCI move");

                    println!("{chess_move:?}");
                    self.game.make_move(chess_move);
                    self.board = self.game.current_position();
                    self.clear_selection();
                }

                return;
            }

            // Clicking another piece selects it if it's the side to move.
            if self.board.color_on(square) == Some(self.board.side_to_move()) {
                self.select(square);
            } else {
                self.clear_selection();
            }
        } else if color_on == Some(self.board.side_to_move()) {
            // board.color_on detects the color of the peice on that square.
            self.select(square);
        } else {
            println!("not a legal move or peice");
            // println!("click_square: {from}")
        }
    }

    fn select(&mut self, square: Square) {
        self.selected = Some(square);
        self.legal_targets = MoveGen::new_legal(&self.board)
            .filter(|mv| mv.get_source() == square)
            .map(|mv| mv.get_dest())
            .collect();
    }

    fn choose_move(&mut self, fen: &str) -> Option<String> {
        println!("choose_move");
        // pleco is a placeholder
        // https://sfleischman105.github.io/2017/10/26/creating-a-chess-engine.html
        let board = pleco::Board::from_fen(fen).ok()?;
        let moves = board.generate_moves();

        moves.iter().next().map(|mv| mv.stringify())
    }

    fn save_game_to_db(
        &self,
        db_path: &str,
) -> Result<&str, Box<dyn std::error::Error>> {
        let conn = rusqlite::Connection::open(db_path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS games (
                id          TEXT PRIMARY KEY NOT NULL,
                current_fen TEXT NOT NULL,
                moves_json  TEXT NOT NULL,
                created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // let id = self.game_uuid;
        // let moves_json = serde_json::to_string(&self.move_history)?;
        let current_fen = self.board.to_string();
        let moves_json = "";

        conn.execute(
            "INSERT INTO games (id, current_fen, moves_json)
            VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET
                    current_fen = excluded.current_fen,
                    moves_json  = excluded.moves_json,
                    updated_at  = CURRENT_TIMESTAMP",
            rusqlite::params![self.game_uuid.as_str(), current_fen, moves_json],
        )?;

        Ok(self.game_uuid.as_str())
    }
}

impl eframe::App for ChessApp {

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.fonts_loaded {
            let mut fonts = egui::FontDefinitions::default();

            // mut as in mutable
            // let mut chess_font = String::from("../assets/chess_merida_unicode.ttf");
            // chess_font = String::from("../assets/CHEQ_TT.TTF");
            // An owned String can’t be turned into a string literal—literals are fixed in the source code. But you can borrow it as a string slice (&str):
            
            // let chess_font = "../assets/CHEQ_TT.TTF"; // `text` has type `&str`

            //include_bytes! is a macro that reads a file at compile time, so its path must be a literal. 
            // It does not expand {chess_font} like a format string.

            // let chess_font = "../assets/chess_merida_unicode.ttf"; // `text` has type `&str`
            
            // compile time load
            let chess_font = include_bytes!("../assets/chess_merida_unicode.ttf").to_vec();
            
            // load at runtime
            // let chess_font = match std::fs::read("assets/chess_merida_unicode.ttf") {
            //     Ok(bytes) => bytes,
            //     Err(err) => {
            //         eprintln!("Could not load chess font: {err}");
            //         return; // exits ui()
            //     }
            // };

            
            fonts.font_data.insert(
                "chess".to_owned(),
                egui::FontData::from_owned(
                    chess_font
                ).into(),
            );

            // replace font
            // fonts
            //     .families
            //     .get_mut(&egui::FontFamily::Proportional)
            //     .unwrap()
            //     .insert(0, "chess".to_owned());

            // add new font
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .push("chess".to_owned());
            

            ui.ctx().set_fonts(fonts);
            self.fonts_loaded = true;
        }


        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).fill(egui::Color32::WHITE))
            .show(ui, |ui| {
            ui.heading("Rust Chess");

            let status = match self.board.status() {
                BoardStatus::Ongoing => match self.board.side_to_move() {
                    Color::White => "White to move",
                    Color::Black => "Black to move",
                },
                BoardStatus::Checkmate => "Checkmate",
                BoardStatus::Stalemate => "Draw by stalemate",
            };
            ui.label(status);

            ui.add_space(8.0);

            egui::Grid::new("chessboard")
                .spacing([0.0, 0.0])
                .show(ui, |ui| {
                    // Display rank 8 at the top and rank 1 at the bottom.
                    for rank_index in (0..8).rev() {
                        for file_index in 0..8 {
                            let square = Square::make_square(
                                chess::Rank::from_index(rank_index),
                                chess::File::from_index(file_index),
                            );

                            let piece_text = self
                                .board
                                .piece_on(square)
                                .map(|piece| {
                                    piece_symbol(piece, self.board.color_on(square).unwrap())
                                })
                                .unwrap_or(" ");

                            let is_light = (rank_index + file_index) % 2 == 1;
                            let mut color = if is_light {
                                egui::Color32::from_rgb(238, 238, 210)
                            } else {
                                egui::Color32::from_rgb(118, 150, 86)
                            };

                            if self.selected == Some(square) {
                                color = egui::Color32::from_rgb(246, 246, 105);
                            } else if self.legal_targets.contains(&square) {
                                color = egui::Color32::from_rgb(170, 210, 100);
                            }

                            let button =
                                egui::Button::new(egui::RichText::new(piece_text).size(34.0).color(egui::Color32::BLACK))
                                    .fill(color)
                                    .min_size(egui::vec2(52.0, 52.0));

                            if ui.add(button).clicked() {
                                self.click_square(square);
                            }
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);
            if ui.button("New game").clicked() {
                self.game = Game::new();
                self.board = self.game.current_position();
                self.clear_selection();
            }

            if ui.button("Save game").clicked() {
                // self.game = Game::new();
                // self.board = self.game.current_position();
                // self.clear_selection();
                let result = self.save_game_to_db("./games.sqlite");
                let save_status = Some(match result {
                    Ok(id) => format!("Game saved: {id}"),
                    Err(err) => format!("Save failed: {err}"),
                });
                // self.save_status
                println!("{save_status:?}")
            }
        });
    }
}

fn piece_symbol(piece: Piece, color: Color) -> &'static str {
    match (color, piece) {
        (Color::White, Piece::King) => "♔",
        (Color::White, Piece::Queen) => "♕",
        (Color::White, Piece::Rook) => "♖",
        (Color::White, Piece::Bishop) => "♗",
        (Color::White, Piece::Knight) => "♘",
        (Color::White, Piece::Pawn) => "♙",
        (Color::Black, Piece::King) => "♚",
        (Color::Black, Piece::Queen) => "♛",
        (Color::Black, Piece::Rook) => "♜",
        (Color::Black, Piece::Bishop) => "♝",
        (Color::Black, Piece::Knight) => "♞",
        (Color::Black, Piece::Pawn) => "♟",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::App;

    #[test]
    fn chess_ui_snapshot() {
        let mut app = ChessApp::default();
        let mut harness = egui_kittest::Harness::builder()
            .with_accessibility_check(false)
            .build_ui(move |ui| {
                let mut frame = eframe::Frame::_new_kittest();
                app.ui(ui, &mut frame);
            });
        harness.set_size([800.0, 600.0].into());
        harness.run();
        harness.snapshot("chessboard");
    }
}
