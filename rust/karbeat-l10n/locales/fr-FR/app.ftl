## Startup

app-settings-reset-title = Paramètres réinitialisés
app-settings-reset-message = Les paramètres de { $file } n’ont pas pu être lus ({ $reason }). Les valeurs par défaut sont utilisées ; l’ancien fichier a été conservé sous { $backup }.

## Crash recovery

app-crash-recovery-unavailable = La récupération après plantage n’est pas disponible
app-crash-discard-failed = Impossible d’abandonner le projet récupéré
app-crash-report-export-failed = Impossible d’exporter le rapport
app-crash-report-saved = Rapport enregistré
app-crash-report-exported = Rapport de plantage exporté vers { $path }
app-crash-report-exported-with-log = Rapport de plantage exporté vers { $path }, avec son journal dans { $log }
app-crash-reports-delete-failed = Impossible de supprimer les rapports de plantage

## Timeline

app-timeline-loop-set-failed = Impossible de définir la boucle
app-timeline-loop-clear-failed = Impossible d’effacer la boucle
app-timeline-punch-set-failed = Impossible de définir la région de punch
app-timeline-punch-clear-failed = Impossible d’effacer la région de punch
app-timeline-rift-failed = Impossible d'ouvrir la faille temporelle
app-timeline-cue-add-failed = Impossible d’ajouter le repère
app-timeline-cue-remove-failed = Impossible de supprimer le repère
app-timeline-cue-edit-failed = Impossible de modifier le repère
app-timeline-bounce-failed = Impossible de faire le bounce de la boucle
app-timeline-bounced-title = Bounce vers une nouvelle source
app-timeline-bounced-message = La boucle se trouve maintenant dans la liste des sources.

## Background work

app-job-cancelled = La tâche en arrière-plan { $id } a été annulée.
app-job-failed = Échec de la tâche en arrière-plan
app-blocking-timeout-title = L’opération a expiré
app-blocking-timeout-message = « { $task } » ne s’est pas terminé en { $seconds } s et a été libéré ; il se poursuit en arrière-plan.
app-blocking-cancelled = « { $task } » a été annulé avant de commencer.
app-blocking-failed = Échec de l’opération

## Recording

app-recording-arm-failed = Impossible d’armer la piste
app-recording-input-on-title = Entrée audio activée
app-recording-input-on-message = L’entrée audio était désactivée, elle a donc été activée. Changez le périphérique d’entrée dans les Paramètres.
app-recording-nothing-title = Rien à enregistrer
app-recording-nothing-message = Sélectionnez une piste audio ou MIDI sur laquelle enregistrer.
app-recording-past-punch-message = La lecture a commencé après le punch out. Placez la tête de lecture avant ce point ou désactivez le punch in/out.
app-punch-no-region-title = Aucune région de punch
app-punch-no-region-message = Faites un clic droit sur la règle de la timeline pour définir où l’enregistrement commence et s’arrête.
app-recording-save-failed = Impossible d’enregistrer la prise
app-recordings-save-failed = Impossible d’enregistrer les prises

## Project

app-project-recover-failed = Impossible de récupérer le projet
app-project-audio-load-failed = Impossible de charger l’audio
app-project-source-delete-failed = Impossible de supprimer la source audio
app-project-source-replace-failed = Impossible de remplacer la source audio
app-project-pattern-delete-failed = Impossible de supprimer le pattern
app-project-midi-import-failed = Impossible d’importer le fichier MIDI
app-project-info-update-failed = Impossible de mettre à jour les informations du projet
app-project-undo-failed = Impossible d’annuler
app-project-redo-failed = Impossible de rétablir
app-project-refresh-failed = { $action } : échec de l’actualisation du projet
app-project-instrument-rename-failed = Impossible de renommer l’instrument
app-project-trim-failed = Impossible de rogner l’audio
app-project-envelope-edit-failed = Impossible de modifier l’enveloppe de la forme d’onde
app-project-saved-title = Projet enregistré
app-project-saved-message = Projet enregistré dans { $path }

## Automation targets

app-automation-missing-effect = Effet introuvable
app-automation-missing-instrument = Instrument introuvable
app-automation-track = Piste
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Autres

## Tracks

