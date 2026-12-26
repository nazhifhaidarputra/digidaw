piano-roll-notes-action-failed = { $action ->
    [quantize] Impossibile quantizzare le note
    [legato] Impossibile applicare il legato alle note
    [humanize] Impossibile umanizzare le note
    [chop] Impossibile sminuzzare le note
    [slice] Impossibile tagliare la nota
    [transpose] Impossibile trasporre le note
    [stretch] Impossibile allungare le note
    [shift] Impossibile spostare le note
    [draw] Impossibile disegnare le note
    [duplicate] Impossibile duplicare le note
   *[edit] Impossibile modificare le note
}
piano-roll-choose-generator = Scegli un generatore per riprodurre questo pattern
piano-roll-transport-failed = { $action ->
    [play] Impossibile riprodurre il pattern
    [stop] Impossibile fermare il pattern
    [seek] Impossibile spostare la testina del pattern
   *[loop] Impossibile impostare la regione di loop
}
piano-roll-this-pattern-has-no-notes = Questo pattern non ha note.
piano-roll-velocity = Velocity
piano-roll-pitch = Intonazione
piano-roll-pan = Pan
piano-roll-pattern-loop = Loop del pattern
piano-roll-clear-loop-region = Cancella la regione di loop
piano-roll-select-region-tool = Strumento Selezione regione
piano-roll-quantize = Quantizza
piano-roll-quantize-start-times = Quantizza gli inizi
piano-roll-legato = Legato
piano-roll-humanize = Umanizza
piano-roll-chop-into-steps = Sminuzza in passi
piano-roll-stretch = Allunga
piano-roll-longer-1-25 = Più lunghe ×1,25
piano-roll-longer-1-5 = Più lunghe ×1,5
piano-roll-longer-2 = Più lunghe ×2
piano-roll-shorter-0-75 = Più corte ×0,75
piano-roll-shorter-0-5 = Più corte ×0,5
piano-roll-transpose = Trasponi
piano-roll-up-a-semitone = Su di un semitono
piano-roll-down-a-semitone = Giù di un semitono
piano-roll-up-an-octave = Su di un’ottava
piano-roll-down-an-octave = Giù di un’ottava
piano-roll-shift-in-time = Sposta nel tempo
piano-roll-left-one-step = Un passo a sinistra
piano-roll-right-one-step = Un passo a destra
piano-roll-note-properties = Proprietà delle note…
piano-roll-copy = Copia
piano-roll-cut = Taglia
piano-roll-paste = Incolla
piano-roll-more = Altro…
piano-roll-keyboard = Tastiera
piano-roll-note-parameters = Parametri delle note
piano-roll-stop-and-rewind = Ferma e riavvolgi
piano-roll-switch-pattern = Cambia pattern
piano-roll-grab-alt-1 = Afferra (Alt+1)
piano-roll-draw-stamps-the-last-selection = Disegno: timbra l’ultima selezione (Alt+2)
piano-roll-delete-alt-3 = Elimina (Alt+3)
piano-roll-select-alt-4 = Selezione (Alt+4)
piano-roll-select-region-drag-the-ruler = Selezione regione: trascina il righello per il loop (Alt+5)
piano-roll-slice-alt-6 = Taglio (Alt+6)
piano-roll-stretch-selected-notes-alt-9 = Allunga le note selezionate (Alt+9)
piano-roll-pan-alt-7 = Mano (Alt+7)
piano-roll-zoom-alt-8 = Zoom (Alt+8)
piano-roll-zoom-in = Ingrandisci
piano-roll-zoom-out = Riduci
piano-roll-shorter-note-rows-alt-scroll = Righe di note più basse (Alt+rotella)
piano-roll-taller-note-rows-alt-scroll = Righe di note più alte (Alt+rotella)
piano-roll-note-tools-quantize-legato-chop = Strumenti note: quantizza, legato, sminuzza, trasponi…
piano-roll-snap-step-for-drawing-and = Passo di aggancio per disegnare e spostare le note
piano-roll-grid = Griglia
piano-roll-param-draw-hint = Trascina sulla corsia per disegnare i valori.
piano-roll-param-draw-selection = Il disegno modifica le { $count } note selezionate.
piano-roll-mixed = Misti
piano-roll-note-properties-title = Proprietà delle note
piano-roll-note-properties-count = Proprietà delle note · { $count } note
piano-roll-all-notes = Tutte le note
piano-roll-notes-count = { $count ->
    [one] { $count } nota
   *[other] { $count } note
}
piano-roll-midi-controller = CONTROLLER MIDI
piano-roll-octave-key = Ottava { $octave } · Tonalità { $key }
piano-roll-octave = OTTAVA
piano-roll-range = ESTENSIONE
piano-roll-follow-track = Segui la traccia
piano-roll-follow-track-help = Cosa suonano i tasti. «Segui la traccia» suona le tracce MIDI armate o, in mancanza, quella selezionata.
piano-roll-pitch-wheel = PITCH
piano-roll-mod-wheel = MOD
piano-roll-sustain = SUSTAIN
piano-roll-sustain-help = Pedale sustain. Fai clic per tenerlo premuto oppure tieni premuto Tab mentre suoni.
piano-roll-knob-choose = Scegli il controller mosso da questa manopola
piano-roll-keyboard-resize = Trascina per ridimensionare
piano-roll-key = TONALITÀ
piano-roll-no-pattern-selected = Nessun pattern selezionato
piano-roll-no-patterns = Nessun pattern disponibile
piano-roll-choose-pattern = Scegli un pattern
piano-roll-pattern-not-found = Pattern non trovato
piano-roll-pause = Pausa (Spazio)
piano-roll-play = Riproduci pattern (Spazio)
piano-roll-grid-label = Griglia{" "}
piano-roll-step-label = Passo{" "}
piano-roll-generator-label = Generatore:{" "}
piano-roll-open-plugin-unavailable = Scegli un generatore plugin per aprirne la schermata
piano-roll-open-plugin = Apri schermata del plugin
piano-roll-scale-label = Scala{" "}
piano-roll-scale-key = Tonica della scala
piano-roll-scale-choose = Scala le cui note la griglia evidenzia
piano-roll-scale-show = Mostra le note della scala sulla griglia
piano-roll-scale-hide = Nascondi le note della scala sulla griglia
piano-roll-scale-change-failed = Impossibile cambiare la scala
piano-roll-scale-major = Maggiore
piano-roll-scale-natural-minor = Minore naturale
piano-roll-scale-harmonic-minor = Minore armonica
piano-roll-scale-melodic-minor = Minore melodica
piano-roll-scale-major-pentatonic = Pentatonica maggiore
piano-roll-scale-minor-pentatonic = Pentatonica minore
piano-roll-scale-blues = Blues
piano-roll-scale-dorian = Dorica
piano-roll-scale-phrygian = Frigia
piano-roll-scale-lydian = Lidia
piano-roll-scale-mixolydian = Misolidia
piano-roll-scale-locrian = Locria
piano-roll-scale-phrygian-dominant = Frigia dominante
piano-roll-scale-arabian = Araba (doppia armonica)
piano-roll-scale-persian = Persiana
piano-roll-scale-hungarian-minor = Minore ungherese
piano-roll-scale-indian-todi = Indiana (Todi)
piano-roll-scale-indian-purvi = Indiana (Purvi)
piano-roll-scale-hirajoshi = Hirajoshi
piano-roll-scale-in-sen = In-Sen
piano-roll-scale-whole-tone = Esatonale
piano-roll-scale-diminished = Diminuita
piano-roll-scale-chromatic = Cromatica

