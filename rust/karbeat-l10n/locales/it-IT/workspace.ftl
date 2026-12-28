## Export ranges

workspace-export-range-whole-song = Brano intero
workspace-export-range-loop = Regione di loop

## Crash recovery

workspace-recovery-unclean-title = { -app-name } non si è chiuso correttamente
workspace-recovery-forced-title = La chiusura di { -app-name } è stata forzata
workspace-recovery-reports-title = Rapporti di arresto anomalo
workspace-recovery-reports-help = I rapporti di arresto anomalo restano su questo computer. Per segnalare un bug, esportane uno e allegalo.
workspace-recovery-nothing = Non c’è più nulla da recuperare.
workspace-recovery-delete-reports = Elimina rapporti
workspace-recovery-auto-saved = Il tuo lavoro non salvato è ancora qui
workspace-recovery-saved-from = «{ $name }», { $time }
workspace-recovery-discard = Non recuperare
workspace-recovery-recover = Recupera
workspace-recovery-export-report = Esporta rapporto
workspace-recovery-export-dialog = Esporta rapporto di arresto anomalo

## Recent projects

workspace-recent-read-failed = Impossibile leggere i progetti recenti
workspace-recent-empty = Nessun progetto recente
workspace-recent-clear = Svuota l’elenco
workspace-recent-clear-failed = Impossibile svuotare l’elenco
workspace-recent-missing-title = Progetto non trovato
workspace-recent-missing-message = «{ $name }» non esiste più. Vuoi toglierlo dai recenti?
workspace-recent-remove-failed = Impossibile togliere il progetto dall’elenco

## Unsaved changes

workspace-unsaved-title = Modifiche non salvate
workspace-unsaved-message = Vuoi salvare le modifiche a «{ $name }» prima di chiudere? Altrimenti andranno perse.
workspace-unsaved-discard = Non salvare

## Export panel

workspace-export-title = Esporta progetto
workspace-export-choose-directory = Scegli prima la cartella in cui esportare.
workspace-export-failed = Esportazione non riuscita
workspace-export-file-name = Nome file
workspace-export-location = Posizione di esportazione
workspace-export-select-directory = Seleziona cartella...
workspace-export-format = Formato
workspace-export-sample-rate = Frequenza di campionamento
workspace-export-bit-depth = Profondità di bit / Bitrate
workspace-export-tail = Suono dopo la fine
workspace-export-tail-cut = Taglia
workspace-export-tail-leave = Lascia risuonare
workspace-export-tail-wrap = Riporta all’inizio
workspace-export-range = Intervallo
workspace-export-range-help = L’esportazione parte a metà brano, quindi le note iniziate prima del loop non si sentono.
workspace-export-range-help-midi = L’esportazione parte dall’inizio del loop. Le note che ne escono vengono tagliate sul bordo.
workspace-export-midi-help = Salva note, pedale, pitch bend, CC e tempo delle tracce MIDI, ma non le tracce audio.
workspace-export-open-folder = Apri la cartella dopo l’esportazione
workspace-export-rendering = Rendering: { $percent }%
workspace-export-cancel = Annulla esportazione
workspace-export-start = Esporta audio

## Files

workspace-file-type-project = Progetto Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Progetto Karbeat (.karbeat)
workspace-file-type-channel-template = Modello di canale (.effch)
workspace-file-type-audio = Audio { $format } (.{ $extension })
workspace-file-export = Esporta
workspace-file-open-project = Apri progetto
workspace-file-save-project = Salva progetto
workspace-file-save-template = Salva modello di canale
workspace-file-open-template = Carica modello di canale
workspace-saving-project = Salvataggio del progetto...
workspace-loading-project = Caricamento del progetto...
workspace-creating-project = Creazione del progetto...
workspace-untitled = Senza titolo
workspace-sample-folder-dialog = Aggiungi cartella di campioni
workspace-mixer-telemetry-unavailable = I livelli del mixer non sono disponibili
workspace-master-scope-unavailable = La visualizzazione dell’uscita master non è disponibile
workspace-master-scope-waveform = Forma d’onda dell’uscita master. Fai clic per vedere lo spettro.
workspace-master-scope-spectrum = Spettro dell’uscita master. Fai clic per vedere la forma d’onda.
workspace-loudness-unavailable = Misuratore di loudness non disponibile
workspace-loudness-tooltip = Loudness e picco del mix finale. M: ultimi 400 ms, S: ultimi 3 secondi, I: dall’ultimo azzeramento. Fai clic per azzerare I e il picco.
workspace-loudness-peak = Picco

## Control panel

workspace-view-tracks = Tracce
workspace-view-piano-roll = Piano roll
workspace-view-mixer = Mixer
workspace-view-source = Sorgenti
workspace-transport-play = Riproduci
workspace-transport-pause = Pausa
workspace-transport-stop = Stop
workspace-transport-loop = Loop
workspace-snap-to-grid = Aggancia alla griglia
workspace-follow-playhead = Segui la testina
workspace-metronome = Metronomo
workspace-count-in = { $bars ->
    [0] Conteggio prima della registrazione: disattivato
    [one] Conteggio prima della registrazione: { $bars } battuta
   *[other] Conteggio prima della registrazione: { $bars } battute
}
workspace-punch = Punch in/out: registra solo dentro la regione di punch
workspace-midi-keyboard = Tastiera MIDI
workspace-tool-pan-select = Mano/Selezione
workspace-tool-slice = Taglio
workspace-tool-cut = Taglia
workspace-tool-draw = Disegno
workspace-tool-move = Sposta
workspace-tool-delete = Elimina
workspace-tool-range-select = Selezione intervallo
workspace-tool-select = Selezione
workspace-tool-resize = Ridimensiona
workspace-tool-time-rift = Time Rift
workspace-readout-signature = METRO
workspace-readout-bar = BATT
workspace-readout-beat = MOV
workspace-readout-time = DURATA
workspace-readout-count-in = CONTEGGIO
workspace-dock-switch-view = Cambia vista
workspace-dock-pick-tool = Scegli strumento
workspace-dock-more = Altri controlli

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = In questo momento il tempo segue la sua automazione. Qui cambi il tempo del progetto, che vale quando l’automazione è disattivata.
