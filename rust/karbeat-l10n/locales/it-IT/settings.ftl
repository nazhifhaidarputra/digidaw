## Language

settings-language-title = Lingua
settings-language-field = Lingua dell’app
settings-language-system = Predefinita di sistema ({ $language })
settings-language-help = Cambia la lingua di menu, finestre e messaggi. I parametri dei plugin mantengono i loro nomi.
settings-language-change-title = Cambiare lingua?
settings-language-change-warning = Stai per cambiare la lingua dell’app. Tieni a mente dove si trova questo menu, o rischi di ritrovarti «lost in translation». Vuoi davvero cambiare lingua?
settings-language-change-confirm = Cambia lingua
settings-language-change-failed = Impossibile cambiare lingua
settings-language-load-failed = Impossibile caricare le impostazioni della lingua

## Settings screen

settings-title = Impostazioni
settings-close = Chiudi impostazioni
settings-page-placeholder = Questa pagina non è ancora disponibile.
settings-menu-general = Generali
settings-menu-general-description = Cronologia degli annullamenti, salvataggio automatico, cartelle e altre impostazioni di base.
settings-menu-host-devices = Host e dispositivi
settings-menu-host-devices-description = Scegli l’host audio, i dispositivi per ascoltare e registrare e i controller MIDI.
settings-menu-project = Progetto
settings-menu-project-description = Modifica le informazioni salvate con questo progetto.
settings-menu-appearance = Aspetto
settings-menu-appearance-description = Cambia tema, colori, sfondo e carattere.
settings-menu-audio = Audio
settings-menu-audio-description = Regola la frequenza di campionamento DSP, la dimensione del blocco e il suono del metronomo.
settings-menu-key-bindings = Scorciatoie da tastiera
settings-menu-key-bindings-description = Consulta e modifica le scorciatoie da tastiera.
settings-menu-plugins = Plugin
settings-menu-plugins-description = Trova i plugin di terze parti e scegli in quali cartelle cercarli.
settings-menu-logs = Log
settings-menu-logs-description = Consulta i log recenti e scegli che cosa registrare.
settings-menu-info = Informazioni
settings-menu-info-description = Controlla la versione, svuota la cache o segnala un bug.

## General

settings-general-history-limit = Limite della cronologia degli annullamenti
settings-general-history-entries = { $count ->
    [one] { $count } passaggio
   *[other] { $count } passaggi
}
settings-general-history-help = Un limite più basso usa meno memoria. Se lo riduci, i passaggi più vecchi spariscono subito. Disattivato svuota tutta la cronologia, compreso ciò che potevi ripetere.
settings-general-auto-save = Salvataggio automatico
settings-general-auto-save-enable = Attiva il salvataggio automatico
settings-general-auto-save-interval = Salva automaticamente ogni
settings-general-auto-save-help = Conserva una copia delle modifiche che non hai ancora salvato, senza mai toccare il file del progetto. Se { -app-name } si chiude all’improvviso, potrai recuperarla al prossimo avvio.
settings-general-interval-seconds = { $count ->
    [one] { $count } secondo
   *[other] { $count } secondi
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minuti
}
settings-general-folders = Cartelle
settings-general-project-folder = Cartella progetti predefinita
settings-general-project-folder-unset = Non impostata. Quando apri o salvi, è il sistema a scegliere da dove partire.
settings-general-project-folder-choose = Scegli la cartella progetti predefinita
settings-general-export-folder = Cartella di esportazione predefinita
settings-general-export-folder-unset = Non impostata. Scegli una cartella a ogni esportazione.
settings-general-export-folder-choose = Scegli la cartella di esportazione predefinita
settings-general-folder-missing = Questa cartella non esiste più, quindi non viene usata.
settings-general-recent-projects = Progetti recenti
settings-general-recent-projects-show = Mostra progetti recenti
settings-general-recent-projects-help = Mostra gli ultimi progetti nel menu Progetto, sotto Apri recenti. Se li nascondi, l’elenco non va perso.
settings-general-load-failed = Impossibile caricare le impostazioni
settings-general-history-apply-failed = Impossibile applicare il limite della cronologia
settings-general-history-update-failed = Impossibile aggiornare il limite della cronologia
settings-general-history-not-saved = Il nuovo limite è attivo, ma non è stato possibile salvarlo
settings-general-auto-save-load-failed = Impossibile caricare le impostazioni di salvataggio automatico
settings-general-auto-save-apply-failed = Impossibile applicare le impostazioni di salvataggio automatico
settings-general-auto-save-update-failed = Impossibile aggiornare il salvataggio automatico
settings-general-auto-save-not-saved = Il salvataggio automatico è cambiato, ma non è stato possibile salvare l’impostazione
settings-general-folder-choose-failed = Impossibile scegliere una cartella
settings-general-folder-save-failed = Impossibile salvare la cartella
settings-general-recent-projects-save-failed = Impossibile salvare l’impostazione dei progetti recenti

