use egui::{Color32, FontId, Sense, Vec2};

fn draw_chessboard(ui: &mut egui::Ui, board: &[[Option<char>; 8]; 8]) -> Option<(usize, usize)> {
    let side = 480.0;
    let square = side / 8.0;

    let (rect, response) =
        ui.allocate_exact_size(Vec2::splat(side), Sense::click());

    let painter = ui.painter_at(rect);

    for row in 0..8 {
        for col in 0..8 {
            let x = rect.left() + col as f32 * square;
            let y = rect.top() + row as f32 * square;

            let square_rect = egui::Rect::from_min_size(
                egui::pos2(x, y),
                Vec2::splat(square),
            );

            let color = if (row + col) % 2 == 0 {
                Color32::from_rgb(240, 217, 181)
            } else {
                Color32::from_rgb(181, 136, 99)
            };

            painter.rect_filled(square_rect, 0.0, color);

            if let Some(piece) = board[row][col] {
                painter.text(
                    square_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    piece,
                    FontId::proportional(square * 0.75),
                    Color32::BLACK,
                );
            }
        }
    }

    response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .map(|pos| {
            let col = ((pos.x - rect.left()) / square) as usize;
            let row = ((pos.y - rect.top()) / square) as usize;
            (row.min(7), col.min(7))
        })
}