## Language

settings-language-title = Langue
settings-language-field = Langue de l’application
settings-language-system = Langue du système ({ $language })
settings-language-help = Change la langue des menus, des boîtes de dialogue et des messages. Les plugins gardent les noms de leurs paramètres.
settings-language-change-title = Changer de langue ?
settings-language-change-warning = Vous allez changer la langue de l’application. Repérez bien où se trouve ce menu, histoire de ne pas être « lost in translation ». Voulez-vous vraiment changer de langue ?
settings-language-change-confirm = Changer de langue
settings-language-change-failed = Impossible de changer de langue
settings-language-load-failed = Impossible de charger les paramètres de langue

## Settings screen

settings-title = Paramètres
settings-close = Fermer les paramètres
settings-page-placeholder = Cette page n’est pas encore disponible.
settings-menu-general = Général
settings-menu-general-description = Historique d’annulation, enregistrement automatique, dossiers et autres réglages courants.
settings-menu-host-devices = Hôte et périphériques
settings-menu-host-devices-description = Choisissez l’hôte audio, les périphériques de lecture et d’enregistrement, et les contrôleurs MIDI.
settings-menu-project = Projet
settings-menu-project-description = Modifiez les informations enregistrées avec ce projet.
settings-menu-appearance = Apparence
settings-menu-appearance-description = Changez le thème, les couleurs, l’arrière-plan et la police.
settings-menu-audio = Audio
settings-menu-audio-description = Réglez la fréquence d’échantillonnage DSP, la taille de bloc et le son du métronome.
settings-menu-key-bindings = Raccourcis clavier
settings-menu-key-bindings-description = Consultez et modifiez les raccourcis clavier.
settings-menu-plugins = Plugins
settings-menu-plugins-description = Trouvez vos plugins tiers et choisissez les dossiers à analyser.
settings-menu-logs = Journaux
settings-menu-logs-description = Consultez les journaux récents et choisissez ce qui est enregistré.
settings-menu-info = Infos
settings-menu-info-description = Vérifiez votre version, videz le cache ou signalez un bug.

## General

settings-general-history-limit = Limite de l’historique d’annulation
settings-general-history-entries = { $count ->
    [one] { $count } entrée
   *[other] { $count } entrées
}
settings-general-history-help = Une limite plus basse consomme moins de mémoire. Si vous la réduisez, les étapes les plus anciennes disparaissent aussitôt. Désactivé vide tout l’historique, y compris les actions à rétablir.
settings-general-auto-save = Enregistrement automatique
settings-general-auto-save-enable = Activer l’enregistrement automatique
settings-general-auto-save-interval = Enregistrer automatiquement toutes les
settings-general-auto-save-help = Garde une copie de secours de vos modifications non enregistrées, sans jamais toucher à votre fichier de projet. En cas de plantage, vous pourrez la récupérer au prochain lancement de { -app-name }.
settings-general-interval-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
settings-general-folders = Dossiers
settings-general-project-folder = Dossier de projet par défaut
settings-general-project-folder-unset = Non défini. Le système choisit où commencer quand vous ouvrez ou enregistrez un projet.
settings-general-project-folder-choose = Choisir le dossier de projet par défaut
settings-general-export-folder = Dossier d’export par défaut
settings-general-export-folder-unset = Non défini. Vous choisissez un dossier à chaque export.
settings-general-export-folder-choose = Choisir le dossier d’export par défaut
settings-general-folder-missing = Ce dossier n’existe plus et n’est donc pas utilisé.
settings-general-recent-projects = Projets récents
settings-general-recent-projects-show = Afficher les projets récents
settings-general-recent-projects-help = Affiche les derniers projets ouverts dans le menu Projet, sous Ouvrir un projet récent. Si vous les masquez, la liste est conservée.
settings-general-load-failed = Impossible de charger les paramètres
settings-general-history-apply-failed = Impossible d’appliquer la limite d’historique
settings-general-history-update-failed = Impossible de modifier la limite d’historique
settings-general-history-not-saved = La nouvelle limite est active, mais n’a pas pu être enregistrée
settings-general-auto-save-load-failed = Impossible de charger les paramètres d’enregistrement automatique
settings-general-auto-save-apply-failed = Impossible d’appliquer les paramètres d’enregistrement automatique
settings-general-auto-save-update-failed = Impossible de modifier l’enregistrement automatique
settings-general-auto-save-not-saved = L’enregistrement automatique est modifié, mais le réglage n’a pas pu être enregistré
settings-general-folder-choose-failed = Impossible de choisir un dossier
settings-general-folder-save-failed = Impossible d’enregistrer le dossier
settings-general-recent-projects-save-failed = Impossible d’enregistrer le paramètre des projets récents

