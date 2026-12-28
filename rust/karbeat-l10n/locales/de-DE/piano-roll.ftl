piano-roll-notes-action-failed = { $action ->
    [quantize] Noten konnten nicht quantisiert werden
    [legato] Legato konnte nicht angewendet werden
    [humanize] Humanize konnte nicht angewendet werden
    [chop] Noten konnten nicht zerteilt werden
    [slice] Note konnte nicht geschnitten werden
    [transpose] Noten konnten nicht transponiert werden
    [stretch] Noten konnten nicht gedehnt werden
    [shift] Noten konnten nicht verschoben werden
    [draw] Noten konnten nicht gezeichnet werden
    [duplicate] Noten konnten nicht dupliziert werden
   *[edit] Noten konnten nicht bearbeitet werden
}
piano-roll-choose-generator = Wähle einen Generator, um dieses Pattern abzuspielen
piano-roll-transport-failed = { $action ->
    [play] Pattern konnte nicht abgespielt werden
    [stop] Pattern konnte nicht gestoppt werden
    [seek] Abspielposition des Patterns konnte nicht verschoben werden
   *[loop] Loop-Bereich konnte nicht festgelegt werden
}
piano-roll-this-pattern-has-no-notes = In diesem Pattern sind noch keine Noten.
piano-roll-velocity = Velocity
piano-roll-pitch = Tonhöhe
piano-roll-pan = Panorama
piano-roll-pattern-loop = Pattern-Loop
piano-roll-clear-loop-region = Loop-Bereich entfernen
piano-roll-select-region-tool = Bereichsauswahl
piano-roll-quantize = Quantisieren
piano-roll-quantize-start-times = Notenanfänge quantisieren
piano-roll-legato = Legato
piano-roll-humanize = Humanize
piano-roll-chop-into-steps = In Schritte zerteilen
piano-roll-stretch = Dehnen
piano-roll-longer-1-25 = 1,25× so lang
piano-roll-longer-1-5 = 1,5× so lang
piano-roll-longer-2 = Doppelt so lang
piano-roll-shorter-0-75 = 0,75× so lang
piano-roll-shorter-0-5 = Halb so lang
piano-roll-transpose = Transponieren
piano-roll-up-a-semitone = Einen Halbton höher
piano-roll-down-a-semitone = Einen Halbton tiefer
piano-roll-up-an-octave = Eine Oktave höher
piano-roll-down-an-octave = Eine Oktave tiefer
piano-roll-shift-in-time = Zeitlich verschieben
piano-roll-left-one-step = Einen Schritt nach links
piano-roll-right-one-step = Einen Schritt nach rechts
piano-roll-note-properties = Noteneigenschaften…
piano-roll-copy = Kopieren
piano-roll-cut = Ausschneiden
piano-roll-paste = Einfügen
piano-roll-more = Mehr…
piano-roll-keyboard = Klaviatur
piano-roll-note-parameters = Notenparameter
piano-roll-stop-and-rewind = Stoppen und zurückspulen
piano-roll-switch-pattern = Pattern wechseln
piano-roll-grab-alt-1 = Greifen (Alt+1)
piano-roll-draw-stamps-the-last-selection = Zeichnen: setzt die letzte Auswahl ein (Alt+2)
piano-roll-delete-alt-3 = Löschen (Alt+3)
piano-roll-select-alt-4 = Auswählen (Alt+4)
piano-roll-select-region-drag-the-ruler = Bereich auswählen: Lineal für den Loop ziehen (Alt+5)
piano-roll-slice-alt-6 = Schneiden (Alt+6)
piano-roll-stretch-selected-notes-alt-9 = Ausgewählte Noten dehnen (Alt+9)
piano-roll-pan-alt-7 = Hand (Alt+7)
piano-roll-zoom-alt-8 = Zoom (Alt+8)
piano-roll-zoom-in = Vergrößern
piano-roll-zoom-out = Verkleinern
piano-roll-shorter-note-rows-alt-scroll = Niedrigere Notenzeilen (Alt+Scrollen)
piano-roll-taller-note-rows-alt-scroll = Höhere Notenzeilen (Alt+Scrollen)
piano-roll-note-tools-quantize-legato-chop = Notenwerkzeuge: Quantisieren, Legato, Zerteilen, Transponieren…
piano-roll-snap-step-for-drawing-and = Rasterschritt zum Zeichnen und Verschieben von Noten
piano-roll-grid = Raster
piano-roll-param-draw-hint = Ziehe über die Spur, um Werte zu zeichnen.
piano-roll-param-draw-selection = Nur die { $count } ausgewählten Noten ändern sich.
piano-roll-mixed = Verschiedene
piano-roll-note-properties-title = Noteneigenschaften
piano-roll-note-properties-count = Noteneigenschaften · { $count } Noten
piano-roll-all-notes = Alle Noten
piano-roll-notes-count = { $count ->
    [one] { $count } Note
   *[other] { $count } Noten
}
piano-roll-midi-controller = MIDI-CONTROLLER
piano-roll-octave-key = Oktave { $octave } · Grundton { $key }
piano-roll-octave = OKTAVE
piano-roll-range = UMFANG
piano-roll-follow-track = Spur folgen
piano-roll-follow-track-help = Legt fest, was die Tasten spielen. „Spur folgen“ spielt die scharf geschalteten MIDI-Spuren oder, wenn es keine gibt, die ausgewählte Spur.
piano-roll-pitch-wheel = PITCH
piano-roll-mod-wheel = MOD
piano-roll-sustain = SUSTAIN
piano-roll-sustain-help = Sustain-Pedal. Ein Klick hält es gedrückt. Beim Spielen kannst du auch Tab gedrückt halten.
piano-roll-knob-choose = Controller für diesen Regler wählen
piano-roll-keyboard-resize = Ziehen, um die Größe zu ändern
piano-roll-key = GRUNDTON
piano-roll-no-pattern-selected = Kein Pattern ausgewählt
piano-roll-no-patterns = Noch keine Patterns
piano-roll-choose-pattern = Pattern wählen
piano-roll-pattern-not-found = Pattern nicht gefunden
piano-roll-pause = Pause (Leertaste)
piano-roll-play = Pattern abspielen (Leertaste)
piano-roll-grid-label = Raster{" "}
piano-roll-step-label = Schritt{" "}
piano-roll-generator-label = Generator:{" "}
piano-roll-open-plugin-unavailable = Wähle einen Plugin-Generator, dann lässt sich sein Fenster öffnen
piano-roll-open-plugin = Plugin-Fenster öffnen
piano-roll-scale-label = Tonleiter{" "}
piano-roll-scale-key = Grundton der Tonleiter
piano-roll-scale-choose = Tonleiter, die im Raster hervorgehoben wird
piano-roll-scale-show = Tonleiter im Raster hervorheben
piano-roll-scale-hide = Tonleiter nicht mehr hervorheben
piano-roll-scale-change-failed = Die Tonleiter konnte nicht geändert werden
piano-roll-scale-major = Dur
piano-roll-scale-natural-minor = Natürliches Moll
piano-roll-scale-harmonic-minor = Harmonisches Moll
piano-roll-scale-melodic-minor = Melodisches Moll
piano-roll-scale-major-pentatonic = Dur-Pentatonik
piano-roll-scale-minor-pentatonic = Moll-Pentatonik
piano-roll-scale-blues = Blues
piano-roll-scale-dorian = Dorisch
piano-roll-scale-phrygian = Phrygisch
piano-roll-scale-lydian = Lydisch
piano-roll-scale-mixolydian = Mixolydisch
piano-roll-scale-locrian = Lokrisch
piano-roll-scale-phrygian-dominant = Phrygisch-Dominant
piano-roll-scale-arabian = Arabisch (Doppelt harmonisch)
piano-roll-scale-persian = Persisch
piano-roll-scale-hungarian-minor = Ungarisch Moll
piano-roll-scale-indian-todi = Indisch (Todi)
piano-roll-scale-indian-purvi = Indisch (Purvi)
piano-roll-scale-hirajoshi = Hirajoshi
piano-roll-scale-in-sen = In-Sen
piano-roll-scale-whole-tone = Ganzton
piano-roll-scale-diminished = Vermindert
piano-roll-scale-chromatic = Chromatisch

