## Export ranges

workspace-export-range-whole-song = Morceau entier
workspace-export-range-loop = Boucle

## Crash recovery

workspace-recovery-unclean-title = { -app-name } ne s’est pas fermé correctement
workspace-recovery-forced-title = { -app-name } a été fermé de force
workspace-recovery-reports-title = Rapports de plantage
workspace-recovery-reports-help = Les rapports de plantage restent sur cet ordinateur. Exportez-en un pour le partager lorsque vous signalez un bug.
workspace-recovery-nothing = Il n’y a plus rien à récupérer.
workspace-recovery-delete-reports = Supprimer les rapports
workspace-recovery-auto-saved = Le travail non enregistré a été sauvegardé automatiquement
workspace-recovery-saved-from = « { $name } » du { $time }
workspace-recovery-discard = Abandonner
workspace-recovery-recover = Récupérer
workspace-recovery-export-report = Exporter le rapport
workspace-recovery-export-dialog = Exporter le rapport de plantage

## Recent projects

workspace-recent-read-failed = Impossible de lire les projets récents
workspace-recent-empty = Aucun projet récent
workspace-recent-clear = Effacer les projets récents
workspace-recent-clear-failed = Impossible d’effacer les projets récents
workspace-recent-missing-title = Projet introuvable
workspace-recent-missing-message = « { $name } » n’existe plus. Le retirer d’Ouvrir un projet récent ?
workspace-recent-remove-failed = Impossible de retirer le projet récent

## Unsaved changes

workspace-unsaved-title = Modifications non enregistrées
workspace-unsaved-message = Enregistrer les modifications de « { $name } » avant de le fermer ? Les modifications non enregistrées seront perdues.
workspace-unsaved-discard = Ne pas enregistrer

## Export panel

workspace-export-title = Exporter le projet
workspace-export-choose-directory = Choisissez d’abord un dossier d’export.
workspace-export-failed = Échec de l’export
workspace-export-file-name = Nom du fichier
workspace-export-location = Emplacement d’export
workspace-export-select-directory = Choisir un dossier...
workspace-export-format = Format
workspace-export-sample-rate = Fréquence d’échantillonnage
workspace-export-bit-depth = Résolution / Débit
workspace-export-tail = Gestion de la fin
workspace-export-tail-cut = Couper le reste
workspace-export-tail-leave = Garder le reste
workspace-export-tail-wrap = Reporter le reste au début
workspace-export-range = Plage
workspace-export-range-help = L’export d’une boucle commence en cours de morceau : les notes commencées avant restent muettes.
workspace-export-range-help-midi = L’export d’une boucle commence au début de la boucle. Les notes qui dépassent ses limites y sont coupées.
workspace-export-midi-help = Enregistre les notes, la pédale, le pitch bend, les CC et le tempo des pistes MIDI. Les pistes audio sont ignorées.
workspace-export-open-folder = Ouvrir le dossier après l’export
workspace-export-rendering = Rendu : { $percent } %
workspace-export-cancel = Annuler l’export
workspace-export-start = Exporter l’audio

## Files

workspace-file-type-project = Projet Digidaw (.dgdaw)
workspace-file-type-karbeat-project = Projet Karbeat (.karbeat)
workspace-file-type-channel-template = Modèle de piste (.effch)
workspace-file-type-audio = Audio { $format } (.{ $extension })
workspace-file-export = Exporter
workspace-file-open-project = Ouvrir un projet
workspace-file-save-project = Enregistrer le projet
workspace-file-save-template = Enregistrer le modèle de piste
workspace-file-open-template = Charger un modèle de piste
workspace-saving-project = Enregistrement du projet...
workspace-loading-project = Chargement du projet...
workspace-creating-project = Création du projet...
workspace-untitled = Sans titre
workspace-sample-folder-dialog = Ajouter un dossier d’échantillons
workspace-mixer-telemetry-unavailable = Les mesures du mixeur ne sont pas disponibles
workspace-master-scope-unavailable = Affichage de sortie du master indisponible
workspace-master-scope-waveform = Forme d’onde de sortie du master. Cliquez pour afficher le spectre.
workspace-master-scope-spectrum = Spectre de sortie du master. Cliquez pour afficher la forme d’onde.
workspace-loudness-unavailable = Sonomètre indisponible
workspace-loudness-tooltip = Sonie et crête du mixage final. M : les 400 dernières ms, S : les 3 dernières secondes, I : depuis la dernière réinitialisation. Cliquez pour réinitialiser I et la crête.
workspace-loudness-peak = Crête

## Control panel

workspace-view-tracks = Pistes
workspace-view-piano-roll = Piano roll
workspace-view-mixer = Mixeur
workspace-view-source = Sources
workspace-transport-play = Lecture
workspace-transport-pause = Pause
workspace-transport-stop = Arrêt
workspace-transport-loop = Boucle
workspace-snap-to-grid = Aimanter à la grille
workspace-follow-playhead = Suivre la tête de lecture
workspace-metronome = Métronome
workspace-count-in = { $bars ->
    [0] Décompte avant l’enregistrement : désactivé
    [one] Décompte avant l’enregistrement : { $bars } mesure
   *[other] Décompte avant l’enregistrement : { $bars } mesures
}
workspace-punch = Punch in/out : enregistrer uniquement dans la région de punch
workspace-midi-keyboard = Clavier MIDI
workspace-tool-pan-select = Main/Sélection
workspace-tool-slice = Découpe
workspace-tool-cut = Couper
workspace-tool-draw = Dessin
workspace-tool-move = Déplacer
workspace-tool-delete = Supprimer
workspace-tool-range-select = Sélection de plage
workspace-tool-select = Sélection
workspace-tool-resize = Redimensionner
workspace-tool-time-rift = Faille temporelle
workspace-readout-signature = SIG
workspace-readout-bar = MES
workspace-readout-beat = TEMPS
workspace-readout-time = DURÉE
workspace-readout-count-in = DÉCOMPTE
workspace-dock-switch-view = Changer de vue
workspace-dock-pick-tool = Choisir un outil
workspace-dock-more = Plus de commandes

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = L’automation du tempo pilote le tempo. Les modifications règlent le tempo du projet, joué tant que l’automation est désactivée.