## Audio

settings-audio-description = Ces réglages concernent le traitement audio de l’application. Le flux du périphérique ci-dessous est affiché à titre indicatif, et ses valeurs peuvent être différentes sans problème.
settings-audio-sample-rate = Fréquence d’échantillonnage DSP
settings-audio-hertz = { $value } Hz
settings-audio-block-size = Taille de bloc DSP
settings-audio-frames = { $count ->
    [one] { $count } échantillon
   *[other] { $count } échantillons
}
settings-audio-block-latency = Un bloc DSP dure environ { $milliseconds } ms. Des blocs plus petits réduisent la latence, mais sollicitent davantage le processeur.
settings-audio-applying = Application…
settings-audio-revert = Rétablir
settings-audio-metronome = Son du métronome
settings-audio-metronome-default = Clic par défaut
settings-audio-metronome-choose = Choisir un son
settings-audio-metronome-use-default = Revenir au son par défaut
settings-audio-metronome-help = Votre son est joué une octave plus haut sur le premier temps, et tel quel sur les autres. Chaque temps coupe le son du précédent.
settings-audio-device-stream = Flux du périphérique (lecture seule)
settings-audio-device-stream-starting = Démarrage du flux du périphérique…
settings-audio-device-output = Sortie : { $device }
settings-audio-device-sample-rate = Fréquence du périphérique : { $value } Hz
settings-audio-device-buffer = Tampon du périphérique : { $count } échantillons
settings-audio-device-channels = Canaux : { $count }
settings-audio-reset-title = Paramètres DSP réinitialisés
settings-audio-reset-message = Les valeurs DSP enregistrées ne sont pas prises en charge, nous sommes donc revenus aux valeurs par défaut.
settings-audio-initialize-failed = Impossible d’initialiser les paramètres DSP
settings-audio-apply-failed = Impossible d’appliquer les paramètres DSP
settings-audio-not-saved = Les paramètres DSP sont actifs, mais n’ont pas pu être enregistrés

## Host & Devices

