## Export ranges

workspace-export-range-whole-song = Hele nummer
workspace-export-range-loop = Lusgebied

## Crash recovery

workspace-recovery-unclean-title = { -app-name } is niet goed afgesloten
workspace-recovery-forced-title = { -app-name } is geforceerd afgesloten
workspace-recovery-reports-title = Crashrapporten
workspace-recovery-reports-help = Crashrapporten blijven op deze computer. Exporteer er een om te delen bij het melden van een fout.
workspace-recovery-nothing = Er valt niets meer te herstellen.
workspace-recovery-delete-reports = Rapporten verwijderen
workspace-recovery-auto-saved = Niet-opgeslagen werk is automatisch bewaard
workspace-recovery-saved-from = ‘{ $name }’ van { $time }
workspace-recovery-discard = Verwerpen
workspace-recovery-recover = Herstellen
workspace-recovery-export-report = Rapport exporteren
workspace-recovery-export-dialog = Crashrapport exporteren

## Recent projects

workspace-recent-read-failed = Kan recente projecten niet lezen
workspace-recent-empty = Geen recente projecten
workspace-recent-clear = Recente projecten wissen
workspace-recent-clear-failed = Kan recente projecten niet wissen
workspace-recent-missing-title = Project niet gevonden
workspace-recent-missing-message = ‘{ $name }’ bestaat niet meer. Verwijderen uit Recent openen?
workspace-recent-remove-failed = Kan het recente project niet verwijderen

## Unsaved changes

workspace-unsaved-title = Niet-opgeslagen wijzigingen
workspace-unsaved-message = Wijzigingen in ‘{ $name }’ opslaan voordat het wordt gesloten? Niet-opgeslagen wijzigingen gaan verloren.
workspace-unsaved-discard = Niet opslaan

## Export panel

workspace-export-title = Project exporteren
workspace-export-choose-directory = Kies eerst een exportmap.
workspace-export-failed = Export mislukt
workspace-export-file-name = Bestandsnaam
workspace-export-location = Exportlocatie
workspace-export-select-directory = Map kiezen...
workspace-export-format = Indeling
workspace-export-sample-rate = Samplefrequentie
workspace-export-bit-depth = Bitdiepte / Bitrate
workspace-export-tail = Staartafhandeling
workspace-export-tail-cut = Rest afknippen
workspace-export-tail-leave = Rest laten staan
workspace-export-tail-wrap = Rest naar begin verplaatsen
workspace-export-range = Bereik
workspace-export-range-help = Een export van het lusgebied begint midden in het nummer: noten die eerder begonnen, blijven stil.
workspace-export-range-help-midi = Een export van het lusgebied begint bij het lusbegin. Noten die over de grenzen reiken, worden daar afgekapt.
workspace-export-midi-help = Slaat de noten, het pedaal, pitchbend, CC en tempo van de MIDI-tracks op. Audiotracks worden weggelaten.
workspace-export-open-folder = Map openen na export
workspace-export-rendering = Renderen: { $percent }%
workspace-export-cancel = Export annuleren
workspace-export-start = Audio exporteren

## Files

workspace-file-type-project = Digidaw-project (.dgdaw)
workspace-file-type-karbeat-project = Karbeat-project (.karbeat)
workspace-file-type-channel-template = Kanaalsjabloon (.effch)
workspace-file-type-audio = { $format }-audio (.{ $extension })
workspace-file-export = Exporteren
workspace-file-open-project = Project openen
workspace-file-save-project = Project opslaan
workspace-file-save-template = Kanaalsjabloon opslaan
workspace-file-open-template = Kanaalsjabloon laden
workspace-saving-project = Project opslaan...
workspace-loading-project = Project laden...
workspace-creating-project = Project aanmaken...
workspace-untitled = Naamloos
workspace-sample-folder-dialog = Samplemap toevoegen
workspace-mixer-telemetry-unavailable = Mixertelemetrie niet beschikbaar
workspace-master-scope-unavailable = Scope voor masteruitgang niet beschikbaar
workspace-master-scope-waveform = Golfvorm van de masteruitgang. Klik om het spectrum te tonen.
workspace-master-scope-spectrum = Spectrum van de masteruitgang. Klik om de golfvorm te tonen.
workspace-loudness-unavailable = Luidheidsmeter niet beschikbaar
workspace-loudness-tooltip = Luidheid en piek van de uiteindelijke mix. M: de laatste 400 ms, S: de laatste 3 seconden, I: sinds de laatste reset. Klik om I en de piek te resetten.
workspace-loudness-peak = Piek

## Control panel

workspace-view-tracks = Tracks
workspace-view-piano-roll = Pianorol
workspace-view-mixer = Mixer
workspace-view-source = Bronnen
workspace-transport-play = Afspelen
workspace-transport-pause = Pauzeren
workspace-transport-stop = Stoppen
workspace-transport-loop = Lus
workspace-snap-to-grid = Uitlijnen op raster
workspace-follow-playhead = Afspeelkop volgen
workspace-metronome = Metronoom
workspace-count-in = { $bars ->
    [0] Aftellen voor opname: uit
    [one] Aftellen voor opname: { $bars } maat
   *[other] Aftellen voor opname: { $bars } maten
}
workspace-punch = Punch-in/out: alleen binnen het punchgebied opnemen
workspace-midi-keyboard = MIDI-toetsenbord
workspace-tool-pan-select = Hand/selectie
workspace-tool-slice = Snijden
workspace-tool-cut = Knippen
workspace-tool-draw = Tekenen
workspace-tool-move = Verplaatsen
workspace-tool-delete = Verwijderen
workspace-tool-range-select = Bereik selecteren
workspace-tool-select = Selecteren
workspace-tool-resize = Formaat wijzigen
workspace-tool-time-rift = Tijdkloof
workspace-readout-signature = MAATS
workspace-readout-bar = MAAT
workspace-readout-beat = TEL
workspace-readout-time = TIJD
workspace-readout-count-in = AFTELLEN
workspace-dock-switch-view = Weergave wisselen
workspace-dock-pick-tool = Gereedschap kiezen
workspace-dock-more = Meer bediening

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Tempo-automatisering bepaalt het tempo. Wijzigingen stellen het projecttempo in, dat speelt zolang de automatisering uit staat.
