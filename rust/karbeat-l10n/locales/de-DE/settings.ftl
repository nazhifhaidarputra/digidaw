## Language

settings-language-title = Sprache
settings-language-field = App-Sprache
settings-language-system = Systemstandard ({ $language })
settings-language-help = Ändert Menüs, Dialoge und Meldungen. Die Parameternamen der Plugins bleiben, wie sie sind.
settings-language-change-title = Sprache ändern?
settings-language-change-warning = Du änderst gleich die Sprache der App. Merk dir am besten, wo dieses Menü steckt, damit du nicht „lost in translation“ bist. Möchtest du die Sprache wirklich ändern?
settings-language-change-confirm = Sprache ändern
settings-language-change-failed = Die Sprache konnte nicht geändert werden
settings-language-load-failed = Die Spracheinstellungen konnten nicht geladen werden

## Settings screen

settings-title = Einstellungen
settings-close = Einstellungen schließen
settings-page-placeholder = Diese Seite gibt es noch nicht.
settings-menu-general = Allgemein
settings-menu-general-description = Rückgängig-Verlauf, automatisches Speichern, Ordner und andere Grundeinstellungen.
settings-menu-host-devices = Host & Geräte
settings-menu-host-devices-description = Wähle Audio-Host, Wiedergabe- und Aufnahmegerät sowie MIDI-Controller.
settings-menu-project = Projekt
settings-menu-project-description = Bearbeite die Angaben, die mit dem Projekt gespeichert werden.
settings-menu-appearance = Darstellung
settings-menu-appearance-description = Ändere Farbschema, Farben, Hintergrund und Schrift.
settings-menu-audio = Audio
settings-menu-audio-description = Lege DSP-Abtastrate, Blockgröße und Metronomklang fest.
settings-menu-key-bindings = Tastenkürzel
settings-menu-key-bindings-description = Sieh dir die Tastenkürzel an und ändere sie.
settings-menu-plugins = Plugins
settings-menu-plugins-description = Finde Plugins von Drittanbietern und lege fest, welche Ordner durchsucht werden.
settings-menu-logs = Protokolle
settings-menu-logs-description = Sieh dir aktuelle Protokolle an und lege fest, was erfasst wird.
settings-menu-info = Info
settings-menu-info-description = Prüfe die Version, leere den Cache oder melde einen Fehler.

## General

settings-general-history-limit = Limit für Rückgängig-Schritte
settings-general-history-entries = { $count ->
    [one] { $count } Schritt
   *[other] { $count } Schritte
}
settings-general-history-help = Ein niedrigeres Limit spart Speicher. Wenn du es senkst, verschwinden die ältesten Schritte sofort. „Deaktiviert“ leert den ganzen Verlauf, auch den zum Wiederholen.
settings-general-auto-save = Automatisches Speichern
settings-general-auto-save-enable = Automatisches Speichern aktivieren
settings-general-auto-save-interval = Automatisch speichern alle
settings-general-auto-save-help = Sichert nicht gespeicherte Änderungen in einer eigenen Kopie, ohne deine Projektdatei zu überschreiben. Nach einem Absturz kannst du sie beim nächsten Start von { -app-name } wiederherstellen.
settings-general-interval-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}
settings-general-interval-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
settings-general-folders = Ordner
settings-general-project-folder = Standard-Projektordner
settings-general-project-folder-unset = Nicht festgelegt. Beim Öffnen und Speichern bestimmt das System den Startordner.
settings-general-project-folder-choose = Standard-Projektordner wählen
settings-general-export-folder = Standard-Exportordner
settings-general-export-folder-unset = Nicht festgelegt. Du wählst bei jedem Export einen Ordner.
settings-general-export-folder-choose = Standard-Exportordner wählen
settings-general-folder-missing = Diesen Ordner gibt es nicht mehr, deshalb wird er nicht verwendet.
settings-general-recent-projects = Zuletzt verwendete Projekte
settings-general-recent-projects-show = Zuletzt verwendete Projekte anzeigen
settings-general-recent-projects-help = Zeigt zuletzt geöffnete Projekte im Projektmenü unter „Zuletzt geöffnet“. Die Liste bleibt auch erhalten, wenn du sie ausblendest.
settings-general-load-failed = Einstellungen konnten nicht geladen werden
settings-general-history-apply-failed = Verlaufslimit konnte nicht angewendet werden
settings-general-history-update-failed = Verlaufslimit konnte nicht aktualisiert werden
settings-general-history-not-saved = Das neue Limit gilt, konnte aber nicht gespeichert werden
settings-general-auto-save-load-failed = Einstellungen für automatisches Speichern konnten nicht geladen werden
settings-general-auto-save-apply-failed = Einstellungen für automatisches Speichern konnten nicht angewendet werden
settings-general-auto-save-update-failed = Automatisches Speichern konnte nicht aktualisiert werden
settings-general-auto-save-not-saved = Automatisches Speichern ist geändert, die Einstellung konnte aber nicht gespeichert werden
settings-general-folder-choose-failed = Ordner konnte nicht gewählt werden
settings-general-folder-save-failed = Ordner konnte nicht gespeichert werden
settings-general-recent-projects-save-failed = Einstellung für zuletzt verwendete Projekte konnte nicht gespeichert werden