## Controller lanes: sustain pedal, pitch bend, and MIDI control changes

piano-roll-controllers = Controller
piano-roll-controller-choose = Scegli il controller da disegnare
piano-roll-controller-pitch-bend = Pitch bend
piano-roll-controller-modulation = Modulazione
piano-roll-controller-volume = Volume
piano-roll-controller-expression = Espressione
piano-roll-controller-sustain = Pedale sustain
piano-roll-controller-sostenuto = Pedale sostenuto
piano-roll-controller-soft = Pedale del piano
piano-roll-controller-brightness = Brillantezza
piano-roll-controller-number = CC { $number }
piano-roll-controller-named = { $name } · CC { $number }
piano-roll-controller-other = Altro controller…
piano-roll-controller-ramp = I valori disegnati cambiano gradualmente. Fai clic per disegnare a gradini.
piano-roll-controller-hold = I valori disegnati restano a gradini. Fai clic per disegnare rampe graduali.
piano-roll-controller-draw-hint = Trascina per disegnare, trascina con il tasto destro per cancellare. Tieni premuto Maiusc per una linea retta.
piano-roll-controller-pedal-hint = Trascina per premere il pedale, trascina con il tasto destro per rilasciarlo.
piano-roll-controller-clear = Svuota questa corsia
piano-roll-controller-number-title = Scegli un controller MIDI
piano-roll-controller-number-label = Numero del controller (0–{ $max })
piano-roll-controller-edit-failed = Impossibile modificare la corsia del controller
