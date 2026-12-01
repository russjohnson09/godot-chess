extends Node2D


@onready var label = $Label
var chess_session = ChessSession.new()
#var chess_session = ClassDB.instantiate("ChessSession")


func _ready() -> void:
	
	#print(ClassDB.class_exists("ChessSession"))
	
	#print(chess_session)

	#var greeter = RustGreeter.new()
	
	
	var get_greeting = $RustGreeter.greet("hi")
	get_greeting = chess_session.get_fen()
	
	print(get_greeting)
	
	
	label.text = get_greeting
	
	
	pass
