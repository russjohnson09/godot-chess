extends AudioStreamPlayer

const SAMPLE_RATE := 44100.0

var synth: SineSynth
var playback: AudioStreamGeneratorPlayback

func _ready() -> void:
	var generator := AudioStreamGenerator.new()
	generator.mix_rate = SAMPLE_RATE
	generator.buffer_length = 0.2
	#generator.buffer_length = 1.0

	stream = generator

	synth = SineSynth.new()
	play()
	playback = get_stream_playback() as AudioStreamGeneratorPlayback

	#synth.note_on(69, 1.0) # A4 for one second
	synth.note_on(69, 10.0) # A4 for 10 seconds

func _process(_delta: float) -> void:
	if playback == null:
		return

	while playback.get_frames_available() >= 256:
		var block: PackedVector2Array = synth.try_get_block()

		if block.is_empty():
			break

		playback.push_buffer(block)
