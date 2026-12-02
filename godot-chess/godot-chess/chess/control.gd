
extends Control

@onready var grid: GridContainer = $Grid

const PIECES := {
	"K": "♔", "Q": "♕", "R": "♖", "B": "♗", "N": "♘", "P": "♙",
	"k": "k", "q": "q", "r": "r", "b": "b", "n": "n", "p": "p",
}

var board := [
	["r", "n", "b", "q", "k", "b", "n", "r"],
	["p", "p", "p", "p", "p", "p", "p", "p"],
	["",  "",  "",  "",  "",  "",  "",  ""],
	["",  "",  "",  "",  "",  "",  "",  ""],
	["",  "",  "",  "",  "",  "",  "",  ""],
	["",  "",  "",  "",  "",  "",  "",  ""],
	["P", "P", "P", "P", "P", "P", "P", "P"],
	["R", "N", "B", "Q", "K", "B", "N", "R"],
]

#board := fen_to_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq")

var selected_square := Vector2i(-1, -1)

func _ready() -> void:
	board = fen_to_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq")
	grid.columns = 8
	for row in range(8):
		for col in range(8):
			var square := Button.new()
			square.custom_minimum_size = Vector2(72, 72)
			square.add_theme_font_size_override("font_size", 40)
			square.pressed.connect(_on_square_clicked.bind(row, col))
			grid.add_child(square)
	_refresh_board()

func _refresh_board() -> void:
	for row in range(8):
		for col in range(8):
			var square: Button = grid.get_child(row * 8 + col)
			square.text = PIECES.get(board[row][col], "")
			var color := Color("#f0d9b5") if (row + col) % 2 == 0 else Color("#b58863")
			square.add_theme_stylebox_override("normal", _square_style(color))

func _square_style(color: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	return style

func _on_square_clicked(row: int, col: int) -> void:
	if selected_square.x == -1:
		if board[row][col] != "":
			selected_square = Vector2i(row, col)
		return

	var from := selected_square
	board[row][col] = board[from.x][from.y]
	board[from.x][from.y] = ""
	selected_square = Vector2i(-1, -1)
	_refresh_board()
	
	
func fen_to_board(fen: String) -> Array:
	var board: Array = []
	var fields := fen.strip_edges().split(" ", false)
	if fields.is_empty():
		return []

	var ranks := fields[0].split("/")
	if ranks.size() != 8:
		return []

	const PIECES := "KQRBNPkqrbnp"

	for rank in ranks:
		var row: Array = []
		for ch in rank:
			if ch in "12345678":
				for i in range(int(ch)):
					row.append("")
			elif ch in PIECES:
				row.append(ch)
			else:
				return []

		if row.size() != 8:
			return []
		board.append(row)

	return board
