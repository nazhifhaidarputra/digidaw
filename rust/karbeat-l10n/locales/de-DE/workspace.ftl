## Export ranges

workspace-export-range-whole-song = Ganzer Song
workspace-export-range-loop = Loop-Bereich

## Crash recovery

workspace-recovery-unclean-title = { -app-name } wurde nicht richtig beendet
workspace-recovery-forced-title = { -app-name } wurde zwangsweise beendet
workspace-recovery-reports-title = Absturzberichte
workspace-recovery-reports-help = Absturzberichte bleiben auf diesem Computer. Exportiere einen, um ihn beim Melden eines Fehlers zu teilen.
workspace-recovery-nothing = Es gibt nichts mehr wiederherzustellen.
workspace-recovery-delete-reports = Berichte löschen
workspace-recovery-auto-saved = Ungespeicherte Arbeit wurde automatisch gesichert
workspace-recovery-saved-from = „{ $name }“ vom { $time }
workspace-recovery-discard = Verwerfen
workspace-recovery-recover = Wiederherstellen
workspace-recovery-export-report = Bericht exportieren
workspace-recovery-export-dialog = Absturzbericht exportieren

## Recent projects

workspace-recent-read-failed = Zuletzt verwendete Projekte konnten nicht gelesen werden
workspace-recent-empty = Keine zuletzt verwendeten Projekte
workspace-recent-clear = Liste leeren
workspace-recent-clear-failed = Zuletzt verwendete Projekte konnten nicht geleert werden
workspace-recent-missing-title = Projekt nicht gefunden
workspace-recent-missing-message = „{ $name }“ existiert nicht mehr. Aus „Zuletzt geöffnet“ entfernen?
workspace-recent-remove-failed = Projekt konnte nicht aus der Liste entfernt werden

## Unsaved changes

workspace-unsaved-title = Ungespeicherte Änderungen
workspace-unsaved-message = Änderungen an „{ $name }“ vor dem Schließen speichern? Ungespeicherte Änderungen gehen verloren.
workspace-unsaved-discard = Nicht speichern

## Export panel

workspace-export-title = Projekt exportieren
workspace-export-choose-directory = Bitte wähle zuerst einen Exportordner.
workspace-export-failed = Export fehlgeschlagen
workspace-export-file-name = Dateiname
workspace-export-location = Exportort
workspace-export-select-directory = Ordner wählen...
workspace-export-format = Format
workspace-export-sample-rate = Abtastrate
workspace-export-bit-depth = Bittiefe / Bitrate
workspace-export-tail = Umgang mit dem Ende
workspace-export-tail-cut = Rest abschneiden
workspace-export-tail-leave = Rest behalten
workspace-export-tail-wrap = Rest an den Anfang legen
workspace-export-range = Bereich
workspace-export-range-help = Ein Export des Loop-Bereichs beginnt mitten im Song: Noten, die vorher begonnen haben, bleiben stumm.
workspace-export-range-help-midi = Ein Export des Loop-Bereichs beginnt am Loop-Start. Noten, die über seine Grenzen reichen, werden dort abgeschnitten.
workspace-export-midi-help = Speichert Noten, Pedal, Pitchbend, CC und Tempo der MIDI-Spuren. Audiospuren werden ausgelassen.
workspace-export-open-folder = Ordner nach dem Export öffnen
workspace-export-rendering = Rendern: { $percent } %
workspace-export-cancel = Export abbrechen
workspace-export-start = Audio exportieren

## Files

workspace-file-type-project = Digidaw-Projekt (.dgdaw)
workspace-file-type-karbeat-project = Karbeat-Projekt (.karbeat)
workspace-file-type-channel-template = Kanalvorlage (.effch)
workspace-file-type-audio = { $format }-Audio (.{ $extension })
workspace-file-export = Exportieren
workspace-file-open-project = Projekt öffnen
workspace-file-save-project = Projekt speichern
workspace-file-save-template = Kanalvorlage speichern
workspace-file-open-template = Kanalvorlage laden
workspace-saving-project = Projekt wird gespeichert...
workspace-loading-project = Projekt wird geladen...
workspace-creating-project = Projekt wird erstellt...
workspace-untitled = Unbenannt
workspace-sample-folder-dialog = Sample-Ordner hinzufügen
workspace-mixer-telemetry-unavailable = Mixer-Messdaten nicht verfügbar
workspace-master-scope-unavailable = Master-Ausgangs-Scope nicht verfügbar
workspace-master-scope-waveform = Master-Ausgangs-Wellenform. Klicken, um das Spektrum anzuzeigen.
workspace-master-scope-spectrum = Master-Ausgangs-Spektrum. Klicken, um die Wellenform anzuzeigen.
workspace-loudness-unavailable = Lautheitsanzeige nicht verfügbar
workspace-loudness-tooltip = Lautheit und Spitzenpegel des finalen Mixes. M: die letzten 400 ms, S: die letzten 3 Sekunden, I: seit dem letzten Zurücksetzen. Klicken, um I und den Spitzenpegel zurückzusetzen.
workspace-loudness-peak = Peak

## Control panel

workspace-view-tracks = Spuren
workspace-view-piano-roll = Piano Roll
workspace-view-mixer = Mixer
workspace-view-source = Quellen
workspace-transport-play = Wiedergabe
workspace-transport-pause = Pause
workspace-transport-stop = Stopp
workspace-transport-loop = Loop
workspace-snap-to-grid = Am Raster ausrichten
workspace-follow-playhead = Abspielposition folgen
workspace-metronome = Metronom
workspace-count-in = { $bars ->
    [0] Einzähler vor der Aufnahme: aus
    [one] Einzähler vor der Aufnahme: { $bars } Takt
   *[other] Einzähler vor der Aufnahme: { $bars } Takte
}
workspace-punch = Punch-in/out: nur im Punch-Bereich aufnehmen
workspace-midi-keyboard = MIDI-Tastatur
workspace-tool-pan-select = Hand/Auswahl
workspace-tool-slice = Schneiden
workspace-tool-cut = Ausschneiden
workspace-tool-draw = Zeichnen
workspace-tool-move = Verschieben
workspace-tool-delete = Löschen
workspace-tool-range-select = Bereichsauswahl
workspace-tool-select = Auswahl
workspace-tool-resize = Größe ändern
workspace-tool-time-rift = Zeitriss
workspace-readout-signature = TAKTART
workspace-readout-bar = TAKT
workspace-readout-beat = SCHLAG
workspace-readout-time = ZEIT
workspace-readout-count-in = EINZÄHLER
workspace-dock-switch-view = Ansicht wechseln
workspace-dock-pick-tool = Werkzeug wählen
workspace-dock-more = Weitere Bedienelemente

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Die Tempo-Automation steuert das Tempo. Änderungen setzen das Projekt-Tempo, das gilt, solange die Automation aus ist.