## Audio

settings-audio-description = Diese Einstellungen gelten für die Audioverarbeitung in der App. Der Gerätestream unten dient nur zur Information; andere Werte sind dort kein Problem.
settings-audio-sample-rate = DSP-Abtastrate
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP-Blockgröße
settings-audio-frames = { $count ->
    [one] { $count } Frame
   *[other] { $count } Frames
}
settings-audio-block-latency = Ein DSP-Block dauert etwa { $milliseconds } ms. Kleinere Blöcke verringern die Latenz, fordern aber die CPU stärker.
settings-audio-applying = Wird angewendet…
settings-audio-revert = Zurücksetzen
settings-audio-metronome = Metronomklang
settings-audio-metronome-default = Standard-Klick
settings-audio-metronome-choose = Klang wählen
settings-audio-metronome-use-default = Standard verwenden
settings-audio-metronome-help = Dein Klang ist auf der Eins eine Oktave höher zu hören, auf den übrigen Schlägen unverändert. Jeder Schlag beendet den vorherigen.
settings-audio-device-stream = Gerätestream (nur Anzeige)
settings-audio-device-stream-starting = Gerätestream wird gestartet…
settings-audio-device-output = Ausgabe: { $device }
settings-audio-device-sample-rate = Abtastrate des Geräts: { $value } Hz
settings-audio-device-buffer = Callback-Puffer des Geräts: { $count } Frames
settings-audio-device-channels = Kanäle: { $count }
settings-audio-reset-title = DSP-Einstellungen zurückgesetzt
settings-audio-reset-message = Die gespeicherten DSP-Werte werden nicht unterstützt, deshalb gelten wieder die Standardwerte.
settings-audio-initialize-failed = DSP-Einstellungen konnten nicht initialisiert werden
settings-audio-apply-failed = DSP-Einstellungen konnten nicht angewendet werden
settings-audio-not-saved = Die DSP-Einstellungen gelten, konnten aber nicht gespeichert werden

## Host & Devices

