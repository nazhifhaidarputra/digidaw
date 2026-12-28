## Export ranges

workspace-export-range-whole-song = Ganzer Song
workspace-export-range-loop = Loop-Bereich

## Crash recovery

workspace-recovery-unclean-title = { -app-name } wurde nicht richtig beendet
workspace-recovery-forced-title = { -app-name } wurde zum Beenden gezwungen
workspace-recovery-reports-title = Absturzberichte
workspace-recovery-reports-help = Absturzberichte bleiben auf diesem Computer. Wenn du einen Fehler meldest, exportiere einen und schick ihn mit.
workspace-recovery-nothing = Mehr gibt es nicht wiederherzustellen.
workspace-recovery-delete-reports = Berichte löschen
workspace-recovery-auto-saved = Deine ungespeicherte Arbeit ist noch da
workspace-recovery-saved-from = „{ $name }“, { $time }
workspace-recovery-discard = Verwerfen
workspace-recovery-recover = Wiederherstellen
workspace-recovery-export-report = Bericht exportieren
workspace-recovery-export-dialog = Absturzbericht exportieren

## Recent projects

workspace-recent-read-failed = Zuletzt verwendete Projekte konnten nicht gelesen werden
workspace-recent-empty = Noch keine Projekte geöffnet
workspace-recent-clear = Liste leeren
workspace-recent-clear-failed = Die Liste konnte nicht geleert werden
workspace-recent-missing-title = Projekt nicht gefunden
workspace-recent-missing-message = „{ $name }“ gibt es nicht mehr. Aus „Zuletzt geöffnet“ entfernen?
workspace-recent-remove-failed = Projekt konnte nicht aus der Liste entfernt werden

## Unsaved changes

workspace-unsaved-title = Ungespeicherte Änderungen
workspace-unsaved-message = Möchtest du die Änderungen an „{ $name }“ vor dem Schließen speichern? Sonst gehen sie verloren.
workspace-unsaved-discard = Nicht speichern

## Export panel

workspace-export-title = Projekt exportieren
workspace-export-choose-directory = Wähle zuerst einen Ordner für den Export.
workspace-export-failed = Export fehlgeschlagen
workspace-export-file-name = Dateiname
workspace-export-location = Exportort
workspace-export-select-directory = Ordner wählen...
workspace-export-format = Format
workspace-export-sample-rate = Abtastrate
workspace-export-bit-depth = Bittiefe / Bitrate
workspace-export-tail = Ausklang am Ende
workspace-export-tail-cut = Abschneiden
workspace-export-tail-leave = Ausklingen lassen
workspace-export-tail-wrap = An den Anfang legen
workspace-export-range = Bereich
workspace-export-range-help = Der Export beginnt mitten im Song. Noten, die vor dem Loop-Bereich angefangen haben, sind nicht zu hören.
workspace-export-range-help-midi = Der Export beginnt am Loop-Start. Noten, die über den Loop hinausgehen, werden dort abgeschnitten.
workspace-export-midi-help = Speichert Noten, Pedal, Pitchbend, CC und Tempo deiner MIDI-Spuren. Audiospuren sind nicht dabei.
workspace-export-open-folder = Ordner nach dem Export öffnen
workspace-export-rendering = Wird gerendert: { $percent } %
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
workspace-mixer-telemetry-unavailable = Mixer-Pegel nicht verfügbar
workspace-master-scope-unavailable = Anzeige der Master-Ausgabe nicht verfügbar
workspace-master-scope-waveform = Wellenform der Master-Ausgabe. Klicken für das Spektrum.
workspace-master-scope-spectrum = Spektrum der Master-Ausgabe. Klicken für die Wellenform.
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
workspace-punch = Punch-in/out: nimmt nur im Punch-Bereich auf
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
workspace-tool-time-rift = Time Rift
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
workspace-tempo-automated-hint = Das Tempo folgt gerade der Automation. Hier änderst du das Projekttempo, das gilt, wenn die Automation aus ist.