## Audio

settings-audio-description = Queste impostazioni riguardano l’elaborazione audio dell’app. Il flusso del dispositivo qui sotto è solo informativo: se i valori sono diversi non c’è problema.
settings-audio-sample-rate = Frequenza di campionamento DSP
settings-audio-hertz = { $value } Hz
settings-audio-block-size = Dimensione del blocco DSP
settings-audio-frames = { $count ->
    [one] { $count } campione
   *[other] { $count } campioni
}
settings-audio-block-latency = Un blocco DSP dura circa { $milliseconds } ms. Blocchi più piccoli riducono la latenza, ma impegnano di più la CPU.
settings-audio-applying = Applicazione…
settings-audio-revert = Ripristina
settings-audio-metronome = Suono del metronomo
settings-audio-metronome-default = Clic predefinito
settings-audio-metronome-choose = Scegli suono
settings-audio-metronome-use-default = Usa predefinito
settings-audio-metronome-help = Il tuo suono si sente un’ottava più in alto sul primo movimento e così com’è sugli altri. Ogni movimento interrompe il suono del precedente.
settings-audio-device-stream = Flusso del dispositivo (sola lettura)
settings-audio-device-stream-starting = Avvio del flusso del dispositivo…
settings-audio-device-output = Uscita: { $device }
settings-audio-device-sample-rate = Frequenza di campionamento del dispositivo: { $value } Hz
settings-audio-device-buffer = Buffer del dispositivo: { $count } campioni
settings-audio-device-channels = Canali: { $count }
settings-audio-reset-title = Impostazioni DSP ripristinate
settings-audio-reset-message = I valori DSP salvati non sono supportati, quindi siamo tornati a quelli predefiniti.
settings-audio-initialize-failed = Impossibile inizializzare le impostazioni DSP
settings-audio-apply-failed = Impossibile applicare le impostazioni DSP
settings-audio-not-saved = Le impostazioni DSP sono attive, ma non è stato possibile salvarle

## Host & Devices