settings-host-description = Wähle, worüber du hörst und womit Audiospuren aufnehmen.
settings-host-audio-host = Audio-Host
settings-host-system-default = Systemstandard
settings-host-output-device = Ausgabegerät
settings-host-system-default-output = Standardausgabe des Systems
settings-host-current-default = { $device } (aktueller Standard)
settings-host-audio-input = Audioeingang
settings-host-input-enable = Audioeingang aktivieren
settings-host-input-help = Damit kannst du auf Audiospuren aufnehmen und den Eingang mithören. Wird automatisch eingeschaltet, sobald du eine Spur scharf schaltest.
settings-host-input-device = Eingabegerät
settings-host-system-default-input = Standardeingang des Systems
settings-host-input-retry = Eingänge erneut suchen
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } Kanäle
settings-host-retry = Geräte erneut suchen
settings-host-fallback-active = { $reason } Die Wiedergabe läuft gerade über die Standardausgabe des Systems.
settings-host-active-stream = Aktiver Gerätestream
settings-host-active-stream-summary = { $rate } Hz · { $frames } Frames · { $channels } Kanäle
settings-host-output-load-failed = Ausgabeeinstellungen konnten nicht geladen werden
settings-host-input-load-failed = Eingangseinstellungen konnten nicht geladen werden
settings-host-discover-hosts-failed = Audio-Hosts konnten nicht gefunden werden
settings-host-saved-host-unavailable = Der gewählte Audio-Host ist nicht verfügbar.
settings-host-saved-output-unavailable = Das gewählte Ausgabegerät ist nicht verfügbar.
settings-host-output-fallback-title = Audioausgabe gewechselt
settings-host-output-fallback-message = { $reason } Stattdessen nutzen wir die Standardausgabe des Systems.
settings-host-output-replaced-title = Wiedergabe über ein anderes Gerät
settings-host-output-replaced-message = Die gewählte Ausgabe ist nicht verfügbar, deshalb läuft die Wiedergabe über { $device }.
settings-host-output-replaced-reason = Grund: { $reason }
settings-host-output-replaced-retry = Gewählte Ausgabe erneut versuchen
settings-host-output-replaced-retry-failed = Der Wechsel zur gewählten Ausgabe hat nicht geklappt
settings-host-input-enabled-not-saved = Der Audioeingang ist an, die Einstellung konnte aber nicht gespeichert werden
settings-host-input-fallback-title = Audioeingang gewechselt
settings-host-input-fallback-message = Das gewählte Eingabegerät ist nicht verfügbar, deshalb nutzen wir den Standardeingang des Systems.
settings-host-input-change-failed = Audioeingang konnte nicht geändert werden
settings-host-input-not-saved = Der Audioeingang ist geändert, konnte aber nicht gespeichert werden
settings-host-midi = MIDI-Controller
settings-host-midi-help = Mit eingeschalteten Controllern spielst du scharf geschaltete MIDI-Spuren und nimmst sie auf. Ist keine scharf, spielst du die ausgewählte Spur.
settings-host-midi-none = Kein MIDI-Controller gefunden. Schließ einen an, dann erscheint er hier.
settings-host-midi-unavailable = Verbindung nicht möglich. Vielleicht nutzt ihn gerade eine andere App.
settings-host-midi-load-failed = MIDI-Controller-Einstellungen konnten nicht geladen werden
settings-host-midi-change-failed = MIDI-Controller konnte nicht geändert werden
settings-host-midi-not-saved = Der MIDI-Controller ist geändert, konnte aber nicht gespeichert werden
settings-host-discover-outputs-failed = Ausgabegeräte konnten nicht gefunden werden
settings-host-output-change-failed = Audioausgabe konnte nicht geändert werden
settings-host-output-not-saved = Die Audioausgabe ist geändert, konnte aber nicht gespeichert werden

## Project

settings-project-image-open-failed = Das Bild konnte nicht geöffnet werden
settings-project-cover-save-failed = Das Cover konnte nicht gespeichert werden
settings-project-updated = Projektinformationen aktualisiert
settings-project-title = Titel
settings-project-title-required = Bitte gib einen Titel ein
settings-project-author = Autor
settings-project-author-help = Trenne mehrere Namen mit ;
settings-project-genre = Genre
settings-project-version = Projektversion
settings-project-description = Beschreibung
settings-project-created-at = Erstellt am
settings-project-saving = Wird gespeichert…
settings-project-save = Projektinfos speichern
settings-project-cover = Cover
settings-project-cover-help = Quadratisches Bild für exportierte Audiodateien
settings-project-cover-choose = Bild wählen…
settings-project-cover-replace = Ersetzen…
settings-project-changed-banner = Das Projekt hat sich geändert, während du hier noch ungespeicherte Änderungen hattest.
settings-project-keep-edits = Meine Änderungen behalten
settings-project-reload = Projekt neu laden

## Appearance

