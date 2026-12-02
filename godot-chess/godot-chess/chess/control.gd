
extends Control

@onready var grid: GridContainer = $MarginContainer/AspectRatioContainer/Grid

var promotion_menu: PopupMenu
var pending_promotion_move := ""
const TEXTURES := {
	"k": preload("res://assets/chess/bk.svg"), # black king
	"q": preload("res://assets/chess/bq.svg"), # black queen
	"r": preload("res://assets/chess/br.svg"), # black rook
	"b": preload("res://assets/chess/bb.svg"), # black bishop
	"n": preload("res://assets/chess/bn.svg"), # black knight
	"p": preload("res://assets/chess/bp.svg"), # black pawn

	"K": preload("res://assets/chess/wk.svg"), # white king
	"Q": preload("res://assets/chess/wq.svg"), # white queen
	"R": preload("res://assets/chess/wr.svg"), # white rook
	"B": preload("res://assets/chess/wb.svg"), # white bishop
	"N": preload("res://assets/chess/wn.svg"), # white knight
	"P": preload("res://assets/chess/wp.svg"), # white pawnhop

}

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
#var legal_targets: Array[String] = []
# PackedStringArray is generally more efficient than an Array[String]
# It comes at a trade off of fewer convinience functions but that doesn't matter much here.
var legal_targets: PackedStringArray = PackedStringArray()

var chess_session: ChessSession

func set_chess_session(session: ChessSession) -> void:
	chess_session = session
#	set fen to position that allows castling
	var castle_fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"
	var ladders_mate = "r6r/8/8/8/7k/8/5R2/2K3R1 w - - 0 1"
	var pawn_promotion = "7k/P7/8/8/8/8/8/7K w - - 0 1"
	var en_passant = "7k/8/8/3pP3/8/8/8/7K w - d6 0 1"
	
	#chess_session.set_fen(pawn_promotion)
	_refresh_board()
	
func _square_name(row: int, col: int) -> String:
	return char("a".unicode_at(0) + col) + str(8 - row)

func _on_promotion_chosen(id: int) -> void:
	var promotion_letters := ["q", "r", "b", "n"]
	submit_move(pending_promotion_move + promotion_letters[id])
	pending_promotion_move = ""

func submit_move(uci_move: String) -> void:
	chess_session.apply_move(uci_move)
	selected_square = Vector2i(-1, -1)
	legal_targets.clear()
	_refresh_board()

func _ready() -> void:
	promotion_menu = PopupMenu.new()
	promotion_menu.add_item("Queen", 0)
	promotion_menu.add_item("Rook", 1)
	promotion_menu.add_item("Bishop", 2)
	promotion_menu.add_item("Knight", 3)
	promotion_menu.id_pressed.connect(_on_promotion_chosen)
	add_child(promotion_menu)
	
	
	grid.columns = 8
	for row in range(8):
		for col in range(8):
			var square := Button.new()
			square.custom_minimum_size = Vector2(52, 52)
			square.custom_minimum_size = Vector2(72, 72)

			square.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			square.size_flags_vertical = Control.SIZE_EXPAND_FILL
			#square.custom_minimum_size = Vector2(84, 84)
			square.add_theme_font_size_override("font_size", 40)

			square.pressed.connect(_on_square_clicked.bind(row, col))
			
			var piece_image := TextureRect.new()
			piece_image.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
			piece_image.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			piece_image.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			piece_image.mouse_filter = Control.MOUSE_FILTER_IGNORE
			square.add_child(piece_image)
			
			grid.add_child(square)
	#_refresh_board()

func _refresh_board() -> void:
	# I'd like to do more unique animations and sound effects at some point.
	# For now this just refreshes the board from the current fen.
	board = fen_to_board(chess_session.get_fen())
	var fen_fields := chess_session.get_fen().split(" ", false)
	var checked_king := "K" if fen_fields.size() > 1 and fen_fields[1] == "w" else "k"
	var in_check := chess_session.is_in_check()
	var checkmate := chess_session.is_checkmate()
	
	for row in range(8):
		for col in range(8):
			var square: Button = grid.get_child(row * 8 + col)
			var piece: String = board[row][col]
			var piece_image: TextureRect = square.get_child(0)

			square.text = PIECES.get(board[row][col], "")
			if TEXTURES.has(piece):
				#print(piece, TEXTURES[piece])
				piece_image.texture = TEXTURES[piece]
				square.text = ""
			else:
				piece_image.texture = null
				
			var color := Color("#f0d9b5") if (row + col) % 2 == 0 else Color("#b58863")
			var square_name := _square_name(row, col)
			if in_check and piece == checked_king:
				color = Color("#8b1e1e") if checkmate else Color("#d94f4f")
			elif Vector2i(row, col) == selected_square:
				color = Color("#e6c84f")
			elif square_name in legal_targets:
				color = Color("#a7c957")
			
			square.add_theme_stylebox_override("normal", _square_style(color))

func _square_style(color: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	return style

func _on_square_clicked(row: int, col: int) -> void:
	if selected_square.x == -1:
		if board[row][col] == "":
			return
		selected_square = Vector2i(row, col)
		legal_targets = chess_session.legal_moves_from(row, col)
		print("selected_square", selected_square)
		print("legal_targets", legal_targets)
		_refresh_board()
		return

	var target := _square_name(row, col)

	if target in legal_targets:
		var from := _square_name(selected_square.x, selected_square.y)
		var moving_piece: String = board[selected_square.x][selected_square.y]
		var uci_move := from + target # a7a8q is the uci for pawn promotion
		pending_promotion_move = from + target

		if (moving_piece == "P" and row == 0) or (moving_piece == "p" and row == 7):
			#uci_move += "q"
			promotion_menu.position = Vector2i(get_global_mouse_position())
			promotion_menu.popup()
			return
		
		# no promotion needed apply move immediately
		submit_move(pending_promotion_move)
	elif board[row][col] != "":
		# allow deselect by double clicking
		if selected_square.x != -1:
			selected_square = Vector2i(-1, -1)
			legal_targets.clear()
		else:
			# Select the newly clicked piece instead.
			selected_square = Vector2i(row, col)
			legal_targets = chess_session.legal_moves_from(row, col)
	else:
		selected_square = Vector2i(-1, -1)
		legal_targets.clear()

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
