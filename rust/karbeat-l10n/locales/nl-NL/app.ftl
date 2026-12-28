## Startup

app-settings-reset-title = Instellingen hersteld
app-settings-reset-message = De instellingen in { $file } waren niet te lezen ({ $reason }), dus gebruiken we de standaardinstellingen. Het oude bestand is bewaard als { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Crashherstel is niet beschikbaar
app-crash-discard-failed = Kan het herstelde project niet verwijderen
app-crash-report-export-failed = Kan het rapport niet exporteren
app-crash-report-saved = Rapport opgeslagen
app-crash-report-exported = Crashrapport geëxporteerd naar { $path }
app-crash-report-exported-with-log = Crashrapport geëxporteerd naar { $path }, met het logboek in { $log }
app-crash-reports-delete-failed = Kan crashrapporten niet verwijderen

## Timeline

app-timeline-loop-set-failed = Kan het loopgebied niet instellen
app-timeline-loop-clear-failed = Kan het loopgebied niet wissen
app-timeline-punch-set-failed = Kan het punchgebied niet instellen
app-timeline-punch-clear-failed = Kan het punchgebied niet wissen
app-timeline-rift-failed = Kan Time Rift niet openen
app-timeline-cue-add-failed = Kan de markering niet toevoegen
app-timeline-cue-remove-failed = Kan de markering niet verwijderen
app-timeline-cue-edit-failed = Kan de markering niet bewerken
app-timeline-bounce-failed = Kan het loopgebied niet bouncen
app-timeline-bounced-title = Loop gebounced
app-timeline-bounced-message = Je vindt het loopgebied in de bronnenlijst.

## Background work

app-job-cancelled = Achtergrondtaak { $id } is geannuleerd.
app-job-failed = Er ging iets mis bij een achtergrondtaak
app-blocking-timeout-title = Dit duurt langer dan verwacht
app-blocking-timeout-message = ‘{ $task }’ was na { $seconds } s nog niet klaar en gaat op de achtergrond verder. Je kunt gewoon doorwerken.
app-blocking-cancelled = ‘{ $task }’ is geannuleerd voordat het begon.
app-blocking-failed = Er ging iets mis

## Recording

app-recording-arm-failed = Kan de track niet opnamegereed maken
app-recording-input-on-title = Audio-invoer aan
app-recording-input-on-message = De audio-invoer stond uit, dus die hebben we aangezet. In Instellingen kun je een ander apparaat kiezen.
app-recording-nothing-title = Geen track om op te nemen
app-recording-nothing-message = Selecteer eerst een audio- of MIDI-track.
app-recording-past-punch-message = Het afspelen begon na de punch-out. Zet de afspeelkop ervoor of zet punch-in/out uit.
app-punch-no-region-title = Nog geen punchgebied
app-punch-no-region-message = Klik met rechts op de tijdlijnliniaal om de punch-in en punch-out te plaatsen.
app-recording-save-failed = Kan de opname niet opslaan
app-recordings-save-failed = Kan de opnamen niet opslaan

## Project

app-project-recover-failed = Kan het project niet herstellen
app-project-audio-load-failed = Kan audio niet laden
app-project-source-delete-failed = Kan de audiobron niet verwijderen
app-project-source-replace-failed = Kan de audiobron niet vervangen
app-project-pattern-delete-failed = Kan het patroon niet verwijderen
app-project-midi-import-failed = Kan het MIDI-bestand niet importeren
app-project-info-update-failed = Kan projectinformatie niet bijwerken
app-project-undo-failed = Kan niet ongedaan maken
app-project-redo-failed = Kan niet opnieuw doen
app-project-refresh-failed = { $action }: kan het project niet vernieuwen
app-project-instrument-rename-failed = Kan het instrument niet hernoemen
app-project-trim-failed = Kan de audio niet inkorten
app-project-envelope-edit-failed = Kan de golfvormenvelop niet bewerken
app-project-saved-title = Project opgeslagen
app-project-saved-message = Project opgeslagen in { $path }

## Automation targets

app-automation-missing-effect = Ontbrekend effect
app-automation-missing-instrument = Ontbrekend instrument
app-automation-track = Track
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Overig

## Tracks

app-tracks-input-change-failed = Kan de invoer van de track niet wijzigen
app-tracks-samples-audio-only = Samples kun je alleen op een audiotrack neerzetten
app-tracks-move-type-mismatch = { $source ->
    [audio] Audio
    [midi] MIDI-
   *[automation] Automatiserings
}{ $count ->
    [one] clip kan
   *[other] clips kunnen
} niet naar een { $target ->
    [audio] audiotrack
    [midi] MIDI-track
   *[automation] automatiseringstrack
} worden verplaatst

## Mixer channel templates

app-mixer-template-save-failed = Kan het kanaalsjabloon niet opslaan
app-mixer-template-saved = Kanaalsjabloon opgeslagen in { $path }
app-mixer-template-load-failed = Kan het kanaalsjabloon niet laden
app-mixer-template-loaded = Kanaalsjabloon geladen
app-mixer-template-skipped = Sommige plug-ins zijn niet beschikbaar en zijn overgeslagen: { $plugins }
app-track-clone-failed = Kan de track niet dupliceren
app-track-cloned = Track gedupliceerd
app-track-clone-skipped = Sommige plug-ins zijn niet beschikbaar en zijn overgeslagen: { $plugins }

## Menu bar

app-menu-project = Project
app-menu-new-project = Nieuw project
app-menu-open-project = Project openen
app-menu-open-recent = Recent openen
app-menu-save-project = Project opslaan
app-menu-save-as = Opslaan als...
app-menu-import = Importeren…
app-menu-import-audio = Audio importeren
app-menu-import-midi = MIDI importeren
app-menu-export-project = Project exporteren
app-menu-settings = Instellingen
app-menu-quit = { -app-name } afsluiten
app-menu-edit = Bewerken
app-menu-undo = Ongedaan maken
app-menu-redo = Opnieuw
app-menu-view = Beeld
app-menu-zoom-in = Inzoomen
app-menu-zoom-out = Uitzoomen

## Updates

app-update-available = Nieuwe update { $version }
app-update-downloading = Update downloaden… { $percent }%
app-update-installing = Update installeren…
app-update-ready = Herstarten om bij te werken
app-update-notification-title = Update beschikbaar
app-update-notification-message = { -app-name } { $version } is er. Klik bovenaan op ‘Nieuwe update’ om te installeren.
app-update-dialog-title = Bijwerken naar { $version }?
app-update-dialog-message = { -app-name } { $version } is beschikbaar, jij gebruikt nu { $current }. Zodra de update is gedownload en geïnstalleerd, start { -app-name } opnieuw op.
app-update-dialog-install = Downloaden en installeren
app-update-dialog-later = Later
app-update-dialog-release-page = Releasepagina
app-update-dialog-installing = De update wordt geïnstalleerd. Misschien vraagt je systeem om je wachtwoord.
app-update-dialog-ready = { -app-name } { $version } staat klaar. Herstart om de update af te ronden.
app-update-dialog-restart = Nu herstarten
app-update-dialog-failed = Het bijwerken is niet gelukt: { $reason }
app-update-dialog-unsupported = Deze { -app-name } is geïnstalleerd als ‘{ $package }’ en kan zichzelf niet bijwerken. Werk de app bij zoals je hem hebt geïnstalleerd, of download { $version } van de releasepagina.
app-update-error-status = De updateserver antwoordde met status { $status }.
app-update-error-response = Het antwoord van de updateserver was niet te lezen.
app-update-error-no-package = Voor deze release is er geen ‘{ $package }’-pakket.
app-update-error-no-checksum = Bij deze release zit geen controlesom voor { $file }.
app-update-error-checksum = De controlesom klopt niet: het gedownloade bestand is beschadigd.
app-update-error-download-size = De download is voortijdig gestopt.
app-update-error-install = Het installatieprogramma stopte met code { $code }.
app-update-error-cancelled = Je hebt de download geannuleerd.
app-update-error-not-ready = De update is nog niet geïnstalleerd.
app-update-error-restart = Kan de nieuwe versie niet starten: { $reason }
app-tracks-group-edit-failed = Kan de trackgroep niet wijzigen
app-tracks-clone-other-lanes-title = Deze clips horen bij hun eigen tracks
app-tracks-clone-other-lanes = Je hebt deze clips van meerdere tracks gekopieerd, dus je kunt ze alleen op diezelfde tracks plakken. Klik op een ervan en plak opnieuw.
