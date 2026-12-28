source-could-not-select-audio = Could not select audio
source-loading-audio = Loading audio...
source-could-not-select-midi = Could not select a MIDI file
source-importing-midi = Importing MIDI...
source-midi-imported-title = MIDI file imported
source-midi-imported = Added { $tracks ->
    [one] 1 sampler track
   *[other] { $tracks } sampler tracks
} with { $notes ->
    [one] 1 note
   *[other] { $notes } notes
}.
source-midi-imported-with-tempo = Added { $tracks ->
    [one] 1 sampler track
   *[other] { $tracks } sampler tracks
} with { $notes ->
    [one] 1 note
   *[other] { $notes } notes
}. The file is at { $bpm } BPM; the project tempo is unchanged.
source-rename = Rename { $plugin }
source-instrument-name = Instrument name
source-empty-shows = Leave it empty to show { $plugin }
source-rename-pattern = Rename Pattern
source-new-pattern-name = New pattern name
source-delete-audio-source = Delete audio source?
source-delete-pattern = Delete pattern?
source-error = Error: { $error }
source-preview = Preview
source-stop = Stop
source-trim-start-s = Trim start (s)
source-trim-end-s = Trim end (s)
source-reset-trim = Reset trim
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain }%
source-release = Release { $time }
source-loop-crossfade = Loop crossfade { $time }
source-points = Points { $count }
source-audio-edit = Audio edit
source-pitch = Pitch
source-fine = Fine
source-keep-the-voice-character-when = Keeps voices natural when you change the pitch
source-tempo = Tempo
source-detect-tempo = Detect tempo
source-tempo-range-hint = Choose the BPM range to search in.
source-set-tempo = Set tempo
source-set-tempo-hint = Enter the tempo the audio was recorded at. It replaces the detected tempo and beats.
source-tempo-invalid = Enter a tempo between 20 and 400 BPM
source-replace-audio = Replace audio
source-fit-to-tempo = Fit to tempo
source-beat-by-beat = Beat by beat
source-put-in-timeline = Put in timeline

source-format-value = { $rate } Hz / { $channels } Ch
source-duration = Duration
source-duration-value = { $seconds } sec
source-path = Path
source-trim-start = Trim start
source-trim-end = Trim end
source-plays-seconds = Plays { $seconds } s
source-mode-resampled = Resampled
source-mode-stretch = Stretch
source-mode-default-hint = Plays at its own speed
source-mode-resampled-hint = Follows the tempo, and the pitch changes with it
source-mode-stretch-hint = Follows the tempo and keeps its pitch
source-normalize = Normalize
source-invert = Invert
source-reverse = Reverse
source-realtime = Realtime
source-realtime-on-hint = Pitch and tempo change while the audio plays. Turn this off to render them beforehand at full quality.
source-realtime-off-hint = Pitch and tempo are rendered beforehand at full quality. Turn this on to change them while the audio plays.
source-formants = Formants
source-tempo-detected = { $bpm } BPM · { $steady }% steady
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo unknown
source-rendering = Rendering…
source-fitted-beats = Fitted beat by beat
source-fitted-tempo = Fitted to project tempo
source-follows-tempo-live = Follows the project tempo in real time
source-warp-needs-tempo = Detect the tempo first
source-warp-needs-offline = Turn off Realtime to use beat by beat
source-warp-hint = Stretches each beat so that it lands on the grid
source-delete-clip-count = { $count ->
    [0] No clip on the timeline uses it.
    [one] The clip that plays it will be removed from the timeline too.
   *[other] The { $count } clips that play it will be removed from the timeline too.
}
source-delete-removed = “{ $name }” will be removed from the project. { $clips }
source-delete-audio-kept = The audio file stays on your disk, and you can undo this.
source-delete-undo = You can undo this.

source-instruments-generators = Instruments / Generators
source-instruments = Instruments
source-no-instruments = No instruments.
source-audio-clips = Audio Clips
source-no-audio-files = No audio files.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Could not load the audio sources: { $error }
source-patterns = Patterns
source-no-patterns = No patterns.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Choose an audio file
source-choose-midi = Choose a MIDI file
