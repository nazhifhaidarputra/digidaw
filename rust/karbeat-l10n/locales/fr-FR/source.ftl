source-could-not-select-audio = Impossible de sélectionner l’audio
source-loading-audio = Chargement de l’audio...
source-could-not-select-midi = Impossible de sélectionner un fichier MIDI
source-importing-midi = Importation du MIDI...
source-midi-imported-title = Fichier MIDI importé
source-midi-imported = { $tracks ->
    [one] 1 piste de sampler ajoutée
   *[other] { $tracks } pistes de sampler ajoutées
} avec { $notes ->
    [one] 1 note
   *[other] { $notes } notes
}.
source-midi-imported-with-tempo = { $tracks ->
    [one] 1 piste de sampler ajoutée
   *[other] { $tracks } pistes de sampler ajoutées
} avec { $notes ->
    [one] 1 note
   *[other] { $notes } notes
}. Le fichier est à { $bpm } BPM, mais le tempo de votre projet n’a pas changé.
source-rename = Renommer { $plugin }
source-instrument-name = Nom de l’instrument
source-empty-shows = Laissez vide pour afficher { $plugin }
source-rename-pattern = Renommer le pattern
source-new-pattern-name = Nouveau nom du pattern
source-delete-audio-source = Supprimer la source audio ?
source-delete-pattern = Supprimer le pattern ?
source-error = Erreur : { $error }
source-preview = Pré-écoute
source-stop = Arrêt
source-trim-start-s = Rognage du début (s)
source-trim-end-s = Rognage de la fin (s)
source-reset-trim = Réinitialiser le rognage
source-attack = Attack { $time }
source-decay = Decay { $time }
source-sustain = Sustain { $sustain } %
source-release = Release { $time }
source-loop-crossfade = Fondu enchaîné de boucle { $time }
source-points = Points { $count }
source-audio-edit = Édition audio
source-pitch = Hauteur
source-fine = Fin
source-keep-the-voice-character-when = Garder une voix naturelle en changeant la hauteur
source-tempo = Tempo
source-detect-tempo = Détecter le tempo
source-tempo-range-hint = Choisissez la plage de BPM dans laquelle chercher.
source-set-tempo = Définir le tempo
source-set-tempo-hint = Indiquez le tempo de l’enregistrement. Il remplace le tempo et les temps détectés.
source-tempo-invalid = Indiquez un tempo entre 20 et 400 BPM
source-replace-audio = Remplacer l’audio
source-fit-to-tempo = Caler sur le tempo
source-beat-by-beat = Temps par temps
source-put-in-timeline = Placer dans la timeline
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Durée
source-duration-value = { $seconds } s
source-path = Emplacement
source-trim-start = Rogner le début
source-trim-end = Rogner la fin
source-plays-seconds = Joue { $seconds } s
source-mode-resampled = Rééchantillonné
source-mode-stretch = Étiré
source-mode-default-hint = Joue à sa vitesse d’origine
source-mode-resampled-hint = Suit le tempo, la hauteur change aussi
source-mode-stretch-hint = Suit le tempo, la hauteur ne change pas
source-normalize = Normaliser
source-invert = Inverser la phase
source-reverse = Lire à l’envers
source-realtime = Temps réel
source-realtime-on-hint = La hauteur et le tempo sont modifiés pendant la lecture. Désactivez pour les calculer à l’avance, en qualité maximale.
source-realtime-off-hint = La hauteur et le tempo sont calculés à l’avance, en qualité maximale. Activez pour les modifier pendant la lecture.
source-formants = Formants
source-tempo-detected = { $bpm } BPM · stable à { $steady } %
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo inconnu
source-rendering = Rendu…
source-fitted-beats = Calé temps par temps
source-fitted-tempo = Calé sur le tempo du projet
source-follows-tempo-live = Suit le tempo du projet en temps réel
source-warp-needs-tempo = Détectez d’abord le tempo
source-warp-needs-offline = Désactivez Temps réel pour caler temps par temps
source-warp-hint = Étire l’audio pour que chaque temps tombe sur la grille
source-delete-clip-count = { $count ->
    [0] Aucun clip de la timeline ne l’utilise.
    [one] 1 clip qui l’utilise disparaîtra aussi de la timeline.
   *[other] { $count } clips qui l’utilisent disparaîtront aussi de la timeline.
}
source-delete-removed = « { $name } » sera retiré du projet. { $clips }
source-delete-audio-kept = Le fichier audio reste sur votre disque, et vous pouvez annuler cette action.
source-delete-undo = Vous pouvez annuler cette action.
source-instruments-generators = Instruments / Générateurs
source-instruments = Instruments
source-no-instruments = Aucun instrument pour l’instant.
source-audio-clips = Clips audio
source-no-audio-files = Aucun fichier audio pour l’instant.
source-audio-subtitle = ID : { $id } | { $rate } Hz
source-audio-load-failed = Impossible de charger les sources audio : { $error }
source-patterns = Patterns
source-no-patterns = Aucun pattern pour l’instant.
source-pattern-subtitle = ID : { $id } | { $name }
source-choose-audio = Choisir un fichier audio
source-choose-midi = Choisir un fichier MIDI
