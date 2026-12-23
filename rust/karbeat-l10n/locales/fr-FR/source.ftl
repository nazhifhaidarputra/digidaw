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
}. Le fichier est à { $bpm } BPM ; le tempo du projet reste inchangé.
source-rename = Renommer { $plugin }
source-instrument-name = Nom de l’instrument
source-empty-shows = Vide affiche { $plugin }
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
source-attack = Attaque { $time }
source-decay = Déclin { $time }
source-sustain = Maintien { $sustain } %
source-release = Relâchement { $time }
source-loop-crossfade = Fondu enchaîné de boucle { $time }
source-points = Points { $count }
source-audio-edit = Édition audio
source-pitch = Hauteur
source-fine = Fin
source-keep-the-voice-character-when = Conserver le caractère de la voix en changeant la hauteur
source-tempo = Tempo
source-detect-tempo = Détecter le tempo
source-tempo-range-hint = Choisissez la plage de BPM à rechercher.
source-set-tempo = Définir le tempo
source-set-tempo-hint = Saisissez le tempo auquel l'audio a été enregistré. Il remplace le tempo et les temps détectés.
source-tempo-invalid = Saisissez un tempo de 20 à 400 BPM
source-replace-audio = Remplacer l'audio
source-fit-to-tempo = Caler sur le tempo
source-beat-by-beat = Temps par temps
source-put-in-timeline = Placer dans la timeline
source-format-value = { $rate } Hz / { $channels } can.
source-duration = Durée
source-duration-value = { $seconds } s
source-path = Chemin
source-trim-start = Rogner le début
source-trim-end = Rogner la fin
source-plays-seconds = Joue { $seconds } s
source-mode-resampled = Rééchantillonné
source-mode-stretch = Étiré
source-mode-default-hint = Joue à sa propre vitesse
source-mode-resampled-hint = Suit le tempo, la hauteur varie avec lui
source-mode-stretch-hint = Suit le tempo, garde sa hauteur
source-normalize = Normaliser
source-invert = Inverser la phase
source-reverse = Inverser le sens
source-realtime = Temps réel
source-realtime-on-hint = La hauteur et le tempo passent par un étirement en temps réel ; désactivez pour les calculer hors ligne en pleine qualité
source-realtime-off-hint = La hauteur et le tempo sont calculés hors ligne ; activez pour les étirer pendant la lecture
source-formants = Formants
source-tempo-detected = { $bpm } BPM · stable à { $steady } %
source-tempo-set = { $bpm } BPM
source-tempo-unknown = Tempo inconnu
source-rendering = Rendu…
source-fitted-beats = Calé temps par temps
source-fitted-tempo = Calé sur le tempo du projet
source-follows-tempo-live = Suit le tempo du projet en temps réel
source-warp-needs-tempo = Détectez d’abord le tempo
source-warp-needs-offline = Le calage temps par temps nécessite un étirement hors ligne
source-warp-hint = Étirer temps par temps pour que chaque temps tombe sur la grille
source-delete-clip-count = { $count ->
    [0] Aucun clip de la timeline ne l’utilise.
    [one] 1 clip qui la joue sera retiré de la timeline.
   *[other] { $count } clips qui la jouent seront retirés de la timeline.
}
source-delete-removed = « { $name } » sera retiré du projet. { $clips }
source-delete-audio-kept = Le fichier audio sur le disque n’est pas supprimé, et vous pouvez annuler cette action.
source-delete-undo = Vous pouvez annuler cette action.
source-instruments-generators = Instruments / Générateurs
source-instruments = Instruments
source-no-instruments = Aucun instrument.
source-audio-clips = Clips audio
source-no-audio-files = Aucun fichier audio.
source-audio-subtitle = ID : { $id } | { $rate } Hz
source-audio-load-failed = Erreur de chargement des sources audio : { $error }
source-patterns = Patterns
source-no-patterns = Aucun pattern.
source-pattern-subtitle = ID : { $id } | { $name }
source-choose-audio = Choisir un fichier audio
source-choose-midi = Choisir un fichier MIDI