settings-host-description = Scegli da dove ascoltare l’audio e con quale dispositivo registrare sulle tracce audio.
settings-host-audio-host = Host audio
settings-host-system-default = Predefinito di sistema
settings-host-output-device = Dispositivo di uscita
settings-host-system-default-output = Uscita predefinita di sistema
settings-host-current-default = { $device } (predefinito attuale)
settings-host-audio-input = Ingresso audio
settings-host-input-enable = Attiva l’ingresso audio
settings-host-input-help = Ti permette di registrare e ascoltare il dispositivo di ingresso sulle tracce audio. Si attiva da solo quando armi una traccia.
settings-host-input-device = Dispositivo di ingresso
settings-host-system-default-input = Ingresso predefinito di sistema
settings-host-input-retry = Cerca di nuovo gli ingressi
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } canali
settings-host-retry = Cerca di nuovo i dispositivi
settings-host-fallback-active = { $reason } Per ora l’audio esce dall’uscita predefinita di sistema.
settings-host-active-stream = Flusso del dispositivo attivo
settings-host-active-stream-summary = { $rate } Hz · { $frames } campioni · { $channels } canali
settings-host-output-load-failed = Impossibile caricare le impostazioni di uscita
settings-host-input-load-failed = Impossibile caricare le impostazioni di ingresso
settings-host-discover-hosts-failed = Impossibile rilevare gli host audio
settings-host-saved-host-unavailable = L’host audio che hai scelto non è disponibile.
settings-host-saved-output-unavailable = Il dispositivo di uscita che hai scelto non è disponibile.
settings-host-output-fallback-title = L’uscita audio è cambiata
settings-host-output-fallback-message = { $reason } Stiamo usando l’uscita predefinita di sistema.
settings-host-output-replaced-title = Riproduzione su un altro dispositivo
settings-host-output-replaced-message = L’uscita che hai scelto non è disponibile, quindi l’audio esce da { $device }.
settings-host-output-replaced-reason = Motivo: { $reason }
settings-host-output-replaced-retry = Riprova con l’uscita scelta
settings-host-output-replaced-retry-failed = Impossibile passare all’uscita scelta
settings-host-input-enabled-not-saved = L’ingresso audio è attivo, ma non è stato possibile salvare l’impostazione
settings-host-input-fallback-title = L’ingresso audio è cambiato
settings-host-input-fallback-message = Il dispositivo di ingresso che hai scelto non è disponibile, quindi stiamo usando l’ingresso predefinito di sistema.
settings-host-input-change-failed = Impossibile cambiare l’ingresso audio
settings-host-input-not-saved = L’ingresso audio è cambiato, ma non è stato possibile salvare l’impostazione
settings-host-midi = Controller MIDI
settings-host-midi-help = Con i controller attivati suoni e registri le tracce MIDI armate. Se non ce ne sono, suoni la traccia selezionata.
settings-host-midi-none = Nessun controller MIDI trovato. Collegane uno e comparirà qui.
settings-host-midi-unavailable = Impossibile connettersi. Forse lo sta usando un’altra app.
settings-host-midi-load-failed = Impossibile caricare le impostazioni dei controller MIDI
settings-host-midi-change-failed = Impossibile cambiare il controller MIDI
settings-host-midi-not-saved = Il controller MIDI è cambiato, ma non è stato possibile salvare l’impostazione
settings-host-discover-outputs-failed = Impossibile rilevare i dispositivi di uscita
settings-host-output-change-failed = Impossibile cambiare l’uscita audio
settings-host-output-not-saved = L’uscita audio è cambiata, ma non è stato possibile salvare l’impostazione

## Project

settings-project-image-open-failed = Impossibile aprire l’immagine
settings-project-cover-save-failed = Impossibile salvare la copertina
settings-project-updated = Informazioni del progetto aggiornate
settings-project-title = Titolo
settings-project-title-required = Dai un titolo al progetto
settings-project-author = Autore
settings-project-author-help = Se gli artisti sono più di uno, separali con ;
settings-project-genre = Genere
settings-project-version = Versione del progetto
settings-project-description = Descrizione
settings-project-created-at = Creato il
settings-project-saving = Salvataggio…
settings-project-save = Salva informazioni progetto
settings-project-cover = Copertina
settings-project-cover-help = Immagine quadrata inserita nell’audio esportato
settings-project-cover-choose = Scegli immagine…
settings-project-cover-replace = Sostituisci…
settings-project-changed-banner = Il progetto è cambiato e qui hai ancora modifiche non salvate.
settings-project-keep-edits = Mantieni le mie modifiche
settings-project-reload = Ricarica progetto

## Appearance