settings-appearance-color-theme = Farbschema
settings-appearance-load-theme = JSON-Farbschema laden
settings-appearance-color-theme-help = Jedes Farbschema bringt eigene Farben und Helligkeit mit. Mit „Standard“ gelten Designmodus und Akzentfarbe.
settings-appearance-theme-mode = Designmodus
settings-appearance-mode-system = System
settings-appearance-mode-light = Hell
settings-appearance-mode-dark = Dunkel
settings-appearance-accent = Akzentfarbe
settings-appearance-background = Hintergrund des Arbeitsbereichs
settings-appearance-background-default = Standardhintergrund
settings-appearance-background-choose = Bild wählen
settings-appearance-background-crop = Bildausschnitt
settings-appearance-background-crop-preview = Vorschau
settings-appearance-background-crop-help = Ziehe im Rahmen, um ihn zu verschieben, oder an einer Ecke, um seine Größe zu ändern. Die Vorschau hat dieselbe Form wie dein Fenster.
settings-appearance-background-crop-reset = Ganzes Bild anzeigen
settings-appearance-background-fit = Bildgröße
settings-appearance-background-opacity = Deckkraft des Hintergrunds: { $percent } %
settings-appearance-font = Schrift der App
settings-appearance-font-system = Systemschrift
settings-appearance-font-system-named = Systemschrift ({ $family })
settings-appearance-font-default = { $family } (Standard)
settings-appearance-font-file = Schriftdatei: { $file }
settings-appearance-font-search = Schriften suchen
settings-appearance-font-choose = TTF oder OTF wählen
settings-appearance-assets-help = { -app-name } lädt deine Dateien direkt von ihrem Speicherort. Wenn du eine verschiebst oder löschst, gilt wieder der Standard.
settings-appearance-theme = Farbschema
settings-appearance-theme-remove = Farbschema entfernen
settings-appearance-theme-remove-title = Farbschema entfernen?
settings-appearance-theme-remove-message = „{ $name }“ verschwindet aus dem Farbschema-Menü.{ $active ->
    [yes] {" "}Du nutzt es gerade, deshalb wechselt { -app-name } zurück zum Standard-Farbschema.
   *[no] {""}
}

    Die Datei { $file } bleibt erhalten. Mit „JSON-Farbschema laden“ kannst du sie jederzeit wieder hinzufügen.
settings-appearance-palette-purple = Lila
settings-appearance-palette-blue = Blau
settings-appearance-palette-teal = Petrol
settings-appearance-palette-orange = Orange
settings-appearance-palette-red = Rot
settings-appearance-palette-green = Grün
settings-appearance-palette-pink = Pink
settings-appearance-palette-cyan = Cyan
settings-appearance-palette-indigo = Indigo
settings-appearance-palette-amber = Bernstein
settings-appearance-palette-lime = Limette
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Graphit
settings-appearance-fit-cover = Ausfüllen
settings-appearance-fit-contain = Einpassen
settings-appearance-fit-fill = Strecken
settings-appearance-load-failed = Darstellungseinstellungen konnten nicht geladen werden
settings-appearance-background-unavailable-title = Hintergrundbild nicht gefunden
settings-appearance-background-unavailable-message = Dein Hintergrundbild ist nicht verfügbar, deshalb siehst du den Standardhintergrund.
settings-appearance-font-unavailable-title = Schrift nicht gefunden
settings-appearance-font-unavailable-default-message = Deine Schrift ist nicht verfügbar, deshalb siehst du die Standardschrift.
settings-appearance-theme-unavailable-title = Farbschema nicht nutzbar
settings-appearance-theme-unavailable-message = { $count ->
    [one] Eine Farbschema-Datei fehlt oder ist ungültig und wurde aus dem Farbschema-Menü entfernt.
   *[other] { $count } Farbschema-Dateien fehlen oder sind ungültig und wurden aus dem Farbschema-Menü entfernt.
}
settings-appearance-theme-apply-failed = Farbschema konnte nicht angewendet werden
settings-appearance-theme-choose-failed = Farbschema konnte nicht gewählt werden
settings-appearance-theme-load-failed = Farbschema konnte nicht geladen werden
settings-appearance-theme-remove-failed = Farbschema konnte nicht entfernt werden
settings-appearance-background-choose-failed = Hintergrundbild konnte nicht gewählt werden
settings-appearance-font-choose-failed = Schrift konnte nicht gewählt werden
settings-appearance-font-load-failed = Schrift konnte nicht geladen werden
settings-appearance-not-saved = Die Darstellung ist geändert, konnte aber nicht gespeichert werden

## Key bindings

