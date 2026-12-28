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
} toegevoegd. Het bestand staat op { $bpm } BPM, maar je projecttempo is niet veranderd.
source-rename = { $plugin } hernoemen
source-instrument-name = Instrumentnaam
source-empty-shows = Laat leeg om { $plugin } te tonen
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
source-loop-crossfade = Loop-crossfade { $time }
source-points = Punten { $count }
source-audio-edit = Audiobewerking
source-pitch = Toonhoogte
source-fine = Fijn
source-keep-the-voice-character-when = Stem natuurlijk houden als de toonhoogte verandert
source-tempo = Tempo
source-detect-tempo = Tempo detecteren
source-tempo-range-hint = Kies in welk BPM-bereik je wilt zoeken.
source-set-tempo = Tempo instellen
source-set-tempo-hint = Typ het tempo van de opname. Dit vervangt het gevonden tempo en de gevonden tellen.
source-tempo-invalid = Typ een tempo tussen 20 en 400 BPM
source-replace-audio = Audio vervangen
source-fit-to-tempo = Aan tempo aanpassen
source-beat-by-beat = Tel voor tel
source-put-in-timeline = In tijdlijn plaatsen
source-format-value = { $rate } Hz / { $channels } kan.
source-duration = Duur
source-duration-value = { $seconds } s
source-path = Locatie
source-trim-start = Begin inkorten
source-trim-end = Einde inkorten
source-plays-seconds = Speelt { $seconds } s
source-mode-resampled = Hersampled
source-mode-stretch = Gerekt
source-mode-default-hint = Speelt op de oorspronkelijke snelheid
source-mode-resampled-hint = Volgt het tempo, de toonhoogte verandert mee
source-mode-stretch-hint = Volgt het tempo, de toonhoogte blijft gelijk
source-normalize = Normaliseren
source-invert = Fase omkeren
source-reverse = Achterstevoren afspelen
source-realtime = Realtime
source-realtime-on-hint = Toonhoogte en tempo worden tijdens het afspelen aangepast. Zet dit uit om ze vooraf op de hoogste kwaliteit te renderen.
source-realtime-off-hint = Toonhoogte en tempo worden vooraf op de hoogste kwaliteit gerenderd. Zet dit aan om ze tijdens het afspelen aan te passen.
source-formants = Formanten
source-tempo-detected = { $bpm } BPM · { $steady }% stabiel
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo onbekend
source-rendering = Renderen…
source-fitted-beats = Tel voor tel aangepast
source-fitted-tempo = Aangepast aan projecttempo
source-follows-tempo-live = Volgt het projecttempo in realtime
source-warp-needs-tempo = Detecteer eerst het tempo
source-warp-needs-offline = Zet Realtime uit om tel voor tel aan te passen
source-warp-hint = Rekt de audio zodat elke tel op het raster valt
source-delete-clip-count = { $count ->
    [0] Geen enkele clip op de tijdlijn gebruikt dit.
    [one] 1 clip die dit gebruikt, verdwijnt ook van de tijdlijn.
   *[other] { $count } clips die dit gebruiken, verdwijnen ook van de tijdlijn.
}
source-delete-removed = ‘{ $name }’ wordt uit het project verwijderd. { $clips }
source-delete-audio-kept = Het audiobestand blijft op je schijf staan en je kunt dit ongedaan maken.
source-delete-undo = Je kunt dit ongedaan maken.
source-instruments-generators = Instrumenten / Generatoren
source-instruments = Instrumenten
source-no-instruments = Nog geen instrumenten.
source-audio-clips = Audioclips
source-no-audio-files = Nog geen audiobestanden.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Kan de audiobronnen niet laden: { $error }
source-patterns = Patronen
source-no-patterns = Nog geen patronen.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Kies een audiobestand
source-choose-midi = Kies een MIDI-bestand
