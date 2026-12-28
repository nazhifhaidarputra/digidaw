## Export ranges

workspace-export-range-whole-song = Hele nummer
workspace-export-range-loop = Loopgebied

## Crash recovery

workspace-recovery-unclean-title = { -app-name } is niet goed afgesloten
workspace-recovery-forced-title = { -app-name } is geforceerd afgesloten
workspace-recovery-reports-title = Crashrapporten
workspace-recovery-reports-help = Crashrapporten blijven op deze computer. Wil je een fout melden, exporteer er dan een en stuur het mee.
workspace-recovery-nothing = Er valt niets meer te herstellen.
workspace-recovery-delete-reports = Rapporten verwijderen
workspace-recovery-auto-saved = Je niet-opgeslagen werk is er nog
workspace-recovery-saved-from = ‘{ $name }’, { $time }
workspace-recovery-discard = Niet herstellen
workspace-recovery-recover = Herstellen
workspace-recovery-export-report = Rapport exporteren
workspace-recovery-export-dialog = Crashrapport exporteren

## Recent projects

workspace-recent-read-failed = Kan recente projecten niet lezen
workspace-recent-empty = Geen recente projecten
workspace-recent-clear = Lijst wissen
workspace-recent-clear-failed = Kan de lijst niet wissen
workspace-recent-missing-title = Project niet gevonden
workspace-recent-missing-message = ‘{ $name }’ bestaat niet meer. Wil je het uit de recente projecten halen?
workspace-recent-remove-failed = Kan het project niet uit de lijst halen

## Unsaved changes

workspace-unsaved-title = Niet-opgeslagen wijzigingen
workspace-unsaved-message = Wil je de wijzigingen in ‘{ $name }’ opslaan voordat je het sluit? Anders ben je ze kwijt.
workspace-unsaved-discard = Niet opslaan

## Export panel

workspace-export-title = Project exporteren
workspace-export-choose-directory = Kies eerst een map om naar te exporteren.
workspace-export-failed = Exporteren is niet gelukt
workspace-export-file-name = Bestandsnaam
workspace-export-location = Exportlocatie
workspace-export-select-directory = Map kiezen...
workspace-export-format = Indeling
workspace-export-sample-rate = Samplefrequentie
workspace-export-bit-depth = Bitdiepte / Bitrate
workspace-export-tail = Geluid na het einde
workspace-export-tail-cut = Afkappen
workspace-export-tail-leave = Laten uitklinken
workspace-export-tail-wrap = Aan het begin plaatsen
workspace-export-range = Bereik
workspace-export-range-help = De export begint midden in het nummer. Noten die vóór de loop zijn begonnen, hoor je daarom niet.
workspace-export-range-help-midi = De export begint waar de loop begint. Noten die buiten de loop vallen, worden op de grens afgekapt.
workspace-export-midi-help = Slaat de noten, het pedaal, pitchbend, CC en het tempo van de MIDI-tracks op, maar geen audiotracks.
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
workspace-mixer-telemetry-unavailable = De mixerniveaus zijn niet beschikbaar
workspace-master-scope-unavailable = De weergave van de masteruitgang is niet beschikbaar
workspace-master-scope-waveform = Golfvorm van de masteruitgang. Klik voor het spectrum.
workspace-master-scope-spectrum = Spectrum van de masteruitgang. Klik voor de golfvorm.
workspace-loudness-unavailable = Loudnessmeter niet beschikbaar
workspace-loudness-tooltip = Loudness en piek van de eindmix. M: de laatste 400 ms, S: de laatste 3 seconden, I: sinds de laatste reset. Klik om I en de piek te resetten.
workspace-loudness-peak = Piek

## Control panel

workspace-view-tracks = Tracks
workspace-view-piano-roll = Pianorol
workspace-view-mixer = Mixer
workspace-view-source = Bronnen
workspace-transport-play = Afspelen
workspace-transport-pause = Pauzeren
workspace-transport-stop = Stoppen
workspace-transport-loop = Loop
workspace-snap-to-grid = Uitlijnen op raster
workspace-follow-playhead = Afspeelkop volgen
workspace-metronome = Metronoom
workspace-count-in = { $bars ->
    [0] Aftellen voor opname: uit
    [one] Aftellen voor opname: { $bars } maat
   *[other] Aftellen voor opname: { $bars } maten
}
workspace-punch = Punch-in/out: neemt alleen op binnen het punchgebied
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
workspace-tool-time-rift = Time Rift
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
workspace-tempo-automated-hint = Het tempo volgt nu de automatisering. Hier wijzig je het projecttempo, dat geldt als de automatisering uitstaat.