settings-keys-search = Befehle suchen
settings-keys-reset-all = Alle zurücksetzen
settings-keys-no-match = Keine passenden Befehle gefunden.
settings-keys-capture-hint = { $hint } Mit Escape brichst du ab.
settings-keys-reset-all-title = Alle Tastenkürzel zurücksetzen?
settings-keys-reset-all-message = Alle Befehle bekommen wieder ihre Standard-Tastenkürzel.
settings-keys-default = Standard: { $chord }
settings-keys-reset = { $command } zurücksetzen
settings-keys-change = Ändern
settings-keys-change-title = { $command } ändern
settings-keys-press = Drücke das neue Tastenkürzel

## Plugins

settings-plugins-description = { -app-name } merkt sich gefundene Plugins und scannt nur, wenn du es möchtest. Jedes Plugin wird in einem eigenen Prozess geprüft, damit ein fehlerhaftes nicht die App abstürzen lässt.
settings-plugins-additional-folders = Weitere Ordner zum Scannen
settings-plugins-no-additional-folders = Noch keine weiteren Ordner.
settings-plugins-add-folder = Ordner hinzufügen
settings-plugins-system-folders = Systemordner zum Scannen
settings-plugins-no-system-folders = Auf diesem System gibt es keine Standardordner für Plugins.
settings-plugins-timeout = Zeitlimit pro Plugin
settings-plugins-scanning = Wird gescannt…
settings-plugins-scan-now = Jetzt scannen
settings-plugins-cancelling = Wird abgebrochen…
settings-plugins-cancel-scan = Scan abbrechen
settings-plugins-retry-failed = Fehlgeschlagene und gesperrte Plugins erneut versuchen
settings-plugins-preparing = Scan wird vorbereitet…
settings-plugins-progress = { $completed } von { $total } Modulen · { $count ->
    [one] { $count } Plugin gefunden
   *[other] { $count } Plugins gefunden
}
settings-plugins-scan-cancelled = Scan abgebrochen. { $count } Plugins bleiben in der Liste.
settings-plugins-scan-complete = Scan fertig. { $count } Plugins gefunden.
settings-plugins-failures = Nicht gescannte Plugins: { $count }
settings-plugins-external-catalog = Externe Plugins
settings-plugins-catalog-summary = { $available } verfügbar, { $unavailable } nicht verfügbar
settings-plugins-remove-folder = Ordner entfernen
settings-plugins-folder-choose = Plugin-Ordner wählen
settings-plugins-initialize-failed = Plugin-Einstellungen konnten nicht initialisiert werden
settings-plugins-folder-choose-failed = Plugin-Ordner konnte nicht gewählt werden
settings-plugins-save-failed = Plugin-Einstellungen konnten nicht gespeichert werden
settings-plugins-scan-failed = Plugin-Scan fehlgeschlagen
settings-plugins-cancel-failed = Plugin-Scan konnte nicht abgebrochen werden

## Logs

settings-logs-description = Protokolle der App (Flutter) und der Audio-Engine (Rust), jeweils mit Quelle.
settings-logs-capture-level = Erfassungsstufe
settings-logs-retained = Einträge aufbewahren
settings-logs-search = Protokolle durchsuchen
settings-logs-display-level = Anzeigestufe
settings-logs-source = Quelle
settings-logs-source-all = Alle
settings-logs-resume = Anzeige fortsetzen
settings-logs-pause = Anzeige anhalten
settings-logs-copy = Gefilterte kopieren
settings-logs-export = Gefilterte exportieren
settings-logs-count = { $shown } angezeigt • { $captured }/{ $maximum } erfasst{ $paused ->
    [yes] {" "}• Anzeige angehalten
   *[no] {""}
}
settings-logs-empty = Keine passenden Protokolleinträge.
settings-logs-copy-failed = Protokolle konnten nicht kopiert werden
settings-logs-copied = Gefilterte Protokolle kopiert
settings-logs-export-failed = Protokolle konnten nicht exportiert werden
settings-logs-exported = Protokolle nach { $path } exportiert
settings-logs-export-dialog = { -app-name }-Protokolle exportieren
settings-logs-clear-title = Protokolle löschen?
settings-logs-clear-message = Alle hier angezeigten Einträge werden gelöscht.
settings-logs-clear-confirm = Protokolle löschen
settings-logs-load-failed = Protokolleinstellungen konnten nicht geladen werden
settings-logs-not-saved = Die Protokolleinstellung gilt, konnte aber nicht gespeichert werden

## Info

