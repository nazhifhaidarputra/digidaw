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
}. Die Datei hat { $bpm } BPM; das Projekt-Tempo bleibt unverändert.
source-rename = { $plugin } umbenennen
source-instrument-name = Instrumentname
source-empty-shows = Leer zeigt { $plugin }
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
source-keep-the-voice-character-when = Stimmcharakter beim Verschieben der Tonhöhe erhalten
source-tempo = Tempo
source-detect-tempo = Tempo erkennen
source-tempo-range-hint = Wähle den BPM-Bereich für die Suche.
source-set-tempo = Tempo festlegen
source-set-tempo-hint = Gib das Tempo ein, in dem die Aufnahme entstand. Es ersetzt das erkannte Tempo und die Beats.
source-tempo-invalid = Gib ein Tempo von 20 bis 400 BPM ein
source-replace-audio = Audio ersetzen
source-fit-to-tempo = An Tempo anpassen
source-beat-by-beat = Schlag für Schlag
source-put-in-timeline = In Zeitleiste platzieren
source-format-value = { $rate } Hz / { $channels } Kan.
source-duration = Dauer
source-duration-value = { $seconds } s
source-path = Pfad
source-trim-start = Anfang trimmen
source-trim-end = Ende trimmen
source-plays-seconds = Spielt { $seconds } s
source-mode-resampled = Neu abgetastet
source-mode-stretch = Gedehnt
source-mode-default-hint = Spielt in eigener Geschwindigkeit
source-mode-resampled-hint = Folgt dem Tempo, die Tonhöhe ändert sich mit
source-mode-stretch-hint = Folgt dem Tempo, behält die Tonhöhe
source-normalize = Normalisieren
source-invert = Phase umkehren
source-reverse = Rückwärts
source-realtime = Echtzeit
source-realtime-on-hint = Tonhöhe und Tempo laufen über einen Echtzeit-Stretcher; ausschalten, um sie offline in voller Qualität zu rendern
source-realtime-off-hint = Tonhöhe und Tempo werden offline gerendert; einschalten, um sie stattdessen während der Wiedergabe zu dehnen
source-formants = Formanten
source-tempo-detected = { $bpm } BPM · { $steady } % stabil
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo unbekannt
source-rendering = Wird gerendert…
source-fitted-beats = Schlag für Schlag angepasst
source-fitted-tempo = An Projekttempo angepasst
source-follows-tempo-live = Folgt dem Projekttempo in Echtzeit
source-warp-needs-tempo = Zuerst das Tempo erkennen
source-warp-needs-offline = Schlag für Schlag erfordert Offline-Dehnung
source-warp-hint = Schlag für Schlag dehnen, damit jeder Schlag auf dem Raster liegt
source-delete-clip-count = { $count ->
    [0] Kein Clip in der Zeitleiste verwendet sie.
    [one] 1 Clip, der sie abspielt, wird aus der Zeitleiste entfernt.
   *[other] { $count } Clips, die sie abspielen, werden aus der Zeitleiste entfernt.
}
source-delete-removed = „{ $name }“ wird aus dem Projekt entfernt. { $clips }
source-delete-audio-kept = Die Audiodatei auf dem Datenträger wird nicht gelöscht, und du kannst das rückgängig machen.
source-delete-undo = Du kannst das rückgängig machen.
source-instruments-generators = Instrumente / Generatoren
source-instruments = Instrumente
source-no-instruments = Keine Instrumente.
source-audio-clips = Audioclips
source-no-audio-files = Keine Audiodateien.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Fehler beim Laden der Audioquellen: { $error }
source-patterns = Patterns
source-no-patterns = Keine Patterns.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Audiodatei auswählen
source-choose-midi = MIDI-Datei auswählen
