source-could-not-select-audio = Kan audio niet selecteren
source-loading-audio = Audio laden...
source-could-not-select-midi = Kan geen MIDI-bestand selecteren
source-importing-midi = MIDI importeren...
source-midi-imported-title = MIDI-bestand geïmporteerd
source-midi-imported = { $tracks ->
    [one] 1 samplertrack
   *[other] { $tracks } samplertracks
} met { $notes ->
    [one] 1 noot
   *[other] { $notes } noten
} toegevoegd.
source-midi-imported-with-tempo = { $tracks ->
    [one] 1 samplertrack
   *[other] { $tracks } samplertracks
} met { $notes ->
    [one] 1 noot
   *[other] { $notes } noten
} toegevoegd. Het bestand staat op { $bpm } BPM; het projecttempo blijft ongewijzigd.
source-rename = { $plugin } hernoemen
source-instrument-name = Instrumentnaam
source-empty-shows = Leeg toont { $plugin }
source-rename-pattern = Patroon hernoemen
source-new-pattern-name = Nieuwe patroonnaam
source-delete-audio-source = Audiobron verwijderen?
source-delete-pattern = Patroon verwijderen?
source-error = Fout: { $error }
source-preview = Voorbeluisteren
source-stop = Stoppen
source-trim-start-s = Begin inkorten (s)
source-trim-end-s = Einde inkorten (s)
source-reset-trim = Inkorting herstellen
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain }%
source-release = Release { $time }
source-loop-crossfade = Lus-crossfade { $time }
source-points = Punten { $count }
source-audio-edit = Audiobewerking
source-pitch = Toonhoogte
source-fine = Fijn
source-keep-the-voice-character-when = Stemkarakter behouden bij toonhoogteverschuiving
source-tempo = Tempo
source-detect-tempo = Tempo detecteren
source-tempo-range-hint = Kies het BPM-bereik om in te zoeken.
source-set-tempo = Tempo instellen
source-set-tempo-hint = Typ het tempo waarin de audio is opgenomen. Het vervangt het gedetecteerde tempo en de beats.
source-tempo-invalid = Voer een tempo in van 20 tot 400 BPM
source-replace-audio = Audio vervangen
source-fit-to-tempo = Aan tempo aanpassen
source-beat-by-beat = Tel voor tel
source-put-in-timeline = In tijdlijn plaatsen
source-format-value = { $rate } Hz / { $channels } kan.
source-duration = Duur
source-duration-value = { $seconds } s
source-path = Pad
source-trim-start = Begin inkorten
source-trim-end = Einde inkorten
source-plays-seconds = Speelt { $seconds } s
source-mode-resampled = Hersampled
source-mode-stretch = Gerekt
source-mode-default-hint = Speelt op eigen snelheid
source-mode-resampled-hint = Volgt het tempo, de toonhoogte verandert mee
source-mode-stretch-hint = Volgt het tempo, behoudt de toonhoogte
source-normalize = Normaliseren
source-invert = Fase omkeren
source-reverse = Achterstevoren
source-realtime = Realtime
source-realtime-on-hint = Toonhoogte en tempo lopen via een realtime stretcher; zet uit om ze offline op volle kwaliteit te renderen
source-realtime-off-hint = Toonhoogte en tempo worden offline gerenderd; zet aan om ze tijdens het afspelen te rekken
source-formants = Formanten
source-tempo-detected = { $bpm } BPM · { $steady }% stabiel
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo onbekend
source-rendering = Renderen…
source-fitted-beats = Tel voor tel aangepast
source-fitted-tempo = Aangepast aan projecttempo
source-follows-tempo-live = Volgt het projecttempo in realtime
source-warp-needs-tempo = Detecteer eerst het tempo
source-warp-needs-offline = Tel voor tel vereist offline rekken
source-warp-hint = Tel voor tel rekken zodat elke tel op het raster valt
source-delete-clip-count = { $count ->
    [0] Geen clip op de tijdlijn gebruikt deze.
    [one] 1 clip die deze afspeelt, wordt van de tijdlijn verwijderd.
   *[other] { $count } clips die deze afspelen, worden van de tijdlijn verwijderd.
}
source-delete-removed = ‘{ $name }’ wordt uit het project verwijderd. { $clips }
source-delete-audio-kept = Het audiobestand op schijf wordt niet verwijderd, en je kunt dit ongedaan maken.
source-delete-undo = Je kunt dit ongedaan maken.
source-instruments-generators = Instrumenten / Generatoren
source-instruments = Instrumenten
source-no-instruments = Geen instrumenten.
source-audio-clips = Audioclips
source-no-audio-files = Geen audiobestanden.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Fout bij laden van audiobronnen: { $error }
source-patterns = Patronen
source-no-patterns = Geen patronen.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Kies een audiobestand
source-choose-midi = Kies een MIDI-bestand
