## Startup

app-settings-reset-title = Einstellungen zurückgesetzt
app-settings-reset-message = Die Einstellungen in { $file } konnten nicht gelesen werden ({ $reason }). Es werden die Standardwerte verwendet; die alte Datei wurde als { $backup } aufbewahrt.

## Crash recovery

app-crash-recovery-unavailable = Die Absturzwiederherstellung ist nicht verfügbar
app-crash-discard-failed = Das wiederhergestellte Projekt konnte nicht verworfen werden
app-crash-report-export-failed = Der Bericht konnte nicht exportiert werden
app-crash-report-saved = Bericht gespeichert
app-crash-report-exported = Absturzbericht nach { $path } exportiert
app-crash-report-exported-with-log = Absturzbericht nach { $path } exportiert, das Protokoll nach { $log }
app-crash-reports-delete-failed = Absturzberichte konnten nicht gelöscht werden

## Timeline

app-timeline-loop-set-failed = Loop-Bereich konnte nicht festgelegt werden
app-timeline-loop-clear-failed = Loop-Bereich konnte nicht entfernt werden
app-timeline-punch-set-failed = Punch-Bereich konnte nicht festgelegt werden
app-timeline-punch-clear-failed = Punch-Bereich konnte nicht entfernt werden
app-timeline-rift-failed = Zeitriss konnte nicht geöffnet werden
app-timeline-cue-add-failed = Marker konnte nicht hinzugefügt werden
app-timeline-cue-remove-failed = Marker konnte nicht entfernt werden
app-timeline-cue-edit-failed = Marker konnte nicht bearbeitet werden
app-timeline-bounce-failed = Loop-Bereich konnte nicht gebounct werden
app-timeline-bounced-title = In eine neue Quelle gebounct
app-timeline-bounced-message = Der Loop-Bereich ist jetzt in der Quellenliste.

## Background work

app-job-cancelled = Hintergrundaufgabe { $id } wurde abgebrochen.
app-job-failed = Hintergrundaufgabe fehlgeschlagen
app-blocking-timeout-title = Zeitüberschreitung
app-blocking-timeout-message = „{ $task }“ wurde nicht innerhalb von { $seconds } s fertig und freigegeben; die Aufgabe läuft im Hintergrund weiter.
app-blocking-cancelled = „{ $task }“ wurde vor dem Start abgebrochen.
app-blocking-failed = Vorgang fehlgeschlagen

## Recording

app-recording-arm-failed = Spur konnte nicht scharf geschaltet werden
app-recording-input-on-title = Audioeingang eingeschaltet
app-recording-input-on-message = Der Audioeingang war aus und wurde eingeschaltet. Das Eingabegerät kannst du in den Einstellungen ändern.
app-recording-nothing-title = Nichts aufzunehmen
app-recording-nothing-message = Wähle eine Audio- oder MIDI-Spur für die Aufnahme.
app-recording-past-punch-message = Die Wiedergabe begann nach dem Punch-out. Verschiebe den Abspielkopf davor oder schalte Punch-in/out aus.
app-punch-no-region-title = Kein Punch-Bereich
app-punch-no-region-message = Klicke mit der rechten Maustaste auf das Zeitlineal, um Punch-in und Punch-out für die Aufnahme zu setzen.
app-recording-save-failed = Aufnahme konnte nicht gespeichert werden
app-recordings-save-failed = Aufnahmen konnten nicht gespeichert werden

## Project

app-project-recover-failed = Projekt konnte nicht wiederhergestellt werden
app-project-audio-load-failed = Audio konnte nicht geladen werden
app-project-source-delete-failed = Audioquelle konnte nicht gelöscht werden
app-project-source-replace-failed = Audioquelle konnte nicht ersetzt werden
app-project-pattern-delete-failed = Pattern konnte nicht gelöscht werden
app-project-midi-import-failed = MIDI-Datei konnte nicht importiert werden
app-project-info-update-failed = Projektinformationen konnten nicht aktualisiert werden
app-project-undo-failed = Rückgängig machen nicht möglich
app-project-redo-failed = Wiederholen nicht möglich
app-project-refresh-failed = { $action }: Projekt konnte nicht aktualisiert werden
app-project-instrument-rename-failed = Instrument konnte nicht umbenannt werden
app-project-trim-failed = Audio konnte nicht getrimmt werden
app-project-envelope-edit-failed = Wellenform-Hüllkurve konnte nicht bearbeitet werden
app-project-saved-title = Projekt gespeichert
app-project-saved-message = Projekt unter { $path } gespeichert

## Automation targets

app-automation-missing-effect = Fehlender Effekt
app-automation-missing-instrument = Fehlendes Instrument
app-automation-track = Spur
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Sonstige

