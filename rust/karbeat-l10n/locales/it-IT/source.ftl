source-could-not-select-audio = Impossibile selezionare l’audio
source-loading-audio = Caricamento dell’audio...
source-could-not-select-midi = Impossibile selezionare un file MIDI
source-importing-midi = Importazione MIDI...
source-midi-imported-title = File MIDI importato
source-midi-imported = { $tracks ->
    [one] Aggiunta 1 traccia sampler
   *[other] Aggiunte { $tracks } tracce sampler
} con { $notes ->
    [one] 1 nota
   *[other] { $notes } note
}.
source-midi-imported-with-tempo = { $tracks ->
    [one] Aggiunta 1 traccia sampler
   *[other] Aggiunte { $tracks } tracce sampler
} con { $notes ->
    [one] 1 nota
   *[other] { $notes } note
}. Il file è a { $bpm } BPM; il tempo del progetto non cambia.
source-rename = Rinomina { $plugin }
source-instrument-name = Nome dello strumento
source-empty-shows = Se vuoto mostra { $plugin }
source-rename-pattern = Rinomina pattern
source-new-pattern-name = Nuovo nome del pattern
source-delete-audio-source = Eliminare la sorgente audio?
source-delete-pattern = Eliminare il pattern?
source-error = Errore: { $error }
source-preview = Anteprima
source-stop = Stop
source-trim-start-s = Rifilatura iniziale (s)
source-trim-end-s = Rifilatura finale (s)
source-reset-trim = Ripristina rifilatura
source-attack = Attacco { $time }
source-decay = Decadimento { $time }
source-sustain = Sustain { $sustain }%
source-release = Rilascio { $time }
source-loop-crossfade = Dissolvenza incrociata del loop { $time }
source-points = Punti { $count }
source-audio-edit = Modifica audio
source-pitch = Intonazione
source-fine = Fine
source-keep-the-voice-character-when = Mantieni il carattere della voce quando cambi intonazione
source-tempo = Tempo
source-detect-tempo = Rileva tempo
source-tempo-range-hint = Scegli l’intervallo di BPM da cercare.
source-set-tempo = Imposta tempo
source-set-tempo-hint = Digita il tempo a cui è stato registrato l'audio. Sostituisce il tempo e le battute rilevati.
source-tempo-invalid = Inserisci un tempo da 20 a 400 BPM
source-replace-audio = Sostituisci audio
source-fit-to-tempo = Adatta al tempo
source-beat-by-beat = Movimento per movimento
source-put-in-timeline = Inserisci nella timeline
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Durata
source-duration-value = { $seconds } s
source-path = Percorso
source-trim-start = Rifila inizio
source-trim-end = Rifila fine
source-plays-seconds = Riproduce { $seconds } s
source-mode-resampled = Ricampionato
source-mode-stretch = Allungato
source-mode-default-hint = Suona alla propria velocità
source-mode-resampled-hint = Segue il tempo, l’intonazione cambia con esso
source-mode-stretch-hint = Segue il tempo, mantiene l’intonazione
source-normalize = Normalizza
source-invert = Inverti fase
source-reverse = Al contrario
source-realtime = Tempo reale
source-realtime-on-hint = Intonazione e tempo passano da uno stretcher in tempo reale; disattiva per calcolarli offline alla massima qualità
source-realtime-off-hint = Intonazione e tempo vengono calcolati offline; attiva per allungarli durante la riproduzione
source-formants = Formanti
source-tempo-detected = { $bpm } BPM · stabile al { $steady }%
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo sconosciuto
source-rendering = Rendering…
source-fitted-beats = Adattato movimento per movimento
source-fitted-tempo = Adattato al tempo del progetto
source-follows-tempo-live = Segue il tempo del progetto in tempo reale
source-warp-needs-tempo = Rileva prima il tempo
source-warp-needs-offline = L’adattamento per movimento richiede l’allungamento offline
source-warp-hint = Allunga movimento per movimento in modo che ogni movimento cada sulla griglia
source-delete-clip-count = { $count ->
    [0] Nessuna clip della timeline la usa.
    [one] 1 clip che la riproduce verrà rimossa dalla timeline.
   *[other] { $count } clip che la riproducono verranno rimosse dalla timeline.
}
source-delete-removed = «{ $name }» verrà rimosso dal progetto. { $clips }
source-delete-audio-kept = Il file audio sul disco non viene eliminato e puoi annullare l’operazione.
source-delete-undo = Puoi annullare l’operazione.
source-instruments-generators = Strumenti / Generatori
source-instruments = Strumenti
source-no-instruments = Nessuno strumento.
source-audio-clips = Clip audio
source-no-audio-files = Nessun file audio.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Errore durante il caricamento delle sorgenti audio: { $error }
source-patterns = Pattern
source-no-patterns = Nessun pattern.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Scegli un file audio
source-choose-midi = Scegli un file MIDI
