piano-roll-notes-action-failed = { $action ->
    [quantize] Impossible de quantifier les notes
    [legato] Impossible d’appliquer le legato aux notes
    [humanize] Impossible d’humaniser les notes
    [chop] Impossible de découper les notes
    [slice] Impossible de couper la note
    [transpose] Impossible de transposer les notes
    [stretch] Impossible d’étirer les notes
    [shift] Impossible de décaler les notes
    [draw] Impossible de dessiner les notes
    [duplicate] Impossible de dupliquer les notes
   *[edit] Impossible de modifier les notes
}
piano-roll-choose-generator = Choisissez un générateur pour jouer ce pattern
piano-roll-transport-failed = { $action ->
    [play] Impossible de lire le pattern
    [stop] Impossible d’arrêter le pattern
    [seek] Impossible de déplacer la tête de lecture du pattern
   *[loop] Impossible de définir la boucle
}
piano-roll-this-pattern-has-no-notes = Ce pattern ne contient aucune note.
piano-roll-velocity = Vélocité
piano-roll-pitch = Hauteur
piano-roll-pan = Panoramique
piano-roll-pattern-loop = Boucle du pattern
piano-roll-clear-loop-region = Effacer la boucle
piano-roll-select-region-tool = Outil Sélection de zone
piano-roll-quantize = Quantifier
piano-roll-quantize-start-times = Quantifier les débuts
piano-roll-legato = Legato
piano-roll-humanize = Humaniser
piano-roll-chop-into-steps = Découper en pas
piano-roll-stretch = Étirer
piano-roll-longer-1-25 = Plus long ×1,25
piano-roll-longer-1-5 = Plus long ×1,5
piano-roll-longer-2 = Plus long ×2
piano-roll-shorter-0-75 = Plus court ×0,75
piano-roll-shorter-0-5 = Plus court ×0,5
piano-roll-transpose = Transposer
piano-roll-up-a-semitone = Monter d’un demi-ton
piano-roll-down-a-semitone = Descendre d’un demi-ton
piano-roll-up-an-octave = Monter d’une octave
piano-roll-down-an-octave = Descendre d’une octave
piano-roll-shift-in-time = Décaler dans le temps
piano-roll-left-one-step = D’un pas vers la gauche
piano-roll-right-one-step = D’un pas vers la droite
piano-roll-note-properties = Propriétés des notes…
piano-roll-copy = Copier
piano-roll-cut = Couper
piano-roll-paste = Coller
piano-roll-more = Plus…
piano-roll-keyboard = Clavier
piano-roll-note-parameters = Paramètres des notes
piano-roll-stop-and-rewind = Arrêter et revenir au début
piano-roll-switch-pattern = Changer de pattern
piano-roll-grab-alt-1 = Saisir (Alt+1)
piano-roll-draw-stamps-the-last-selection = Dessin : tamponne la dernière sélection (Alt+2)
piano-roll-delete-alt-3 = Supprimer (Alt+3)
piano-roll-select-alt-4 = Sélection (Alt+4)
piano-roll-select-region-drag-the-ruler = Sélection de zone : faites glisser la règle pour boucler (Alt+5)
piano-roll-slice-alt-6 = Découpe (Alt+6)
piano-roll-stretch-selected-notes-alt-9 = Étirer les notes sélectionnées (Alt+9)
piano-roll-pan-alt-7 = Main (Alt+7)
piano-roll-zoom-alt-8 = Zoom (Alt+8)
piano-roll-zoom-in = Zoom avant
piano-roll-zoom-out = Zoom arrière
piano-roll-shorter-note-rows-alt-scroll = Lignes de notes moins hautes (Alt+molette)
piano-roll-taller-note-rows-alt-scroll = Lignes de notes plus hautes (Alt+molette)
piano-roll-note-tools-quantize-legato-chop = Outils de notes : quantifier, legato, découper, transposer…
piano-roll-snap-step-for-drawing-and = Pas d’aimantation pour dessiner et déplacer les notes
piano-roll-grid = Grille
piano-roll-param-draw-hint = Faites glisser sur la ligne pour dessiner des valeurs.
piano-roll-param-draw-selection = Le dessin modifie les { $count } notes sélectionnées.
piano-roll-mixed = Mixte
piano-roll-note-properties-title = Propriétés des notes
piano-roll-note-properties-count = Propriétés des notes · { $count } notes
piano-roll-all-notes = Toutes les notes
piano-roll-notes-count = { $count ->
    [one] { $count } note
   *[other] { $count } notes
}
piano-roll-midi-controller = CONTRÔLEUR MIDI
piano-roll-octave-key = Octave { $octave } · Tonalité { $key }
piano-roll-octave = OCTAVE
piano-roll-range = ÉTENDUE
piano-roll-follow-track = Suivre la piste
piano-roll-follow-track-help = Ce que jouent les touches. « Suivre la piste » joue les pistes MIDI armées ou, à défaut, la piste sélectionnée.
piano-roll-pitch-wheel = PITCH
piano-roll-mod-wheel = MOD
piano-roll-sustain = SUSTAIN
piano-roll-sustain-help = Pédale de sustain. Cliquez pour la garder enfoncée, ou maintenez Tab pendant que vous jouez.
piano-roll-knob-choose = Choisissez le contrôleur que ce bouton déplace
piano-roll-keyboard-resize = Faites glisser pour redimensionner
piano-roll-key = TONALITÉ
piano-roll-no-pattern-selected = Aucun pattern sélectionné
piano-roll-no-patterns = Aucun pattern disponible
piano-roll-choose-pattern = Choisir un pattern
piano-roll-pattern-not-found = Pattern introuvable
piano-roll-pause = Pause (Espace)
piano-roll-play = Lire le pattern (Espace)
piano-roll-grid-label = Grille{" "}
piano-roll-step-label = Pas{" "}
piano-roll-generator-label = Générateur :{" "}
piano-roll-open-plugin-unavailable = Choisissez un générateur de type plugin pour ouvrir son écran
piano-roll-open-plugin = Ouvrir l’écran du plugin
piano-roll-scale-label = Gamme{" "}
piano-roll-scale-key = Tonique de la gamme
piano-roll-scale-choose = Gamme dont la grille ombre les notes
piano-roll-scale-show = Afficher les notes de la gamme sur la grille
piano-roll-scale-hide = Masquer les notes de la gamme sur la grille
piano-roll-scale-change-failed = Impossible de changer la gamme
piano-roll-scale-major = Majeure
piano-roll-scale-natural-minor = Mineure naturelle
piano-roll-scale-harmonic-minor = Mineure harmonique
piano-roll-scale-melodic-minor = Mineure mélodique
piano-roll-scale-major-pentatonic = Pentatonique majeure
piano-roll-scale-minor-pentatonic = Pentatonique mineure
piano-roll-scale-blues = Blues
piano-roll-scale-dorian = Dorienne
piano-roll-scale-phrygian = Phrygienne
piano-roll-scale-lydian = Lydienne
piano-roll-scale-mixolydian = Mixolydienne
piano-roll-scale-locrian = Locrienne
piano-roll-scale-phrygian-dominant = Phrygienne dominante
piano-roll-scale-arabian = Arabe (double harmonique)
piano-roll-scale-persian = Persane
piano-roll-scale-hungarian-minor = Mineure hongroise
piano-roll-scale-indian-todi = Indienne (Todi)
piano-roll-scale-indian-purvi = Indienne (Purvi)
piano-roll-scale-hirajoshi = Hirajoshi
piano-roll-scale-in-sen = In-Sen
piano-roll-scale-whole-tone = Par tons
piano-roll-scale-diminished = Diminuée
piano-roll-scale-chromatic = Chromatique

