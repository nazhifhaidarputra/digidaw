## Startup

app-settings-reset-title = Einstellungen zurückgesetzt
app-settings-reset-message = Die Einstellungen in { $file } waren nicht lesbar ({ $reason }), deshalb gelten jetzt die Standardwerte. Die alte Datei liegt noch als { $backup } vor.

## Crash recovery

app-crash-recovery-unavailable = Wiederherstellung nach Abstürzen ist nicht verfügbar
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
app-timeline-rift-failed = Time Rift konnte nicht geöffnet werden
app-timeline-cue-add-failed = Marker konnte nicht hinzugefügt werden
app-timeline-cue-remove-failed = Marker konnte nicht entfernt werden
app-timeline-cue-edit-failed = Marker konnte nicht bearbeitet werden
app-timeline-bounce-failed = Loop-Bereich konnte nicht gebounct werden
app-timeline-bounced-title = In eine neue Quelle gebounct
app-timeline-bounced-message = Den gebouncten Loop-Bereich findest du jetzt in der Quellenliste.

## Background work

app-job-cancelled = Hintergrundaufgabe { $id } wurde abgebrochen.
app-job-failed = Bei einer Hintergrundaufgabe ist etwas schiefgegangen
app-blocking-timeout-title = Das dauert länger als gedacht
app-blocking-timeout-message = „{ $task }“ ist nach { $seconds } s noch nicht fertig und läuft im Hintergrund weiter. Du kannst solange weiterarbeiten.
app-blocking-cancelled = „{ $task }“ wurde vor dem Start abgebrochen.
app-blocking-failed = Da ist etwas schiefgegangen

## Recording

app-recording-arm-failed = Spur konnte nicht für die Aufnahme scharf geschaltet werden
app-recording-input-on-title = Audioeingang eingeschaltet
app-recording-input-on-message = Der Audioeingang war aus, also haben wir ihn eingeschaltet. Das Eingabegerät kannst du in den Einstellungen ändern.
app-recording-nothing-title = Keine Spur zum Aufnehmen
app-recording-nothing-message = Wähle zuerst eine Audio- oder MIDI-Spur aus.
app-recording-past-punch-message = Die Wiedergabe hat erst hinter dem Punch-out begonnen. Setze den Abspielkopf davor oder schalte Punch-in/out aus.
app-punch-no-region-title = Noch kein Punch-Bereich
app-punch-no-region-message = Lege Punch-in und Punch-out mit einem Rechtsklick auf das Zeitlineal fest.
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
app-project-undo-failed = Das ließ sich nicht rückgängig machen
app-project-redo-failed = Das ließ sich nicht wiederholen
app-project-refresh-failed = { $action }: Projektansicht konnte nicht aktualisiert werden
app-project-instrument-rename-failed = Instrument konnte nicht umbenannt werden
app-project-trim-failed = Audio konnte nicht getrimmt werden
app-project-envelope-edit-failed = Wellenform-Hüllkurve konnte nicht bearbeitet werden
app-project-saved-title = Projekt gespeichert
app-project-saved-message = Projekt unter { $path } gespeichert

## Automation targets

app-automation-missing-effect = Effekt nicht gefunden
app-automation-missing-instrument = Instrument nicht gefunden
app-automation-track = Spur
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Sonstige

## Tracks

app-tracks-input-change-failed = Eingang der Spur konnte nicht geändert werden
app-tracks-samples-audio-only = Audio-Samples lassen sich nur auf Audiospuren ablegen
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
app-mixer-template-skipped = Diese Plugins sind nicht verfügbar und wurden ausgelassen: { $plugins }
app-track-clone-failed = Spur konnte nicht dupliziert werden
app-track-cloned = Spur dupliziert
app-track-clone-skipped = Diese Plugins sind nicht verfügbar und wurden ausgelassen: { $plugins }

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
app-update-ready = Neu starten und aktualisieren
app-update-notification-title = Update verfügbar
app-update-notification-message = { -app-name } { $version } ist da. Klicke oben auf „Neues Update“, um es zu installieren.
app-update-dialog-title = Auf { $version } aktualisieren?
app-update-dialog-message = { -app-name } { $version } ist da, du nutzt gerade { $current }. Das Update wird heruntergeladen und installiert, danach startet { -app-name } neu.
app-update-dialog-install = Herunterladen und installieren
app-update-dialog-later = Später
app-update-dialog-release-page = Release-Seite
app-update-dialog-installing = Das Update wird installiert. Eventuell fragt dein System nach dem Passwort.
app-update-dialog-ready = { -app-name } { $version } ist bereit. Nach einem Neustart ist das Update fertig.
app-update-dialog-restart = Jetzt neu starten
app-update-dialog-failed = Das Update hat nicht geklappt: { $reason }
app-update-dialog-unsupported = Dieses { -app-name } wurde als „{ $package }“ installiert und kann sich nicht selbst aktualisieren. Aktualisiere es auf dem Weg, auf dem du es installiert hast, oder lade { $version } von der Release-Seite herunter.
app-update-error-status = Der Update-Server hat mit Status { $status } geantwortet.
app-update-error-response = Die Antwort des Update-Servers war nicht lesbar.
app-update-error-no-package = Zu diesem Release gibt es kein „{ $package }“-Paket.
app-update-error-no-checksum = Zu diesem Release gibt es keine Prüfsumme für { $file }.
app-update-error-checksum = Die Prüfsumme stimmt nicht, die heruntergeladene Datei ist also beschädigt.
app-update-error-download-size = Der Download ist vorzeitig abgebrochen.
app-update-error-install = Das Installationsprogramm endete mit Code { $code }.
app-update-error-cancelled = Der Download wurde abgebrochen.
app-update-error-not-ready = Das Update ist noch nicht installiert.
app-update-error-restart = Die neue Version konnte nicht gestartet werden: { $reason }
app-tracks-group-edit-failed = Die Spurgruppe konnte nicht geändert werden
app-tracks-clone-other-lanes-title = Clips passen nur auf ihre eigenen Spuren
app-tracks-clone-other-lanes = Diese Clips stammen aus mehreren Spuren und lassen sich nur auf denselben Spuren einfügen. Klicke eine davon an und füge sie noch einmal ein.
