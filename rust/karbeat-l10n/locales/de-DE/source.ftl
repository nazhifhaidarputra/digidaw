source-could-not-select-audio = Audio konnte nicht ausgewählt werden
source-loading-audio = Audio wird geladen...
source-could-not-select-midi = MIDI-Datei konnte nicht ausgewählt werden
source-importing-midi = MIDI wird importiert...
source-midi-imported-title = MIDI-Datei importiert
source-midi-imported = Hinzugefügt: { $tracks ->
    [one] 1 Sampler-Spur
   *[other] { $tracks } Sampler-Spuren
} mit { $notes ->
    [one] 1 Note
   *[other] { $notes } Noten
}.
source-midi-imported-with-tempo = Hinzugefügt: { $tracks ->
    [one] 1 Sampler-Spur
   *[other] { $tracks } Sampler-Spuren
} mit { $notes ->
    [one] 1 Note
   *[other] { $notes } Noten
}. Die Datei hat { $bpm } BPM, dein Projekttempo bleibt, wie es ist.
source-rename = { $plugin } umbenennen
source-instrument-name = Instrumentname
source-empty-shows = Wenn leer, wird { $plugin } angezeigt
source-rename-pattern = Pattern umbenennen
source-new-pattern-name = Neuer Pattern-Name
source-delete-audio-source = Audioquelle löschen?
source-delete-pattern = Pattern löschen?
source-error = Fehler: { $error }
source-preview = Vorhören
source-stop = Stopp
source-trim-start-s = Anfang trimmen (s)
source-trim-end-s = Ende trimmen (s)
source-reset-trim = Trimmen zurücksetzen
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain } %
source-release = Release { $time }
source-loop-crossfade = Loop-Überblendung { $time }
source-points = Punkte { $count }
source-audio-edit = Audiobearbeitung
source-pitch = Tonhöhe
source-fine = Fein
source-keep-the-voice-character-when = Stimmen auch bei geänderter Tonhöhe natürlich halten
source-tempo = Tempo
source-detect-tempo = Tempo erkennen
source-tempo-range-hint = In welchem BPM-Bereich soll gesucht werden?
source-set-tempo = Tempo festlegen
source-set-tempo-hint = Gib das Tempo der Aufnahme ein. Es ersetzt das erkannte Tempo und die erkannten Schläge.
source-tempo-invalid = Gib ein Tempo zwischen 20 und 400 BPM ein
source-replace-audio = Audio ersetzen
source-fit-to-tempo = An Tempo anpassen
source-beat-by-beat = Schlag für Schlag
source-put-in-timeline = In die Timeline einfügen
source-format-value = { $rate } Hz / { $channels } Kan.
source-duration = Dauer
source-duration-value = { $seconds } s
source-path = Speicherort
source-trim-start = Anfang trimmen
source-trim-end = Ende trimmen
source-plays-seconds = Spielt { $seconds } s
source-mode-resampled = Resampling
source-mode-stretch = Stretch
source-mode-default-hint = Spielt im eigenen Tempo
source-mode-resampled-hint = Folgt dem Tempo, die Tonhöhe ändert sich
source-mode-stretch-hint = Folgt dem Tempo, die Tonhöhe bleibt
source-normalize = Normalisieren
source-invert = Phase umkehren
source-reverse = Rückwärts
source-realtime = Echtzeit
source-realtime-on-hint = Tonhöhe und Tempo werden beim Abspielen angepasst. Schalte es aus, um sie vorab in bester Qualität zu rendern.
source-realtime-off-hint = Tonhöhe und Tempo werden vorab in bester Qualität gerendert. Schalte es ein, um sie beim Abspielen anzupassen.
source-formants = Formanten
source-tempo-detected = { $bpm } BPM · { $steady } % stabil
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo unbekannt
source-rendering = Wird gerendert…
source-fitted-beats = Schlag für Schlag angepasst
source-fitted-tempo = An Projekttempo angepasst
source-follows-tempo-live = Folgt dem Projekttempo in Echtzeit
source-warp-needs-tempo = Erkenne zuerst das Tempo
source-warp-needs-offline = Schalte Echtzeit aus, um Schlag für Schlag anzupassen
source-warp-hint = Dehnt das Audio so, dass jeder Schlag auf dem Raster liegt
source-delete-clip-count = { $count ->
    [0] In der Timeline wird das nirgends verwendet.
    [one] 1 Clip, der das verwendet, verschwindet auch aus der Timeline.
   *[other] { $count } Clips, die das verwenden, verschwinden auch aus der Timeline.
}
source-delete-removed = „{ $name }“ wird aus dem Projekt entfernt. { $clips }
source-delete-audio-kept = Die Audiodatei selbst bleibt erhalten, und du kannst das rückgängig machen.
source-delete-undo = Du kannst das rückgängig machen.
source-instruments-generators = Instrumente / Generatoren
source-instruments = Instrumente
source-no-instruments = Noch keine Instrumente.
source-audio-clips = Audioclips
source-no-audio-files = Noch keine Audiodateien.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Audioquellen konnten nicht geladen werden: { $error }
source-patterns = Patterns
source-no-patterns = Noch keine Patterns.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Audiodatei auswählen
source-choose-midi = MIDI-Datei auswählen