settings-appearance-color-theme = Tema colori
settings-appearance-load-theme = Carica tema JSON
settings-appearance-color-theme-help = Ogni tema ha i suoi colori e la sua luminosità. Scegli Predefinito per usare la modalità del tema e il colore d’accento.
settings-appearance-theme-mode = Modalità tema
settings-appearance-mode-system = Sistema
settings-appearance-mode-light = Chiaro
settings-appearance-mode-dark = Scuro
settings-appearance-accent = Colore d’accento
settings-appearance-background = Sfondo dell’area di lavoro
settings-appearance-background-default = Sfondo predefinito
settings-appearance-background-choose = Scegli immagine
settings-appearance-background-crop = Ritaglio immagine
settings-appearance-background-crop-preview = Anteprima
settings-appearance-background-crop-help = Trascina la cornice per spostarla o un angolo per ridimensionarla. L’anteprima ha la stessa forma della tua finestra.
settings-appearance-background-crop-reset = Mostra immagine intera
settings-appearance-background-fit = Adattamento immagine
settings-appearance-background-opacity = Opacità dello sfondo: { $percent }%
settings-appearance-font = Carattere dell’app
settings-appearance-font-system = Carattere di sistema
settings-appearance-font-system-named = Carattere di sistema ({ $family })
settings-appearance-font-default = { $family } (predefinito)
settings-appearance-font-file = File del carattere: { $file }
settings-appearance-font-search = Cerca caratteri
settings-appearance-font-choose = Scegli TTF o OTF
settings-appearance-assets-help = { -app-name } usa i tuoi file da dove si trovano. Se ne sposti o elimini uno, torna l’aspetto predefinito.
settings-appearance-theme = Tema
settings-appearance-theme-remove = Rimuovi tema
settings-appearance-theme-remove-title = Rimuovere il tema colori?
settings-appearance-theme-remove-message = «{ $name }» sparirà dal menu dei temi.{ $active ->
    [yes] {" "}Lo stai usando adesso, quindi { -app-name } tornerà al tema Predefinito.
   *[no] {""}
}

    Il file { $file } non viene eliminato. Puoi aggiungerlo di nuovo con Carica tema JSON.
settings-appearance-palette-purple = Viola
settings-appearance-palette-blue = Blu
settings-appearance-palette-teal = Verde acqua
settings-appearance-palette-orange = Arancione
settings-appearance-palette-red = Rosso
settings-appearance-palette-green = Verde
settings-appearance-palette-pink = Rosa
settings-appearance-palette-cyan = Ciano
settings-appearance-palette-indigo = Indaco
settings-appearance-palette-amber = Ambra
settings-appearance-palette-lime = Lime
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Grafite
settings-appearance-fit-cover = Riempi
settings-appearance-fit-contain = Immagine intera
settings-appearance-fit-fill = Allunga
settings-appearance-load-failed = Impossibile caricare le impostazioni dell’aspetto
settings-appearance-background-unavailable-title = Immagine di sfondo non trovata
settings-appearance-background-unavailable-message = L’immagine che hai scelto non è disponibile, quindi stiamo usando lo sfondo predefinito.
settings-appearance-font-unavailable-title = Carattere non trovato
settings-appearance-font-unavailable-default-message = Il carattere che hai scelto non è disponibile, quindi stiamo usando quello predefinito.
settings-appearance-theme-unavailable-title = Impossibile usare il tema colori
settings-appearance-theme-unavailable-message = { $count ->
    [one] Un file di tema colori manca o non è più valido. Lo abbiamo tolto dal menu dei temi.
   *[other] { $count } file di tema colori mancano o non sono più validi. Li abbiamo tolti dal menu dei temi.
}
settings-appearance-theme-apply-failed = Impossibile applicare il tema colori
settings-appearance-theme-choose-failed = Impossibile scegliere il tema colori
settings-appearance-theme-load-failed = Impossibile caricare il tema colori
settings-appearance-theme-remove-failed = Impossibile rimuovere il tema colori
settings-appearance-background-choose-failed = Impossibile scegliere l’immagine di sfondo
settings-appearance-font-choose-failed = Impossibile scegliere il carattere
settings-appearance-font-load-failed = Impossibile caricare il carattere
settings-appearance-not-saved = L’aspetto è cambiato, ma non è stato possibile salvare l’impostazione

## Key bindings

