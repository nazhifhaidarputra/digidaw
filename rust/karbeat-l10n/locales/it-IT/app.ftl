## Startup

app-settings-reset-title = Impostazioni ripristinate
app-settings-reset-message = Le impostazioni di { $file } non erano leggibili ({ $reason }), quindi siamo tornati a quelle predefinite. Il vecchio file è ancora lì, con il nome { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Il ripristino dopo un arresto anomalo non è disponibile
app-crash-discard-failed = Impossibile eliminare il progetto recuperato
app-crash-report-export-failed = Impossibile esportare il rapporto
app-crash-report-saved = Rapporto salvato
app-crash-report-exported = Rapporto di arresto anomalo esportato in { $path }
app-crash-report-exported-with-log = Rapporto di arresto anomalo esportato in { $path }, con il suo log in { $log }
app-crash-reports-delete-failed = Impossibile eliminare i rapporti di arresto anomalo

## Timeline

app-timeline-loop-set-failed = Impossibile impostare la regione di loop
app-timeline-loop-clear-failed = Impossibile cancellare la regione di loop
app-timeline-punch-set-failed = Impossibile impostare la regione di punch
app-timeline-punch-clear-failed = Impossibile cancellare la regione di punch
app-timeline-rift-failed = Impossibile aprire Time Rift
app-timeline-cue-add-failed = Impossibile aggiungere il marcatore
app-timeline-cue-remove-failed = Impossibile rimuovere il marcatore
app-timeline-cue-edit-failed = Impossibile modificare il marcatore
app-timeline-bounce-failed = Impossibile eseguire il bounce della regione di loop
app-timeline-bounced-title = Bounce completato
app-timeline-bounced-message = Trovi la regione di loop nell’elenco delle sorgenti.

## Background work

app-job-cancelled = L’attività in background { $id } è stata annullata.
app-job-failed = Qualcosa è andato storto in un’attività in background
app-blocking-timeout-title = Ci vuole più del previsto
app-blocking-timeout-message = «{ $task }» non è finita in { $seconds } s e continua in background. Intanto puoi continuare a lavorare.
app-blocking-cancelled = «{ $task }» è stata annullata prima di iniziare.
app-blocking-failed = Qualcosa è andato storto

## Recording

app-recording-arm-failed = Impossibile armare la traccia
app-recording-input-on-title = Ingresso audio attivato
app-recording-input-on-message = L’ingresso audio era spento, quindi lo abbiamo acceso. Puoi cambiare dispositivo nelle Impostazioni.
app-recording-nothing-title = Nessuna traccia da registrare
app-recording-nothing-message = Seleziona prima una traccia audio o MIDI.
app-recording-past-punch-message = La riproduzione è partita dopo il punch out. Sposta la testina prima di quel punto o disattiva il punch in/out.
app-punch-no-region-title = Nessuna regione di punch per ora
app-punch-no-region-message = Fai clic destro sul righello della timeline per piazzare il punch in e il punch out.
app-recording-save-failed = Impossibile salvare la registrazione
app-recordings-save-failed = Impossibile salvare le registrazioni

## Project

app-project-recover-failed = Impossibile recuperare il progetto
app-project-audio-load-failed = Impossibile caricare l’audio
app-project-source-delete-failed = Impossibile eliminare la sorgente audio
app-project-source-replace-failed = Impossibile sostituire la sorgente audio
app-project-pattern-delete-failed = Impossibile eliminare il pattern
app-project-midi-import-failed = Impossibile importare il file MIDI
app-project-info-update-failed = Impossibile aggiornare le informazioni del progetto
app-project-undo-failed = Impossibile annullare
app-project-redo-failed = Impossibile ripetere
app-project-refresh-failed = { $action }: impossibile aggiornare il progetto
app-project-instrument-rename-failed = Impossibile rinominare lo strumento
app-project-trim-failed = Impossibile tagliare l’audio
app-project-envelope-edit-failed = Impossibile modificare l’inviluppo della forma d’onda
app-project-saved-title = Progetto salvato
app-project-saved-message = Progetto salvato in { $path }

## Automation targets

app-automation-missing-effect = Effetto mancante
app-automation-missing-instrument = Strumento mancante
app-automation-track = Traccia
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Trasporto
app-automation-other-group = Altro

## Tracks

app-tracks-input-change-failed = Impossibile cambiare l’ingresso della traccia
app-tracks-samples-audio-only = I campioni si possono trascinare solo sulle tracce audio
app-tracks-move-type-mismatch = Impossibile spostare { $count ->
    [one] una clip
   *[other] clip
} { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] di automazione
} su una traccia { $target ->
    [audio] audio
    [midi] MIDI
   *[automation] di automazione
}