## Controller lanes: sustain pedal, pitch bend, and MIDI control changes

piano-roll-controllers = Contrôleurs
piano-roll-controller-choose = Choisissez le contrôleur à dessiner
piano-roll-controller-pitch-bend = Pitch bend
piano-roll-controller-modulation = Modulation
piano-roll-controller-volume = Volume
piano-roll-controller-expression = Expression
piano-roll-controller-sustain = Pédale de sustain
piano-roll-controller-sostenuto = Pédale sostenuto
piano-roll-controller-soft = Pédale douce
piano-roll-controller-brightness = Brillance
piano-roll-controller-number = CC { $number }
piano-roll-controller-named = { $name } · CC { $number }
piano-roll-controller-other = Autre contrôleur…
piano-roll-controller-ramp = Les valeurs dessinées évoluent progressivement. Cliquez pour dessiner des paliers.
piano-roll-controller-hold = Les valeurs dessinées restent en paliers. Cliquez pour dessiner des rampes progressives.
piano-roll-controller-draw-hint = Faites glisser pour dessiner, avec le bouton droit pour effacer. Maintenez Maj pour une ligne droite.
piano-roll-controller-pedal-hint = Faites glisser pour enfoncer la pédale, avec le bouton droit pour la relâcher.
piano-roll-controller-clear = Vider cette piste
piano-roll-controller-number-title = Choisissez un contrôleur MIDI
piano-roll-controller-number-label = Numéro de contrôleur (0–{ $max })
piano-roll-controller-edit-failed = Impossible de modifier la piste du contrôleur