settings-keys-search = Cerca comandi
settings-keys-reset-all = Ripristina tutto
settings-keys-no-match = Nessun comando trovato.
settings-keys-capture-hint = { $hint } Premi Esc per annullare.
settings-keys-reset-all-title = Ripristinare tutte le scorciatoie?
settings-keys-reset-all-message = Tutti i comandi torneranno alla scorciatoia predefinita.
settings-keys-default = Predefinita: { $chord }
settings-keys-reset = Ripristina { $command }
settings-keys-change = Cambia
settings-keys-change-title = Cambia { $command }
settings-keys-press = Premi la nuova scorciatoia

## Plugins

settings-plugins-description = { -app-name } ricorda i plugin che trova e ne cerca altri solo quando glielo chiedi. Ognuno viene provato in un processo separato, così un plugin difettoso non manda in crash l’app.
settings-plugins-additional-folders = Altre cartelle da scansionare
settings-plugins-no-additional-folders = Non hai ancora aggiunto cartelle.
settings-plugins-add-folder = Aggiungi cartella
settings-plugins-system-folders = Cartelle di sistema da scansionare
settings-plugins-no-system-folders = Questo sistema non ha cartelle standard per i plugin.
settings-plugins-timeout = Tempo massimo per plugin
settings-plugins-scanning = Scansione…
settings-plugins-scan-now = Scansiona ora
settings-plugins-cancelling = Annullamento…
settings-plugins-cancel-scan = Annulla scansione
settings-plugins-retry-failed = Riprova i plugin non riusciti o bloccati
settings-plugins-preparing = Preparazione della scansione…
settings-plugins-progress = { $completed } di { $total } moduli · { $count ->
    [one] { $count } plugin trovato
   *[other] { $count } plugin trovati
}
settings-plugins-scan-cancelled = Scansione annullata. Restano in elenco { $count } plugin.
settings-plugins-scan-complete = Scansione completata. Plugin trovati: { $count }.
settings-plugins-failures = Plugin non scansionati: { $count }
settings-plugins-external-catalog = Plugin esterni
settings-plugins-catalog-summary = { $available } disponibili, { $unavailable } non disponibili
settings-plugins-remove-folder = Rimuovi cartella
settings-plugins-folder-choose = Scegli la cartella dei plugin
settings-plugins-initialize-failed = Impossibile inizializzare le impostazioni dei plugin
settings-plugins-folder-choose-failed = Impossibile scegliere la cartella dei plugin
settings-plugins-save-failed = Impossibile salvare le impostazioni dei plugin
settings-plugins-scan-failed = Impossibile scansionare i plugin
settings-plugins-cancel-failed = Impossibile annullare la scansione dei plugin

## Logs

settings-logs-description = I log dell’app (Flutter) e del motore audio (Rust), ognuno con la sua origine.
settings-logs-capture-level = Livello di acquisizione
settings-logs-retained = Voci conservate
settings-logs-search = Cerca nei log
settings-logs-display-level = Livello di visualizzazione
settings-logs-source = Origine
settings-logs-source-all = Tutte
settings-logs-resume = Riprendi visualizzazione
settings-logs-pause = Sospendi visualizzazione
settings-logs-copy = Copia risultati filtrati
settings-logs-export = Esporta risultati filtrati
settings-logs-count = { $shown } mostrate • { $captured }/{ $maximum } acquisite{ $paused ->
    [yes] {" "}• visualizzazione sospesa
   *[no] {""}
}
settings-logs-empty = Nessuna voce trovata.
settings-logs-copy-failed = Impossibile copiare i log
settings-logs-copied = Log filtrati copiati
settings-logs-export-failed = Impossibile esportare i log
settings-logs-exported = Log esportati in { $path }
settings-logs-export-dialog = Esporta i log di { -app-name }
settings-logs-clear-title = Cancellare i log?
settings-logs-clear-message = Tutto quello che vedi qui verrà cancellato.
settings-logs-clear-confirm = Cancella log
settings-logs-load-failed = Impossibile caricare le impostazioni dei log
settings-logs-not-saved = L’impostazione dei log è attiva, ma non è stato possibile salvarla

## Info

