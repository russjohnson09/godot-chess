extends Node2D

#https://github.com/kmar/chess_svg_piece_sets

@onready var label = $Label
@onready var chess_board = $Control
var chess_session = ChessSession.new()
#var chess_session = ClassDB.instantiate("ChessSession")

var db_path := OS.get_user_data_dir().path_join("game.sqlite")


func _ready() -> void:
	chess_board.set_chess_session(chess_session)

	#print(ClassDB.class_exists("ChessSession"))
	
	#print(chess_session)

	#var greeter = RustGreeter.new()
	
	
	var get_greeting = $RustGreeter.greet("hi")
	get_greeting = chess_session.get_fen()	
	
	
	label.text = get_greeting
	
	
	pass
	
func _process(delta):
	var fen = chess_session.get_fen()
	if fen != $TextEdit.text:
		$TextEdit.text = chess_session.get_fen()


func _on_button_pressed() -> void:
	
	var move = chess_session.get_move()
	print("next mov 234234234e ", move)
	chess_session.apply_move(move)
	
	label.text = chess_session.get_fen()

	pass # Replace with function body.


func _on_save_btn_pressed() -> void:
	
	print(db_path)
	chess_session.save(db_path)

	
	pass # Replace with function body.


func _on_ai_timer_timeout() -> void:
	var side_to_move: String = chess_session.get_side_to_move()
	#print(side_to_move)
	
	if side_to_move == 'b':
		print("ai move")
		var move = chess_session.get_move()
		print("move ", move)
		chess_board.submit_move(move)
	pass # Replace with function body.