## Mixer channel templates

app-mixer-template-save-failed = Impossibile salvare il modello di canale
app-mixer-template-saved = Modello di canale salvato in { $path }
app-mixer-template-load-failed = Impossibile caricare il modello di canale
app-mixer-template-loaded = Modello di canale caricato
app-mixer-template-skipped = Alcuni plugin non sono disponibili e sono stati saltati: { $plugins }
app-track-clone-failed = Impossibile duplicare la traccia
app-track-cloned = Traccia duplicata
app-track-clone-skipped = Alcuni plugin non sono disponibili e sono stati saltati: { $plugins }

## Menu bar

app-menu-project = Progetto
app-menu-new-project = Nuovo progetto
app-menu-open-project = Apri progetto
app-menu-open-recent = Apri recenti
app-menu-save-project = Salva progetto
app-menu-save-as = Salva con nome...
app-menu-import = Importa…
app-menu-import-audio = Importa audio
app-menu-import-midi = Importa MIDI
app-menu-export-project = Esporta progetto
app-menu-settings = Impostazioni
app-menu-quit = Esci da { -app-name }
app-menu-edit = Modifica
app-menu-undo = Annulla
app-menu-redo = Ripeti
app-menu-view = Vista
app-menu-zoom-in = Ingrandisci
app-menu-zoom-out = Riduci

## Updates

app-update-available = Nuovo aggiornamento { $version }
app-update-downloading = Download dell’aggiornamento… { $percent }%
app-update-installing = Installazione dell’aggiornamento…
app-update-ready = Riavvia per aggiornare
app-update-notification-title = Aggiornamento disponibile
app-update-notification-message = È arrivato { -app-name } { $version }. Fai clic su «Nuovo aggiornamento» in alto per installarlo.
app-update-dialog-title = Aggiornare a { $version }?
app-update-dialog-message = { -app-name } { $version } è disponibile, tu stai usando la { $current }. Una volta scaricato e installato l’aggiornamento, { -app-name } si riavvierà.
app-update-dialog-install = Scarica e installa
app-update-dialog-later = Più tardi
app-update-dialog-release-page = Pagina della release
app-update-dialog-installing = Installazione dell’aggiornamento in corso. Il sistema potrebbe chiederti la password.
app-update-dialog-ready = { -app-name } { $version } è pronto. Riavvia per completare l’aggiornamento.
app-update-dialog-restart = Riavvia ora
app-update-dialog-failed = Aggiornamento non riuscito: { $reason }
app-update-dialog-unsupported = Questo { -app-name } è stato installato come «{ $package }» e non può aggiornarsi da solo. Aggiornalo come lo hai installato, oppure scarica { $version } dalla pagina della release.
app-update-error-status = Il server degli aggiornamenti ha risposto con lo stato { $status }.
app-update-error-response = La risposta del server degli aggiornamenti non è leggibile.
app-update-error-no-package = Questa release non ha un pacchetto «{ $package }».
app-update-error-no-checksum = Questa release non ha un checksum per { $file }.
app-update-error-checksum = Il checksum non corrisponde: il file scaricato è danneggiato.
app-update-error-download-size = Il download si è interrotto prima della fine.
app-update-error-install = Il programma di installazione si è fermato con il codice { $code }.
app-update-error-cancelled = Hai annullato il download.
app-update-error-not-ready = L’aggiornamento non è ancora installato.
app-update-error-restart = Impossibile avviare la nuova versione: { $reason }
app-tracks-group-edit-failed = Impossibile modificare il gruppo di tracce
app-tracks-clone-other-lanes-title = Queste clip vanno solo sulle loro tracce
app-tracks-clone-other-lanes = Hai copiato queste clip da più tracce, quindi puoi incollarle solo su quelle stesse tracce. Fai clic su una di esse e incolla di nuovo.