settings-host-description = Choisissez où écouter l’audio et avec quel périphérique enregistrer sur les pistes audio.
settings-host-audio-host = Hôte audio
settings-host-system-default = Par défaut du système
settings-host-output-device = Périphérique de sortie
settings-host-system-default-output = Sortie par défaut du système
settings-host-current-default = { $device } (défaut actuel)
settings-host-audio-input = Entrée audio
settings-host-input-enable = Activer l’entrée audio
settings-host-input-help = Permet d’enregistrer et d’écouter le périphérique d’entrée sur les pistes audio. S’active tout seul quand vous armez une piste.
settings-host-input-device = Périphérique d’entrée
settings-host-system-default-input = Entrée par défaut du système
settings-host-input-retry = Rechercher à nouveau les entrées
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } canaux
settings-host-retry = Rechercher à nouveau les périphériques
settings-host-fallback-active = { $reason } La lecture passe pour l’instant par la sortie par défaut du système.
settings-host-active-stream = Flux du périphérique actif
settings-host-active-stream-summary = { $rate } Hz · { $frames } échantillons · { $channels } canaux
settings-host-output-load-failed = Impossible de charger les paramètres de sortie
settings-host-input-load-failed = Impossible de charger les paramètres d’entrée
settings-host-discover-hosts-failed = Impossible de détecter les hôtes audio
settings-host-saved-host-unavailable = L’hôte audio choisi n’est pas disponible.
settings-host-saved-output-unavailable = Le périphérique de sortie choisi n’est pas disponible.
settings-host-output-fallback-title = Changement de sortie audio
settings-host-output-fallback-message = { $reason } Nous utilisons la sortie par défaut du système à la place.
settings-host-output-replaced-title = Lecture sur un autre périphérique
settings-host-output-replaced-message = La sortie choisie n’est pas disponible, la lecture passe donc par { $device }.
settings-host-output-replaced-reason = Raison : { $reason }
settings-host-output-replaced-retry = Réessayer la sortie choisie
settings-host-output-replaced-retry-failed = Impossible de passer à la sortie choisie
settings-host-input-enabled-not-saved = L’entrée audio est activée, mais le réglage n’a pas pu être enregistré
settings-host-input-fallback-title = Changement d’entrée audio
settings-host-input-fallback-message = Le périphérique d’entrée choisi n’est pas disponible. Nous utilisons l’entrée par défaut du système à la place.
settings-host-input-change-failed = Impossible de changer l’entrée audio
settings-host-input-not-saved = L’entrée audio a changé, mais le réglage n’a pas pu être enregistré
settings-host-midi = Contrôleurs MIDI
settings-host-midi-help = Les contrôleurs activés jouent et enregistrent les pistes MIDI armées. Si aucune ne l’est, ils jouent la piste sélectionnée.
settings-host-midi-none = Aucun contrôleur MIDI trouvé. Branchez-en un et il apparaîtra ici.
settings-host-midi-unavailable = Connexion impossible. Une autre application l’utilise peut-être.
settings-host-midi-load-failed = Impossible de charger les paramètres des contrôleurs MIDI
settings-host-midi-change-failed = Impossible de changer le contrôleur MIDI
settings-host-midi-not-saved = Le contrôleur MIDI a changé, mais le réglage n’a pas pu être enregistré
settings-host-discover-outputs-failed = Impossible de détecter les périphériques de sortie
settings-host-output-change-failed = Impossible de changer la sortie audio
settings-host-output-not-saved = La sortie audio a changé, mais le réglage n’a pas pu être enregistré

## Project

settings-project-image-open-failed = Impossible d’ouvrir l’image
settings-project-cover-save-failed = Impossible d’enregistrer la pochette
settings-project-updated = Informations du projet mises à jour
settings-project-title = Titre
settings-project-title-required = Donnez un titre au projet
settings-project-author = Auteur
settings-project-author-help = S’il y a plusieurs artistes, séparez-les par ;
settings-project-genre = Genre
settings-project-version = Version du projet
settings-project-description = Description
settings-project-created-at = Créé le
settings-project-saving = Enregistrement…
settings-project-save = Enregistrer les infos du projet
settings-project-cover = Pochette
settings-project-cover-help = Image carrée ajoutée aux fichiers audio exportés
settings-project-cover-choose = Choisir une image…
settings-project-cover-replace = Remplacer…
settings-project-changed-banner = Le projet a changé alors que vos modifications ici ne sont pas encore enregistrées.
settings-project-keep-edits = Garder mes modifications
settings-project-reload = Recharger le projet

## Appearance