## Tracks

app-tracks-input-change-failed = Eingang der Spur konnte nicht geändert werden
app-tracks-samples-audio-only = Audio-Samples können nur auf Audiospuren abgelegt werden
app-tracks-move-type-mismatch = { $source ->
    [audio] Audio
    [midi] MIDI
   *[automation] Automations
}-{ $count ->
    [one] Clip kann
   *[other] Clips können
} nicht auf eine { $target ->
    [audio] Audiospur
    [midi] MIDI-Spur
   *[automation] Automationsspur
} verschoben werden

## Mixer channel templates

app-mixer-template-save-failed = Kanalvorlage konnte nicht gespeichert werden
app-mixer-template-saved = Kanalvorlage unter { $path } gespeichert
app-mixer-template-load-failed = Kanalvorlage konnte nicht geladen werden
app-mixer-template-loaded = Kanalvorlage geladen
app-mixer-template-skipped = Nicht verfügbare Plugins übersprungen: { $plugins }
app-track-clone-failed = Spur konnte nicht geklont werden
app-track-cloned = Spur geklont
app-track-clone-skipped = Nicht verfügbare Plugins übersprungen: { $plugins }

## Menu bar

app-menu-project = Projekt
app-menu-new-project = Neues Projekt
app-menu-open-project = Projekt öffnen
app-menu-open-recent = Zuletzt geöffnet
app-menu-save-project = Projekt speichern
app-menu-save-as = Speichern unter...
app-menu-import = Importieren…
app-menu-import-audio = Audio importieren
app-menu-import-midi = MIDI importieren
app-menu-export-project = Projekt exportieren
app-menu-settings = Einstellungen
app-menu-quit = { -app-name } beenden
app-menu-edit = Bearbeiten
app-menu-undo = Rückgängig
app-menu-redo = Wiederholen
app-menu-view = Ansicht
app-menu-zoom-in = Vergrößern
app-menu-zoom-out = Verkleinern

## Updates

app-update-available = Neues Update { $version }
app-update-downloading = Update wird heruntergeladen … { $percent } %
app-update-installing = Update wird installiert …
app-update-ready = Zum Aktualisieren neu starten
app-update-notification-title = Update verfügbar
app-update-notification-message = { -app-name } { $version } ist verfügbar. Klicke oben auf „Neues Update“, um es zu installieren.
app-update-dialog-title = Auf { $version } aktualisieren?
app-update-dialog-message = { -app-name } { $version } ist verfügbar; diese Kopie hat Version { $current }. Das Update wird heruntergeladen und installiert, danach startet { -app-name } neu.
app-update-dialog-install = Herunterladen und installieren
app-update-dialog-later = Später
app-update-dialog-release-page = Release-Seite
app-update-dialog-installing = Das Update wird installiert. Dein System fragt eventuell nach deinem Passwort.
app-update-dialog-ready = { -app-name } { $version } ist bereit. Starte jetzt neu, um das Update abzuschließen.
app-update-dialog-restart = Jetzt neu starten
app-update-dialog-failed = Das Update ist fehlgeschlagen: { $reason }
app-update-dialog-unsupported = Diese Kopie von { -app-name } wurde als „{ $package }“ installiert und kann sich nicht selbst aktualisieren. Aktualisiere sie so, wie du sie installiert hast, oder lade { $version } von der Release-Seite herunter.
app-update-error-status = Der Update-Server antwortete mit Status { $status }.
app-update-error-response = Der Update-Server hat eine Antwort gesendet, die nicht gelesen werden konnte.
app-update-error-no-package = Das Release enthält kein „{ $package }“-Paket.
app-update-error-no-checksum = Das Release enthält keine Prüfsumme für { $file }.
app-update-error-checksum = Die heruntergeladene Datei ist beschädigt: Ihre Prüfsumme stimmt nicht.
app-update-error-download-size = Der Download endete, bevor die ganze Datei angekommen ist.
app-update-error-install = Das Installationsprogramm wurde mit Exit-Code { $code } beendet.
app-update-error-cancelled = Der Download wurde abgebrochen.
app-update-error-not-ready = Das Update ist noch nicht installiert.
app-update-error-restart = Die neue Version konnte nicht gestartet werden: { $reason }
app-tracks-group-edit-failed = Die Spurgruppe konnte nicht geändert werden
app-tracks-clone-other-lanes-title = Clips bleiben auf ihren eigenen Spuren
app-tracks-clone-other-lanes = Diese Clips wurden von mehreren Spuren kopiert und können nur auf dieselben Spuren eingefügt werden. Klicke auf eine davon und füge erneut ein.
