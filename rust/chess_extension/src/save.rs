


pub fn save_game_to_db(
        game_uuid: &str,
        chess_board: &chess::Board,
        db_path: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
        let conn = rusqlite::Connection::open(db_path)?;

        conn.execute(
            "DROP TABLE IF EXISTS games",
            [],
        )?;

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
        let current_fen = chess_board.to_string();
        let moves_json = "";

        conn.execute(
            "INSERT INTO games (id, current_fen, moves_json)
            VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET
                    current_fen = excluded.current_fen,
                    moves_json  = excluded.moves_json,
                    updated_at  = CURRENT_TIMESTAMP",
            rusqlite::params![game_uuid, current_fen, moves_json],
        )?;

        Ok(true)
        // Ok(game_uuid)
    }