settings-appearance-color-theme = Thème de couleurs
settings-appearance-load-theme = Charger un thème JSON
settings-appearance-color-theme-help = Chaque thème a ses propres couleurs et sa luminosité. Choisissez Par défaut pour utiliser le mode du thème et la couleur d’accent.
settings-appearance-theme-mode = Mode du thème
settings-appearance-mode-system = Système
settings-appearance-mode-light = Clair
settings-appearance-mode-dark = Sombre
settings-appearance-accent = Couleur d’accent
settings-appearance-background = Arrière-plan de l’espace de travail
settings-appearance-background-default = Arrière-plan par défaut
settings-appearance-background-choose = Choisir une image
settings-appearance-background-crop = Recadrage de l’image
settings-appearance-background-crop-preview = Aperçu
settings-appearance-background-crop-help = Faites glisser le cadre pour le déplacer, ou l’un de ses coins pour le redimensionner. L’aperçu a les mêmes proportions que votre fenêtre.
settings-appearance-background-crop-reset = Afficher toute l’image
settings-appearance-background-fit = Affichage de l’image
settings-appearance-background-opacity = Opacité de l’arrière-plan : { $percent } %
settings-appearance-font = Police de l’application
settings-appearance-font-system = Police du système
settings-appearance-font-system-named = Police du système ({ $family })
settings-appearance-font-default = { $family } (par défaut)
settings-appearance-font-file = Fichier de police : { $file }
settings-appearance-font-search = Rechercher des polices
settings-appearance-font-choose = Choisir un fichier TTF ou OTF
settings-appearance-assets-help = { -app-name } lit vos fichiers là où ils se trouvent. Si vous en déplacez ou en supprimez un, l’apparence par défaut revient.
settings-appearance-theme = Thème
settings-appearance-theme-remove = Retirer le thème
settings-appearance-theme-remove-title = Retirer le thème de couleurs ?
settings-appearance-theme-remove-message = « { $name } » sera retiré du menu des thèmes.{ $active ->
    [yes] {" "}Vous l’utilisez en ce moment, { -app-name } reviendra donc au thème Par défaut.
   *[no] {""}
}

    Le fichier { $file } est conservé. Vous pourrez l’ajouter à nouveau avec Charger un thème JSON.
settings-appearance-palette-purple = Violet
settings-appearance-palette-blue = Bleu
settings-appearance-palette-teal = Sarcelle
settings-appearance-palette-orange = Orange
settings-appearance-palette-red = Rouge
settings-appearance-palette-green = Vert
settings-appearance-palette-pink = Rose
settings-appearance-palette-cyan = Cyan
settings-appearance-palette-indigo = Indigo
settings-appearance-palette-amber = Ambre
settings-appearance-palette-lime = Citron vert
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Graphite
settings-appearance-fit-cover = Remplir
settings-appearance-fit-contain = Image entière
settings-appearance-fit-fill = Étirer
settings-appearance-load-failed = Impossible de charger les paramètres d’apparence
settings-appearance-background-unavailable-title = Image d’arrière-plan introuvable
settings-appearance-background-unavailable-message = L’image choisie n’est pas disponible, nous affichons donc l’arrière-plan par défaut.
settings-appearance-font-unavailable-title = Police introuvable
settings-appearance-font-unavailable-default-message = La police choisie n’est pas disponible, nous utilisons donc celle par défaut.
settings-appearance-theme-unavailable-title = Thème de couleurs inutilisable
settings-appearance-theme-unavailable-message = { $count ->
    [one] Un fichier de thème est introuvable ou n’est plus valide. Nous l’avons retiré du menu des thèmes.
   *[other] { $count } fichiers de thème sont introuvables ou ne sont plus valides. Nous les avons retirés du menu des thèmes.
}
settings-appearance-theme-apply-failed = Impossible d’appliquer le thème de couleurs
settings-appearance-theme-choose-failed = Impossible de choisir le thème de couleurs
settings-appearance-theme-load-failed = Impossible de charger le thème de couleurs
settings-appearance-theme-remove-failed = Impossible de retirer le thème de couleurs
settings-appearance-background-choose-failed = Impossible de choisir l’image d’arrière-plan
settings-appearance-font-choose-failed = Impossible de choisir la police
settings-appearance-font-load-failed = Impossible de charger la police
settings-appearance-not-saved = L’apparence a changé, mais le réglage n’a pas pu être enregistré

## Key bindings