## Controller lanes: sustain pedal, pitch bend, and MIDI control changes

piano-roll-controllers = Controller
piano-roll-controller-choose = Controller zum Zeichnen wählen
piano-roll-controller-pitch-bend = Pitch Bend
piano-roll-controller-modulation = Modulation
piano-roll-controller-volume = Lautstärke
piano-roll-controller-expression = Expression
piano-roll-controller-sustain = Sustain-Pedal
piano-roll-controller-sostenuto = Sostenuto-Pedal
piano-roll-controller-soft = Una-corda-Pedal
piano-roll-controller-brightness = Helligkeit
piano-roll-controller-number = CC { $number }
piano-roll-controller-named = { $name } · CC { $number }
piano-roll-controller-other = Anderer Controller…
piano-roll-controller-ramp = Werte verlaufen fließend. Klicken, um Stufen zu zeichnen.
piano-roll-controller-hold = Werte springen in Stufen. Klicken, um fließende Verläufe zu zeichnen.
piano-roll-controller-draw-hint = Ziehen zum Zeichnen, mit der rechten Taste ziehen zum Löschen. Umschalt gedrückt halten für eine gerade Linie.
piano-roll-controller-pedal-hint = Ziehen, um das Pedal zu treten, mit der rechten Taste ziehen, um es loszulassen.
piano-roll-controller-clear = Diese Spur leeren
piano-roll-controller-number-title = MIDI-Controller wählen
piano-roll-controller-number-label = Controller-Nummer (0–{ $max })
piano-roll-controller-edit-failed = Die Controller-Spur konnte nicht bearbeitet werden