settings-info-description = { -app-name } ist eine plattformübergreifende Digital Audio Workstation, gebaut mit Flutter und Rust.
settings-info-application = App
settings-info-version-unavailable = Die Version ließ sich nicht ermitteln.
settings-info-name = Name
settings-info-version = Version
settings-info-distribution = Paket
settings-info-distribution-debian = Debian-Paket (.deb)
settings-info-distribution-rpm = RPM-Paket
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archiv (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows-Installationsprogramm
settings-info-distribution-windows-portable = Windows portabel (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Aus dem Quellcode erstellt
settings-info-cache = Cache
settings-info-cache-size = Größe
settings-info-cache-clearable = Kann geleert werden
settings-info-cache-help = Entfernt Audioreste geschlossener Projekte und alte Bounces. Die Plugin-Liste, Projektcover und die Dateien des geöffneten Projekts bleiben erhalten.
settings-info-cache-clear = Cache leeren
settings-info-cache-clear-title = Cache leeren?
settings-info-cache-clear-message = Nicht mehr benötigte Dateien ({ $size }) werden endgültig gelöscht. Deine gespeicherten Projekte bleiben unberührt.
settings-info-cache-cleared = Cache geleert, { $size } sind wieder frei
settings-info-cache-clear-failed = Cache konnte nicht geleert werden
settings-info-cache-unavailable = Die Größe des Caches ließ sich nicht ermitteln.
settings-info-report-bug = Fehler melden
settings-info-report-bug-help = Nenne bitte deine { -app-name }-Version, dein Betriebssystem, wie der Fehler auftritt, was du erwartet hast und was stattdessen passiert ist. Falls vorhanden, hilft auch ein Protokoll.
settings-info-copy-url = Link zum Melden kopieren
settings-info-copy-url-failed = Link konnte nicht kopiert werden
settings-info-url-copied = Link zum Melden kopiert

## Cover art and file dialogs

settings-cover-crop-title = Cover zuschneiden
settings-cover-crop-help = Ziehen zum Verschieben, scrollen oder zwei Finger spreizen zum Zoomen
settings-cover-crop-use = Bild verwenden
settings-project-cover-dialog = Coverbild wählen
settings-audio-metronome-dialog = Metronomklang wählen
settings-audio-metronome-setting-load-failed = Einstellung für den Metronomklang konnte nicht geladen werden
settings-audio-metronome-unavailable-title = Metronomklang nicht gefunden
settings-audio-metronome-unavailable-message = Dein Metronomklang ist nicht verfügbar, deshalb hörst du den Standard-Klick.
settings-audio-metronome-choose-failed = Metronomklang konnte nicht gewählt werden
settings-audio-metronome-load-failed = Metronomklang konnte nicht geladen werden
settings-audio-metronome-restore-failed = Standard-Metronomklang konnte nicht wiederhergestellt werden
settings-audio-metronome-not-saved = Der Metronomklang ist geändert, konnte aber nicht gespeichert werden
settings-appearance-background-dialog = Hintergrund des Arbeitsbereichs wählen
settings-appearance-font-dialog = Schrift der App wählen
settings-appearance-theme-dialog = Farbschema wählen
settings-appearance-theme-too-large = Die Farbschema-Datei ist größer als 1 MB

## Color theme files

settings-theme-invalid = Ungültiges Farbschema:
settings-theme-invalid-json = Die Datei ist kein gültiges JSON: { $reason }
settings-theme-not-object = Das Farbschema muss ein JSON-Objekt sein.
settings-theme-unknown-field = Unbekanntes Feld „{ $field }“.
settings-theme-missing-field = „{ $field }“ fehlt.
settings-theme-colors-not-object = „colors“ muss ein Objekt aus Farbrollen sein.
settings-theme-name-not-text = „name“ muss Text sein.
settings-theme-name-empty = „name“ darf nicht leer sein.
settings-theme-name-too-long = „name“ darf höchstens { $maximum } Zeichen lang sein.
settings-theme-brightness-invalid = „brightness“ muss „light“ oder „dark“ sein.
settings-theme-missing-color = Erforderliche Farbe „{ $role }“ fehlt.
settings-theme-color-invalid = Farbe „{ $role }“ muss als „#RRGGBB“ oder „#RRGGBBAA“ angegeben werden.
settings-theme-unknown-color = Unbekannte Farbe „{ $role }“.
