## Export ranges

workspace-export-range-whole-song = Morceau entier
workspace-export-range-loop = Boucle

## Crash recovery

workspace-recovery-unclean-title = { -app-name } ne s’est pas fermé correctement
workspace-recovery-forced-title = La fermeture de { -app-name } a été forcée
workspace-recovery-reports-title = Rapports de plantage
workspace-recovery-reports-help = Les rapports de plantage restent sur cet ordinateur. Pour signaler un bug, exportez-en un et joignez-le.
workspace-recovery-nothing = Il n’y a plus rien à récupérer.
workspace-recovery-delete-reports = Supprimer les rapports
workspace-recovery-auto-saved = Votre travail non enregistré est toujours là
workspace-recovery-saved-from = « { $name } », { $time }
workspace-recovery-discard = Ne pas récupérer
workspace-recovery-recover = Récupérer
workspace-recovery-export-report = Exporter le rapport
workspace-recovery-export-dialog = Exporter le rapport de plantage

## Recent projects

workspace-recent-read-failed = Impossible de lire les projets récents
workspace-recent-empty = Aucun projet récent
workspace-recent-clear = Effacer la liste
workspace-recent-clear-failed = Impossible d’effacer la liste
workspace-recent-missing-title = Projet introuvable
workspace-recent-missing-message = « { $name } » n’existe plus. Voulez-vous le retirer des projets récents ?
workspace-recent-remove-failed = Impossible de retirer ce projet de la liste

## Unsaved changes

workspace-unsaved-title = Modifications non enregistrées
workspace-unsaved-message = Voulez-vous enregistrer les modifications de « { $name } » avant de fermer ? Sinon, elles seront perdues.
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
workspace-export-tail = Résonance de fin
workspace-export-tail-cut = Couper net
workspace-export-tail-leave = Laisser résonner
workspace-export-tail-wrap = Replacer au début
workspace-export-range = Plage
workspace-export-range-help = L’export démarre au milieu du morceau : les notes commencées avant la boucle ne s’entendent pas.
workspace-export-range-help-midi = L’export démarre au début de la boucle. Les notes qui en dépassent sont coupées à ses limites.
workspace-export-midi-help = Enregistre les notes, la pédale, le pitch bend, les CC et le tempo des pistes MIDI, mais pas les pistes audio.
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
workspace-sample-folder-dialog = Ajouter un dossier de samples
workspace-mixer-telemetry-unavailable = Les niveaux du mixeur ne sont pas disponibles
workspace-master-scope-unavailable = L’affichage de la sortie master n’est pas disponible
workspace-master-scope-waveform = Forme d’onde de la sortie master. Cliquez pour voir le spectre.
workspace-master-scope-spectrum = Spectre de la sortie master. Cliquez pour voir la forme d’onde.
workspace-loudness-unavailable = Mesure de loudness indisponible
workspace-loudness-tooltip = Loudness et crête du mix final. M : les 400 dernières ms, S : les 3 dernières secondes, I : depuis la dernière remise à zéro. Cliquez pour remettre I et la crête à zéro.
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
workspace-punch = Punch in/out : n’enregistre que dans la région de punch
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
workspace-tool-time-rift = Time Rift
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
workspace-tempo-automated-hint = Le tempo suit actuellement son automation. Vous modifiez ici le tempo du projet, utilisé quand l’automation est désactivée.
