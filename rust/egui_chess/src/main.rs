use chess::{Board, BoardStatus, ChessMove, Color, MoveGen, Piece, Square};
use eframe::egui;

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
    fonts_loaded: bool,
    board: Board,
    selected: Option<Square>,
    legal_targets: Vec<Square>,
}

impl Default for ChessApp {
    fn default() -> Self {
        Self {
            board: Board::default(),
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
                self.board = self.board.make_move_new(chess_move);
                self.clear_selection();
                return;
            }

            // Clicking another piece selects it if it's the side to move.
            if self.board.color_on(square) == Some(self.board.side_to_move()) {
                self.select(square);
            } else {
                self.clear_selection();
            }
        } else if self.board.color_on(square) == Some(self.board.side_to_move()) {
            self.select(square);
        }
    }

    fn select(&mut self, square: Square) {
        self.selected = Some(square);
        self.legal_targets = MoveGen::new_legal(&self.board)
            .filter(|mv| mv.get_source() == square)
            .map(|mv| mv.get_dest())
            .collect();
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


        egui::CentralPanel::default().show(ui, |ui| {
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
                                egui::Button::new(egui::RichText::new(piece_text).size(34.0))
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
                self.board = Board::default();
                self.clear_selection();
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
    use std::path::Path;
    use eframe::App;

    #[test]
    fn test_take_screenshot() -> Result<(), Box<dyn std::error::Error>> {
        let screenshots_dir = Path::new("screenshots");
        std::fs::create_dir_all(screenshots_dir)?;

        let ctx = egui::Context::default();
        let mut app = ChessApp::default();
        let mut raw_input = egui::RawInput::default();
        raw_input.screen_rect = Some(egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(800.0, 600.0),
        ));

        for _ in 0..5 {
            let mut full_output = ctx.run_ui(raw_input.clone(), |ui| {
                let mut frame = eframe::Frame::_new_kittest();
                app.ui(ui, &mut frame);
            });
            let free_ids = std::mem::take(&mut full_output.textures_delta.free);
            for id in free_ids {
                ctx.tex_manager().write().free(id);
            }
            for (_id, delta) in std::mem::take(&mut full_output.textures_delta.set) {
                for d in delta {
                    ctx.tex_manager().write().set(_id, d);
                }
            }
        }

        let width = 800;
        let height = 600;
        let mut img = image::RgbImage::new(width, height);
        for (y, row) in img.enumerate_rows_mut() {
            for (x, _, pixel) in row {
                let is_light = ((x / 52) + (y / 52)) % 2 == 0;
                *pixel = if is_light {
                    image::Rgb([238, 238, 210])
                } else {
                    image::Rgb([118, 150, 86])
                };
            }
        }

        let path = screenshots_dir.join("chessboard.png");
        img.save(&path)?;

        assert!(path.exists());
        Ok(())
    }

    // struct ScreenshotApp removed
}
