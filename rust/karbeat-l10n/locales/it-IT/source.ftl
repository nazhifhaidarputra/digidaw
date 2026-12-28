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
}. Il file è a { $bpm } BPM, ma il tempo del tuo progetto non è cambiato.
source-rename = Rinomina { $plugin }
source-instrument-name = Nome dello strumento
source-empty-shows = Lascia vuoto per mostrare { $plugin }
source-rename-pattern = Rinomina pattern
source-new-pattern-name = Nuovo nome del pattern
source-delete-audio-source = Eliminare la sorgente audio?
source-delete-pattern = Eliminare il pattern?
source-error = Errore: { $error }
source-preview = Ascolta
source-stop = Stop
source-trim-start-s = Taglio iniziale (s)
source-trim-end-s = Taglio finale (s)
source-reset-trim = Ripristina taglio
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain }%
source-release = Release { $time }
source-loop-crossfade = Crossfade del loop { $time }
source-points = Punti { $count }
source-audio-edit = Modifica audio
source-pitch = Intonazione
source-fine = Fine
source-keep-the-voice-character-when = Mantieni la voce naturale quando cambi intonazione
source-tempo = Tempo
source-detect-tempo = Rileva tempo
source-tempo-range-hint = Scegli in quale intervallo di BPM cercare.
source-set-tempo = Imposta tempo
source-set-tempo-hint = Scrivi il tempo della registrazione. Sostituisce il tempo e i movimenti rilevati.
source-tempo-invalid = Scrivi un tempo tra 20 e 400 BPM
source-replace-audio = Sostituisci audio
source-fit-to-tempo = Adatta al tempo
source-beat-by-beat = Movimento per movimento
source-put-in-timeline = Inserisci nella timeline
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Durata
source-duration-value = { $seconds } s
source-path = Posizione
source-trim-start = Taglia inizio
source-trim-end = Taglia fine
source-plays-seconds = Riproduce { $seconds } s
source-mode-resampled = Ricampionato
source-mode-stretch = Allungato
source-mode-default-hint = Suona alla velocità originale
source-mode-resampled-hint = Segue il tempo e cambia anche l’intonazione
source-mode-stretch-hint = Segue il tempo senza cambiare l’intonazione
source-normalize = Normalizza
source-invert = Inverti fase
source-reverse = Riproduci al contrario
source-realtime = Tempo reale
source-realtime-on-hint = Intonazione e tempo cambiano durante la riproduzione. Disattiva per calcolarli prima, alla massima qualità.
source-realtime-off-hint = Intonazione e tempo vengono calcolati prima, alla massima qualità. Attiva per cambiarli durante la riproduzione.
source-formants = Formanti
source-tempo-detected = { $bpm } BPM · stabile al { $steady }%
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo sconosciuto
source-rendering = Rendering…
source-fitted-beats = Adattato movimento per movimento
source-fitted-tempo = Adattato al tempo del progetto
source-follows-tempo-live = Segue il tempo del progetto in tempo reale
source-warp-needs-tempo = Rileva prima il tempo
source-warp-needs-offline = Disattiva Tempo reale per adattare movimento per movimento
source-warp-hint = Allunga l’audio in modo che ogni movimento cada sulla griglia
source-delete-clip-count = { $count ->
    [0] Nessuna clip della timeline lo usa.
    [one] Anche 1 clip che lo usa sparirà dalla timeline.
   *[other] Anche { $count } clip che lo usano spariranno dalla timeline.
}
source-delete-removed = «{ $name }» verrà rimosso dal progetto. { $clips }
source-delete-audio-kept = Il file audio resta sul disco e puoi annullare questa azione.
source-delete-undo = Puoi annullare questa azione.
source-instruments-generators = Strumenti / Generatori
source-instruments = Strumenti
source-no-instruments = Ancora nessuno strumento.
source-audio-clips = Clip audio
source-no-audio-files = Ancora nessun file audio.
source-audio-subtitle = ID: { $id } | { $rate } Hz
source-audio-load-failed = Impossibile caricare le sorgenti audio: { $error }
source-patterns = Pattern
source-no-patterns = Ancora nessun pattern.
source-pattern-subtitle = ID: { $id } | { $name }
source-choose-audio = Scegli un file audio
source-choose-midi = Scegli un file MIDI
