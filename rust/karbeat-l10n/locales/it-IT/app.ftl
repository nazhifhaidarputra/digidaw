## Startup

app-settings-reset-title = Impostazioni ripristinate
app-settings-reset-message = Impossibile leggere le impostazioni in { $file } ({ $reason }). Vengono usati i valori predefiniti; il vecchio file è stato conservato come { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Il ripristino dopo un arresto anomalo non è disponibile
app-crash-discard-failed = Impossibile scartare il progetto recuperato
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
app-timeline-rift-failed = Impossibile aprire la frattura temporale
app-timeline-cue-add-failed = Impossibile aggiungere il marcatore
app-timeline-cue-remove-failed = Impossibile rimuovere il marcatore
app-timeline-cue-edit-failed = Impossibile modificare il marcatore
app-timeline-bounce-failed = Impossibile eseguire il bounce della regione di loop
app-timeline-bounced-title = Bounce in una nuova sorgente
app-timeline-bounced-message = La regione di loop ora è nell’elenco delle sorgenti.

## Background work

app-job-cancelled = L’attività in background { $id } è stata annullata.
app-job-failed = Attività in background non riuscita
app-blocking-timeout-title = Operazione scaduta
app-blocking-timeout-message = «{ $task }» non è terminata entro { $seconds } s ed è stata rilasciata; prosegue in background.
app-blocking-cancelled = «{ $task }» è stata annullata prima di iniziare.
app-blocking-failed = Operazione non riuscita

## Recording

app-recording-arm-failed = Impossibile armare la traccia
app-recording-input-on-title = Ingresso audio attivato
app-recording-input-on-message = L’ingresso audio era disattivato, quindi è stato attivato. Cambia il dispositivo di ingresso nelle Impostazioni.
app-recording-nothing-title = Niente da registrare
app-recording-nothing-message = Seleziona una traccia audio o MIDI su cui registrare.
app-recording-past-punch-message = La riproduzione è iniziata dopo il punch out. Sposta la testina prima di quel punto o disattiva il punch in/out.
app-punch-no-region-title = Nessuna regione di punch
app-punch-no-region-message = Fai clic con il tasto destro sul righello della timeline per impostare dove la registrazione inizia e finisce.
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
app-project-refresh-failed = { $action }: aggiornamento del progetto non riuscito
app-project-instrument-rename-failed = Impossibile rinominare lo strumento
app-project-trim-failed = Impossibile rifilare l’audio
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
app-tracks-samples-audio-only = I campioni audio possono essere rilasciati solo su tracce audio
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
app-mixer-template-skipped = Plugin non disponibili ignorati: { $plugins }
app-track-clone-failed = Impossibile clonare la traccia
app-track-cloned = Traccia clonata
app-track-clone-skipped = Plugin non disponibili ignorati: { $plugins }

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
app-update-notification-message = { -app-name } { $version } è disponibile. Fai clic su «Nuovo aggiornamento» in alto per installarlo.
app-update-dialog-title = Aggiornare a { $version }?
app-update-dialog-message = { -app-name } { $version } è disponibile; questa copia è la versione { $current }. L’aggiornamento viene scaricato e installato, poi { -app-name } si riavvia.
app-update-dialog-install = Scarica e installa
app-update-dialog-later = Più tardi
app-update-dialog-release-page = Pagina della release
app-update-dialog-installing = Installazione dell’aggiornamento in corso. Il sistema potrebbe chiederti la password.
app-update-dialog-ready = { -app-name } { $version } è pronto. Riavvia ora per completare l’aggiornamento.
app-update-dialog-restart = Riavvia ora
app-update-dialog-failed = L’aggiornamento non è riuscito: { $reason }
app-update-dialog-unsupported = Questa copia di { -app-name } è stata installata come «{ $package }» e non può aggiornarsi da sola. Aggiornala nello stesso modo in cui l’hai installata, oppure scarica { $version } dalla pagina della release.
app-update-error-status = Il server degli aggiornamenti ha risposto con lo stato { $status }.
app-update-error-response = Il server degli aggiornamenti ha inviato una risposta illeggibile.
app-update-error-no-package = La release non contiene un pacchetto «{ $package }».
app-update-error-no-checksum = La release non contiene un checksum per { $file }.
app-update-error-checksum = Il file scaricato è danneggiato: il checksum non corrisponde.
app-update-error-download-size = Il download si è interrotto prima di ricevere l’intero file.
app-update-error-install = Il programma di installazione si è fermato con il codice di uscita { $code }.
app-update-error-cancelled = Il download è stato annullato.
app-update-error-not-ready = L’aggiornamento non è ancora installato.
app-update-error-restart = Impossibile avviare la nuova versione: { $reason }
app-tracks-group-edit-failed = Impossibile modificare il gruppo di tracce
app-tracks-clone-other-lanes-title = Le clip restano sulle proprie tracce
app-tracks-clone-other-lanes = Queste clip sono state copiate da più tracce, quindi si possono incollare solo su quelle stesse tracce. Fai clic su una di esse e incolla di nuovo.