settings-keys-search = Rechercher des commandes
settings-keys-reset-all = Tout réinitialiser
settings-keys-no-match = Aucune commande trouvée.
settings-keys-capture-hint = { $hint } Appuyez sur Échap pour annuler.
settings-keys-reset-all-title = Réinitialiser tous les raccourcis ?
settings-keys-reset-all-message = Toutes les commandes retrouveront leur raccourci par défaut.
settings-keys-default = Par défaut : { $chord }
settings-keys-reset = Réinitialiser { $command }
settings-keys-change = Modifier
settings-keys-change-title = Modifier { $command }
settings-keys-press = Appuyez sur le nouveau raccourci

## Plugins

settings-plugins-description = { -app-name } garde en mémoire les plugins trouvés et n’en cherche de nouveaux que si vous le demandez. Chacun est vérifié dans un processus à part : un plugin défectueux ne fait donc pas planter l’application.
settings-plugins-additional-folders = Autres dossiers à analyser
settings-plugins-no-additional-folders = Aucun autre dossier pour l’instant.
settings-plugins-add-folder = Ajouter un dossier
settings-plugins-system-folders = Dossiers système à analyser
settings-plugins-no-system-folders = Ce système n’a pas de dossier de plugins standard.
settings-plugins-timeout = Temps limite par plugin
settings-plugins-scanning = Analyse…
settings-plugins-scan-now = Analyser maintenant
settings-plugins-cancelling = Annulation…
settings-plugins-cancel-scan = Annuler l’analyse
settings-plugins-retry-failed = Réessayer les plugins en échec ou bloqués
settings-plugins-preparing = Préparation de l’analyse…
settings-plugins-progress = { $completed } modules sur { $total } · { $count ->
    [one] { $count } plugin détecté
   *[other] { $count } plugins détectés
}
settings-plugins-scan-cancelled = Analyse annulée. { $count } plugins restent dans la liste.
settings-plugins-scan-complete = Analyse terminée. { $count } plugins trouvés.
settings-plugins-failures = Plugins non analysés : { $count }
settings-plugins-external-catalog = Plugins externes
settings-plugins-catalog-summary = { $available } disponibles, { $unavailable } indisponibles
settings-plugins-remove-folder = Retirer le dossier
settings-plugins-folder-choose = Choisir un dossier de plugins
settings-plugins-initialize-failed = Impossible d’initialiser les paramètres des plugins
settings-plugins-folder-choose-failed = Impossible de choisir le dossier de plugins
settings-plugins-save-failed = Impossible d’enregistrer les paramètres des plugins
settings-plugins-scan-failed = Échec de l’analyse des plugins
settings-plugins-cancel-failed = Impossible d’annuler l’analyse des plugins

## Logs

settings-logs-description = Journaux de l’application (Flutter) et du moteur audio (Rust), avec leur source.
settings-logs-capture-level = Niveau de capture
settings-logs-retained = Entrées conservées
settings-logs-search = Rechercher dans les journaux
settings-logs-display-level = Niveau d’affichage
settings-logs-source = Source
settings-logs-source-all = Toutes
settings-logs-resume = Reprendre l’affichage
settings-logs-pause = Suspendre l’affichage
settings-logs-copy = Copier les résultats filtrés
settings-logs-export = Exporter les résultats filtrés
settings-logs-count = { $shown } affichées • { $captured }/{ $maximum } capturées{ $paused ->
    [yes] {" "}• affichage suspendu
   *[no] {""}
}
settings-logs-empty = Aucune entrée trouvée.
settings-logs-copy-failed = Impossible de copier les journaux
settings-logs-copied = Journaux filtrés copiés
settings-logs-export-failed = Impossible d’exporter les journaux
settings-logs-exported = Journaux exportés vers { $path }
settings-logs-export-dialog = Exporter les journaux de { -app-name }
settings-logs-clear-title = Effacer les journaux ?
settings-logs-clear-message = Toutes les entrées affichées ici seront effacées.
settings-logs-clear-confirm = Effacer les journaux
settings-logs-load-failed = Impossible de charger les paramètres de journalisation
settings-logs-not-saved = Le réglage des journaux est actif, mais n’a pas pu être enregistré

## Info