app-tracks-input-change-failed = Impossible de changer l’entrée de la piste
app-tracks-samples-audio-only = Les échantillons audio ne peuvent être déposés que sur des pistes audio
app-tracks-move-type-mismatch = Impossible de déplacer { $count ->
    [one] un clip
   *[other] des clips
} { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] d’automation
} vers une piste { $target ->
    [audio] audio
    [midi] MIDI
   *[automation] d’automation
}

## Mixer channel templates

app-mixer-template-save-failed = Impossible d’enregistrer le modèle de piste
app-mixer-template-saved = Modèle de piste enregistré dans { $path }
app-mixer-template-load-failed = Impossible de charger le modèle de piste
app-mixer-template-loaded = Modèle de piste chargé
app-mixer-template-skipped = Plugins indisponibles ignorés : { $plugins }
app-track-clone-failed = Impossible de cloner la piste
app-track-cloned = Piste clonée
app-track-clone-skipped = Plugins indisponibles ignorés : { $plugins }

## Menu bar

app-menu-project = Projet
app-menu-new-project = Nouveau projet
app-menu-open-project = Ouvrir un projet
app-menu-open-recent = Ouvrir un projet récent
app-menu-save-project = Enregistrer le projet
app-menu-save-as = Enregistrer sous...
app-menu-import = Importer…
app-menu-import-audio = Importer de l’audio
app-menu-import-midi = Importer un MIDI
app-menu-export-project = Exporter le projet
app-menu-settings = Paramètres
app-menu-quit = Quitter { -app-name }
app-menu-edit = Édition
app-menu-undo = Annuler
app-menu-redo = Rétablir
app-menu-view = Affichage
app-menu-zoom-in = Zoom avant
app-menu-zoom-out = Zoom arrière

## Updates

app-update-available = Nouvelle mise à jour { $version }
app-update-downloading = Téléchargement de la mise à jour… { $percent } %
app-update-installing = Installation de la mise à jour…
app-update-ready = Redémarrer pour mettre à jour
app-update-notification-title = Mise à jour disponible
app-update-notification-message = { -app-name } { $version } est disponible. Cliquez sur « Nouvelle mise à jour » en haut pour l’installer.
app-update-dialog-title = Mettre à jour vers { $version } ?
app-update-dialog-message = { -app-name } { $version } est disponible ; cette copie est la version { $current }. La mise à jour est téléchargée et installée, puis { -app-name } redémarre.
app-update-dialog-install = Télécharger et installer
app-update-dialog-later = Plus tard
app-update-dialog-release-page = Page de la version
app-update-dialog-installing = Installation de la mise à jour. Votre système peut vous demander votre mot de passe.
app-update-dialog-ready = { -app-name } { $version } est prêt. Redémarrez maintenant pour terminer la mise à jour.
app-update-dialog-restart = Redémarrer maintenant
app-update-dialog-failed = La mise à jour a échoué : { $reason }
app-update-dialog-unsupported = Cette copie de { -app-name } a été installée en tant que « { $package } » et ne peut pas se mettre à jour elle-même. Mettez-la à jour comme vous l’avez installée, ou téléchargez { $version } depuis la page de la version.
app-update-error-status = Le serveur de mise à jour a répondu avec le statut { $status }.
app-update-error-response = Le serveur de mise à jour a envoyé une réponse illisible.
app-update-error-no-package = La version ne contient pas de paquet « { $package } ».
app-update-error-no-checksum = La version ne contient pas de somme de contrôle pour { $file }.
app-update-error-checksum = Le fichier téléchargé est endommagé : sa somme de contrôle ne correspond pas.
app-update-error-download-size = Le téléchargement s’est arrêté avant la réception du fichier complet.
app-update-error-install = Le programme d’installation s’est arrêté avec le code de sortie { $code }.
app-update-error-cancelled = Le téléchargement a été annulé.
app-update-error-not-ready = La mise à jour n’est pas encore installée.
app-update-error-restart = Impossible de lancer la nouvelle version : { $reason }
app-tracks-group-edit-failed = Impossible de modifier le groupe de pistes
app-tracks-clone-other-lanes-title = Les clips restent sur leurs propres pistes
app-tracks-clone-other-lanes = Ces clips ont été copiés depuis plusieurs pistes et ne peuvent être collés que sur ces mêmes pistes. Cliquez sur l’une d’elles et collez à nouveau.