settings-info-description = { -app-name } è una workstation audio digitale (DAW) multipiattaforma, realizzata con Flutter e Rust.
settings-info-application = Applicazione
settings-info-version-unavailable = Impossibile leggere la versione.
settings-info-name = Nome
settings-info-version = Versione
settings-info-distribution = Pacchetto
settings-info-distribution-debian = Pacchetto Debian (.deb)
settings-info-distribution-rpm = Pacchetto RPM
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archivio (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Programma di installazione Windows
settings-info-distribution-windows-portable = Windows portatile (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Compilato dai sorgenti
settings-info-cache = Cache
settings-info-cache-size = Dimensione
settings-info-cache-clearable = Eliminabile
settings-info-cache-help = Elimina l’audio rimasto dai progetti chiusi e dai vecchi bounce. L’elenco dei plugin, le copertine e i file del progetto aperto non si toccano.
settings-info-cache-clear = Svuota cache
settings-info-cache-clear-title = Svuotare la cache?
settings-info-cache-clear-message = Eliminerai per sempre { $size } di file che non servono più. I progetti salvati non cambiano.
settings-info-cache-cleared = Cache svuotata: hai recuperato { $size }
settings-info-cache-clear-failed = Impossibile svuotare la cache
settings-info-cache-unavailable = Impossibile leggere la dimensione della cache.
settings-info-report-bug = Segnala un bug
settings-info-report-bug-help = Raccontaci quale versione di { -app-name } e quale sistema operativo usi, come si verifica il problema, che cosa ti aspettavi e che cosa è successo. Se hai dei log, allegali.
settings-info-copy-url = Copia il link per segnalare bug
settings-info-copy-url-failed = Impossibile copiare il link
settings-info-url-copied = Link per segnalare bug copiato

## Cover art and file dialogs

settings-cover-crop-title = Ritaglia copertina
settings-cover-crop-help = Trascina per spostare, scorri o pizzica per ingrandire
settings-cover-crop-use = Usa immagine
settings-project-cover-dialog = Scegli un’immagine di copertina
settings-audio-metronome-dialog = Scegli il suono del metronomo
settings-audio-metronome-setting-load-failed = Impossibile caricare l’impostazione del suono del metronomo
settings-audio-metronome-unavailable-title = Suono del metronomo non trovato
settings-audio-metronome-unavailable-message = Il suono che hai scelto non è disponibile, quindi stiamo usando il clic predefinito.
settings-audio-metronome-choose-failed = Impossibile scegliere il suono del metronomo
settings-audio-metronome-load-failed = Impossibile caricare il suono del metronomo
settings-audio-metronome-restore-failed = Impossibile ripristinare il suono predefinito del metronomo
settings-audio-metronome-not-saved = Il suono del metronomo è cambiato, ma non è stato possibile salvare l’impostazione
settings-appearance-background-dialog = Scegli lo sfondo dell’area di lavoro
settings-appearance-font-dialog = Scegli il carattere dell’app
settings-appearance-theme-dialog = Scegli tema colori
settings-appearance-theme-too-large = Il file del tema colori supera 1 MB

## Color theme files

settings-theme-invalid = Tema colori non valido:
settings-theme-invalid-json = Il file non è un JSON valido: { $reason }
settings-theme-not-object = Il tema deve essere un oggetto JSON.
settings-theme-unknown-field = Campo sconosciuto "{ $field }".
settings-theme-missing-field = Manca "{ $field }".
settings-theme-colors-not-object = "colors" deve essere un oggetto di ruoli colore.
settings-theme-name-not-text = "name" deve essere un testo.
settings-theme-name-empty = "name" non può essere vuoto.
settings-theme-name-too-long = "name" deve avere al massimo { $maximum } caratteri.
settings-theme-brightness-invalid = "brightness" deve essere "light" o "dark".
settings-theme-missing-color = Manca il colore obbligatorio "{ $role }".
settings-theme-color-invalid = Il colore "{ $role }" deve essere scritto come "#RRGGBB" o "#RRGGBBAA".
settings-theme-unknown-color = Colore sconosciuto "{ $role }".