settings-info-description = { -app-name } est une station audionumérique (DAW) multiplateforme, créée avec Flutter et Rust.
settings-info-application = Application
settings-info-version-unavailable = Impossible de trouver la version.
settings-info-name = Nom
settings-info-version = Version
settings-info-distribution = Paquet
settings-info-distribution-debian = Paquet Debian (.deb)
settings-info-distribution-rpm = Paquet RPM
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archive (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Programme d’installation Windows
settings-info-distribution-windows-portable = Windows portable (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Compilé depuis les sources
settings-info-cache = Cache
settings-info-cache-size = Taille
settings-info-cache-clearable = Peut être vidé
settings-info-cache-help = Supprime l’audio laissé par les projets fermés et les anciens bounces. La liste des plugins, les pochettes et les fichiers du projet ouvert sont conservés.
settings-info-cache-clear = Vider le cache
settings-info-cache-clear-title = Vider le cache ?
settings-info-cache-clear-message = { $size } de fichiers inutilisés seront définitivement supprimés. Vos projets enregistrés ne changent pas.
settings-info-cache-cleared = Cache vidé, vous récupérez { $size }
settings-info-cache-clear-failed = Impossible de vider le cache
settings-info-cache-unavailable = Impossible de connaître la taille du cache.
settings-info-report-bug = Signaler un bug
settings-info-report-bug-help = Indiquez votre version de { -app-name }, votre système, comment provoquer le bug, ce que vous attendiez et ce qui s’est passé. Joignez aussi les journaux si vous en avez.
settings-info-copy-url = Copier le lien de signalement
settings-info-copy-url-failed = Impossible de copier le lien
settings-info-url-copied = Lien de signalement copié

## Cover art and file dialogs

settings-cover-crop-title = Recadrer la pochette
settings-cover-crop-help = Faites glisser pour déplacer, faites défiler ou pincez pour zoomer
settings-cover-crop-use = Utiliser l’image
settings-project-cover-dialog = Choisir une image de pochette
settings-audio-metronome-dialog = Choisir le son du métronome
settings-audio-metronome-setting-load-failed = Impossible de charger le paramètre du son du métronome
settings-audio-metronome-unavailable-title = Son du métronome introuvable
settings-audio-metronome-unavailable-message = Le son choisi n’est pas disponible, nous utilisons donc le clic par défaut.
settings-audio-metronome-choose-failed = Impossible de choisir le son du métronome
settings-audio-metronome-load-failed = Impossible de charger le son du métronome
settings-audio-metronome-restore-failed = Impossible de rétablir le son du métronome par défaut
settings-audio-metronome-not-saved = Le son du métronome a changé, mais le réglage n’a pas pu être enregistré
settings-appearance-background-dialog = Choisir l’arrière-plan de l’espace de travail
settings-appearance-font-dialog = Choisir la police de l’application
settings-appearance-theme-dialog = Choisir un thème de couleurs
settings-appearance-theme-too-large = Le fichier du thème de couleurs dépasse 1 Mo

## Color theme files

settings-theme-invalid = Thème de couleurs non valide :
settings-theme-invalid-json = Le fichier n’est pas un JSON valide : { $reason }
settings-theme-not-object = Le thème doit être un objet JSON.
settings-theme-unknown-field = Champ inconnu « { $field } ».
settings-theme-missing-field = « { $field } » manquant.
settings-theme-colors-not-object = « colors » doit être un objet de rôles de couleur.
settings-theme-name-not-text = « name » doit être du texte.
settings-theme-name-empty = « name » ne doit pas être vide.
settings-theme-name-too-long = « name » doit contenir au plus { $maximum } caractères.
settings-theme-brightness-invalid = « brightness » doit valoir « light » ou « dark ».
settings-theme-missing-color = Couleur obligatoire « { $role } » manquante.
settings-theme-color-invalid = La couleur « { $role } » doit être écrite sous la forme « #RRGGBB » ou « #RRGGBBAA ».
settings-theme-unknown-color = Couleur inconnue « { $role } ».
