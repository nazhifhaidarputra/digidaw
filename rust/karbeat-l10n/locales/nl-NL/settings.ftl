## Language

settings-language-title = Taal
settings-language-field = Taal van de app
settings-language-system = Systeemstandaard ({ $language })
settings-language-help = Wijzigt de taal van menu’s, vensters en meldingen. Parameters van plug-ins houden hun eigen naam.
settings-language-change-title = Taal wijzigen?
settings-language-change-warning = Je gaat de taal van de app wijzigen. Onthoud goed waar dit menu zit, straks ben je nog ‘lost in translation’. Weet je zeker dat je de taal wilt wijzigen?
settings-language-change-confirm = Taal wijzigen
settings-language-change-failed = Kan de taal niet wijzigen
settings-language-load-failed = Kan de taalinstellingen niet laden

## Settings screen

settings-title = Instellingen
settings-close = Instellingen sluiten
settings-page-placeholder = Deze pagina is nog niet beschikbaar.
settings-menu-general = Algemeen
settings-menu-general-description = Ongedaan maken, automatisch opslaan, mappen en andere basisinstellingen.
settings-menu-host-devices = Host en apparaten
settings-menu-host-devices-description = Kies de audiohost, de apparaten om mee af te spelen en op te nemen, en je MIDI-controllers.
settings-menu-project = Project
settings-menu-project-description = Bewerk de gegevens die bij dit project worden opgeslagen.
settings-menu-appearance = Uiterlijk
settings-menu-appearance-description = Pas het thema, de kleuren, de achtergrond en het lettertype aan.
settings-menu-audio = Audio
settings-menu-audio-description = Stel de DSP-samplefrequentie, de blokgrootte en het metronoomgeluid in.
settings-menu-key-bindings = Sneltoetsen
settings-menu-key-bindings-description = Bekijk en wijzig de sneltoetsen.
settings-menu-plugins = Plug-ins
settings-menu-plugins-description = Zoek plug-ins van derden en kies welke mappen worden gescand.
settings-menu-logs = Logboeken
settings-menu-logs-description = Bekijk recente logboeken en kies wat er wordt vastgelegd.
settings-menu-info = Info
settings-menu-info-description = Bekijk je versie, wis de cache of meld een fout.

## General

settings-general-history-limit = Limiet voor ongedaan maken
settings-general-history-entries = { $count ->
    [one] { $count } stap
   *[other] { $count } stappen
}
settings-general-history-help = Een lagere limiet kost minder geheugen. Verlaag je hem, dan verdwijnen de oudste stappen meteen. Uitgeschakeld wist de hele geschiedenis, ook wat je opnieuw kon doen.
settings-general-auto-save = Automatisch opslaan
settings-general-auto-save-enable = Automatisch opslaan inschakelen
settings-general-auto-save-interval = Automatisch opslaan elke
settings-general-auto-save-help = Bewaart een kopie van wijzigingen die je nog niet hebt opgeslagen en blijft van je projectbestand af. Crasht { -app-name }, dan kun je die kopie de volgende keer herstellen.
settings-general-interval-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } seconden
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minuten
}
settings-general-folders = Mappen
settings-general-project-folder = Standaard projectmap
settings-general-project-folder-unset = Niet ingesteld. Bij openen en opslaan kiest je systeem de beginmap.
settings-general-project-folder-choose = Standaard projectmap kiezen
settings-general-export-folder = Standaard exportmap
settings-general-export-folder-unset = Niet ingesteld. Je kiest bij elke export een map.
settings-general-export-folder-choose = Standaard exportmap kiezen
settings-general-folder-missing = Deze map bestaat niet meer en wordt daarom niet gebruikt.
settings-general-recent-projects = Recente projecten
settings-general-recent-projects-show = Recente projecten tonen
settings-general-recent-projects-help = Toont je laatste projecten in het menu Project, onder Recent openen. Als je ze verbergt, blijft de lijst bewaard.
settings-general-load-failed = Kan instellingen niet laden
settings-general-history-apply-failed = Kan geschiedenislimiet niet toepassen
settings-general-history-update-failed = Kan geschiedenislimiet niet bijwerken
settings-general-history-not-saved = De nieuwe limiet is actief, maar kon niet worden opgeslagen
settings-general-auto-save-load-failed = Kan instellingen voor automatisch opslaan niet laden
settings-general-auto-save-apply-failed = Kan instellingen voor automatisch opslaan niet toepassen
settings-general-auto-save-update-failed = Kan automatisch opslaan niet bijwerken
settings-general-auto-save-not-saved = Automatisch opslaan is gewijzigd, maar de instelling kon niet worden bewaard
settings-general-folder-choose-failed = Kan geen map kiezen
settings-general-folder-save-failed = Kan de map niet opslaan
settings-general-recent-projects-save-failed = Kan de instelling voor recente projecten niet opslaan

## Audio

settings-audio-description = Deze instellingen gaan over de audioverwerking van de app zelf. De apparaatstream hieronder is alleen ter informatie; het is geen probleem als de waarden verschillen.
settings-audio-sample-rate = DSP-samplefrequentie
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP-blokgrootte
settings-audio-frames = { $count ->
    [one] { $count } frame
   *[other] { $count } frames
}
settings-audio-block-latency = Eén DSP-blok duurt ongeveer { $milliseconds } ms. Kleinere blokken geven minder latentie, maar vragen meer van je CPU.
settings-audio-applying = Toepassen…
settings-audio-revert = Terugzetten
settings-audio-metronome = Metronoomgeluid
settings-audio-metronome-default = Standaardklik
settings-audio-metronome-choose = Geluid kiezen
settings-audio-metronome-use-default = Standaard gebruiken
settings-audio-metronome-help = Je geluid klinkt een octaaf hoger op de eerste tel en onveranderd op de andere. Elke tel kapt het geluid van de vorige af.
settings-audio-device-stream = Apparaatstream (alleen-lezen)
settings-audio-device-stream-starting = Apparaatstream starten…
settings-audio-device-output = Uitvoer: { $device }
settings-audio-device-sample-rate = Samplefrequentie apparaat: { $value } Hz
settings-audio-device-buffer = Apparaatbuffer: { $count } frames
settings-audio-device-channels = Kanalen: { $count }
settings-audio-reset-title = DSP-instellingen hersteld
settings-audio-reset-message = De opgeslagen DSP-waarden worden niet ondersteund, dus gebruiken we de standaardwaarden.
settings-audio-initialize-failed = Kan DSP-instellingen niet initialiseren
settings-audio-apply-failed = Kan DSP-instellingen niet toepassen
settings-audio-not-saved = De DSP-instellingen zijn actief, maar konden niet worden opgeslagen

## Host & Devices

settings-host-description = Kies waar je audio hoort en met welk apparaat audiotracks opnemen.
settings-host-audio-host = Audiohost
settings-host-system-default = Systeemstandaard
settings-host-output-device = Uitvoerapparaat
settings-host-system-default-output = Standaarduitvoer van het systeem
settings-host-current-default = { $device } (huidige standaard)
settings-host-audio-input = Audio-invoer
settings-host-input-enable = Audio-invoer inschakelen
settings-host-input-help = Hiermee kun je het invoerapparaat op audiotracks opnemen en beluisteren. Gaat vanzelf aan als je een track opnamegereed maakt.
settings-host-input-device = Invoerapparaat
settings-host-system-default-input = Standaardinvoer van het systeem
settings-host-input-retry = Invoerapparaten opnieuw zoeken
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } kanalen
settings-host-retry = Apparaten opnieuw zoeken
settings-host-fallback-active = { $reason } Het geluid gaat nu via de standaarduitvoer van het systeem.
settings-host-active-stream = Actieve apparaatstream
settings-host-active-stream-summary = { $rate } Hz · { $frames } frames · { $channels } kanalen
settings-host-output-load-failed = Kan uitvoerinstellingen niet laden
settings-host-input-load-failed = Kan invoerinstellingen niet laden
settings-host-discover-hosts-failed = Kan geen audiohosts vinden
settings-host-saved-host-unavailable = De gekozen audiohost is niet beschikbaar.
settings-host-saved-output-unavailable = Het gekozen uitvoerapparaat is niet beschikbaar.
settings-host-output-fallback-title = Andere audio-uitvoer in gebruik
settings-host-output-fallback-message = { $reason } We gebruiken de standaarduitvoer van het systeem.
settings-host-output-replaced-title = Afspelen op een ander apparaat
settings-host-output-replaced-message = De gekozen uitvoer is niet beschikbaar, dus speelt het geluid via { $device }.
settings-host-output-replaced-reason = Reden: { $reason }
settings-host-output-replaced-retry = Gekozen uitvoer opnieuw proberen
settings-host-output-replaced-retry-failed = Kan niet overschakelen naar de gekozen uitvoer
settings-host-input-enabled-not-saved = De audio-invoer staat aan, maar de instelling kon niet worden opgeslagen
settings-host-input-fallback-title = Andere audio-invoer in gebruik
settings-host-input-fallback-message = Het gekozen invoerapparaat is niet beschikbaar, dus gebruiken we de standaardinvoer van het systeem.
settings-host-input-change-failed = Kan audio-invoer niet wijzigen
settings-host-input-not-saved = De audio-invoer is gewijzigd, maar kon niet worden opgeslagen
settings-host-midi = MIDI-controllers
settings-host-midi-help = Met ingeschakelde controllers bespeel je de opnamegerede MIDI-tracks en neem je erop op. Is er geen track opnamegereed, dan bespeel je de geselecteerde track.
settings-host-midi-none = Geen MIDI-controller gevonden. Sluit er een aan en hij verschijnt hier.
settings-host-midi-unavailable = Kan geen verbinding maken. Misschien gebruikt een andere app hem al.
settings-host-midi-load-failed = Kan instellingen van MIDI-controllers niet laden
settings-host-midi-change-failed = Kan de MIDI-controller niet wijzigen
settings-host-midi-not-saved = De MIDI-controller is gewijzigd, maar kon niet worden opgeslagen
settings-host-discover-outputs-failed = Kan geen uitvoerapparaten vinden
settings-host-output-change-failed = Kan audio-uitvoer niet wijzigen
settings-host-output-not-saved = De audio-uitvoer is gewijzigd, maar kon niet worden opgeslagen

## Project

settings-project-image-open-failed = Kan de afbeelding niet openen
settings-project-cover-save-failed = Kan de hoes niet opslaan
settings-project-updated = Projectinformatie bijgewerkt
settings-project-title = Titel
settings-project-title-required = Geef het project een titel
settings-project-author = Auteur
settings-project-author-help = Meerdere artiesten? Zet er een ; tussen
settings-project-genre = Genre
settings-project-version = Projectversie
settings-project-description = Beschrijving
settings-project-created-at = Gemaakt op
settings-project-saving = Opslaan…
settings-project-save = Projectinfo opslaan
settings-project-cover = Hoesafbeelding
settings-project-cover-help = Vierkante afbeelding die met geëxporteerde audio wordt meegestuurd
settings-project-cover-choose = Afbeelding kiezen…
settings-project-cover-replace = Vervangen…
settings-project-changed-banner = Het project is gewijzigd, en hier staan nog wijzigingen die je niet hebt opgeslagen.
settings-project-keep-edits = Mijn wijzigingen behouden
settings-project-reload = Project opnieuw laden

## Appearance

settings-appearance-color-theme = Kleurenthema
settings-appearance-load-theme = JSON-thema laden
settings-appearance-color-theme-help = Elk kleurenthema heeft zijn eigen kleuren en helderheid. Kies Standaard om de themamodus en de accentkleur te gebruiken.
settings-appearance-theme-mode = Themamodus
settings-appearance-mode-system = Systeem
settings-appearance-mode-light = Licht
settings-appearance-mode-dark = Donker
settings-appearance-accent = Accentkleur
settings-appearance-background = Achtergrond van de werkruimte
settings-appearance-background-default = Standaardachtergrond
settings-appearance-background-choose = Afbeelding kiezen
settings-appearance-background-crop = Afbeelding bijsnijden
settings-appearance-background-crop-preview = Voorbeeld
settings-appearance-background-crop-help = Versleep het kader om het te verplaatsen, of een hoek om de grootte te wijzigen. Het voorbeeld heeft de vorm van je venster.
settings-appearance-background-crop-reset = Hele afbeelding tonen
settings-appearance-background-fit = Weergave van de afbeelding
settings-appearance-background-opacity = Dekking van de achtergrond: { $percent }%
settings-appearance-font = Lettertype van de app
settings-appearance-font-system = Systeemlettertype
settings-appearance-font-system-named = Systeemlettertype ({ $family })
settings-appearance-font-default = { $family } (standaard)
settings-appearance-font-file = Lettertypebestand: { $file }
settings-appearance-font-search = Lettertypen zoeken
settings-appearance-font-choose = TTF of OTF kiezen
settings-appearance-assets-help = { -app-name } gebruikt je bestanden op de plek waar ze staan. Als je er een verplaatst of verwijdert, komt het standaarduiterlijk terug.
settings-appearance-theme = Thema
settings-appearance-theme-remove = Thema verwijderen
settings-appearance-theme-remove-title = Kleurenthema verwijderen?
settings-appearance-theme-remove-message = ‘{ $name }’ verdwijnt uit het themamenu.{ $active ->
    [yes] {" "}Je gebruikt dit thema nu, dus { -app-name } schakelt terug naar Standaard.
   *[no] {""}
}

    Het bestand { $file } blijft staan. Je kunt het weer toevoegen met JSON-thema laden.
settings-appearance-palette-purple = Paars
settings-appearance-palette-blue = Blauw
settings-appearance-palette-teal = Blauwgroen
settings-appearance-palette-orange = Oranje
settings-appearance-palette-red = Rood
settings-appearance-palette-green = Groen
settings-appearance-palette-pink = Roze
settings-appearance-palette-cyan = Cyaan
settings-appearance-palette-indigo = Indigo
settings-appearance-palette-amber = Amber
settings-appearance-palette-lime = Limoen
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Grafiet
settings-appearance-fit-cover = Vullen
settings-appearance-fit-contain = Hele afbeelding
settings-appearance-fit-fill = Uitrekken
settings-appearance-load-failed = Kan instellingen voor uiterlijk niet laden
settings-appearance-background-unavailable-title = Achtergrondafbeelding niet gevonden
settings-appearance-background-unavailable-message = De gekozen afbeelding is niet beschikbaar, dus gebruiken we de standaardachtergrond.
settings-appearance-font-unavailable-title = Lettertype niet gevonden
settings-appearance-font-unavailable-default-message = Het gekozen lettertype is niet beschikbaar, dus gebruiken we het standaardlettertype.
settings-appearance-theme-unavailable-title = Kan het kleurenthema niet gebruiken
settings-appearance-theme-unavailable-message = { $count ->
    [one] Een kleurenthemabestand ontbreekt of is niet meer geldig. We hebben het uit het themamenu gehaald.
   *[other] { $count } kleurenthemabestanden ontbreken of zijn niet meer geldig. We hebben ze uit het themamenu gehaald.
}
settings-appearance-theme-apply-failed = Kan kleurenthema niet toepassen
settings-appearance-theme-choose-failed = Kan kleurenthema niet kiezen
settings-appearance-theme-load-failed = Kan kleurenthema niet laden
settings-appearance-theme-remove-failed = Kan kleurenthema niet verwijderen
settings-appearance-background-choose-failed = Kan achtergrondafbeelding niet kiezen
settings-appearance-font-choose-failed = Kan lettertype niet kiezen
settings-appearance-font-load-failed = Kan lettertype niet laden
settings-appearance-not-saved = Het uiterlijk is gewijzigd, maar kon niet worden opgeslagen

## Key bindings

settings-keys-search = Opdrachten zoeken
settings-keys-reset-all = Alles herstellen
settings-keys-no-match = Geen opdrachten gevonden.
settings-keys-capture-hint = { $hint } Druk op Escape om te annuleren.
settings-keys-reset-all-title = Alle sneltoetsen herstellen?
settings-keys-reset-all-message = Alle opdrachten krijgen hun standaardsneltoets terug.
settings-keys-default = Standaard: { $chord }
settings-keys-reset = { $command } herstellen
settings-keys-change = Wijzigen
settings-keys-change-title = { $command } wijzigen
settings-keys-press = Druk op de nieuwe sneltoets

## Plugins

settings-plugins-description = { -app-name } onthoudt welke plug-ins er zijn en zoekt alleen naar nieuwe als jij dat vraagt. Elke plug-in wordt in een apart proces getest, zodat een slechte plug-in de app niet laat crashen.
settings-plugins-additional-folders = Andere mappen om te scannen
settings-plugins-no-additional-folders = Je hebt nog geen mappen toegevoegd.
settings-plugins-add-folder = Map toevoegen
settings-plugins-system-folders = Systeemmappen om te scannen
settings-plugins-no-system-folders = Dit systeem heeft geen standaardmappen voor plug-ins.
settings-plugins-timeout = Maximale tijd per plug-in
settings-plugins-scanning = Scannen…
settings-plugins-scan-now = Nu scannen
settings-plugins-cancelling = Annuleren…
settings-plugins-cancel-scan = Scan annuleren
settings-plugins-retry-failed = Mislukte of geblokkeerde plug-ins opnieuw proberen
settings-plugins-preparing = Scan voorbereiden…
settings-plugins-progress = { $completed } van { $total } modules · { $count ->
    [one] { $count } plug-in gevonden
   *[other] { $count } plug-ins gevonden
}
settings-plugins-scan-cancelled = Scan geannuleerd. Er staan nog { $count } plug-ins in de lijst.
settings-plugins-scan-complete = Scan klaar. { $count } plug-ins gevonden.
settings-plugins-failures = Plug-ins die niet te scannen waren: { $count }
settings-plugins-external-catalog = Externe plug-ins
settings-plugins-catalog-summary = { $available } beschikbaar, { $unavailable } niet beschikbaar
settings-plugins-remove-folder = Map verwijderen
settings-plugins-folder-choose = Plug-inmap kiezen
settings-plugins-initialize-failed = Kan plug-ininstellingen niet initialiseren
settings-plugins-folder-choose-failed = Kan plug-inmap niet kiezen
settings-plugins-save-failed = Kan plug-ininstellingen niet opslaan
settings-plugins-scan-failed = Kan de plug-ins niet scannen
settings-plugins-cancel-failed = Kan plug-inscan niet annuleren

## Logs

settings-logs-description = Logboeken van de app (Flutter) en de audio-engine (Rust), met de bron erbij.
settings-logs-capture-level = Vastlegniveau
settings-logs-retained = Bewaarde regels
settings-logs-search = Logboeken doorzoeken
settings-logs-display-level = Weergaveniveau
settings-logs-source = Bron
settings-logs-source-all = Alle
settings-logs-resume = Weergave hervatten
settings-logs-pause = Weergave pauzeren
settings-logs-copy = Gefilterde regels kopiëren
settings-logs-export = Gefilterde regels exporteren
settings-logs-count = { $shown } getoond • { $captured }/{ $maximum } vastgelegd{ $paused ->
    [yes] {" "}• weergave gepauzeerd
   *[no] {""}
}
settings-logs-empty = Geen logregels gevonden.
settings-logs-copy-failed = Kan logboeken niet kopiëren
settings-logs-copied = Gefilterde logboeken gekopieerd
settings-logs-export-failed = Kan logboeken niet exporteren
settings-logs-exported = Logboeken geëxporteerd naar { $path }
settings-logs-export-dialog = { -app-name }-logboeken exporteren
settings-logs-clear-title = Logboeken wissen?
settings-logs-clear-message = Alles wat hier staat, wordt gewist.
settings-logs-clear-confirm = Logboeken wissen
settings-logs-load-failed = Kan logboekinstellingen niet laden
settings-logs-not-saved = De logboekinstelling is actief, maar kon niet worden opgeslagen

## Info

settings-info-description = { -app-name } is een digitaal audiowerkstation (DAW) voor meerdere platforms, gemaakt met Flutter en Rust.
settings-info-application = Applicatie
settings-info-version-unavailable = Kan de versie niet achterhalen.
settings-info-name = Naam
settings-info-version = Versie
settings-info-distribution = Pakket
settings-info-distribution-debian = Debian-pakket (.deb)
settings-info-distribution-rpm = RPM-pakket
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archief (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows-installatieprogramma
settings-info-distribution-windows-portable = Windows draagbaar (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Gebouwd vanuit broncode
settings-info-cache = Cache
settings-info-cache-size = Grootte
settings-info-cache-clearable = Kan worden gewist
settings-info-cache-help = Verwijdert audio die is achtergebleven van gesloten projecten en oude bounces. De lijst met plug-ins, de hoezen en de bestanden van het geopende project blijven staan.
settings-info-cache-clear = Cache wissen
settings-info-cache-clear-title = Cache wissen?
settings-info-cache-clear-message = Je verwijdert { $size } aan ongebruikte bestanden, en die krijg je niet terug. Je opgeslagen projecten veranderen niet.
settings-info-cache-cleared = Cache gewist, dat scheelt { $size }
settings-info-cache-clear-failed = Kan de cache niet wissen
settings-info-cache-unavailable = Kan de grootte van de cache niet bepalen.
settings-info-report-bug = Fout melden
settings-info-report-bug-help = Vertel ons welke versie van { -app-name } en welk besturingssysteem je hebt, hoe de fout ontstaat, wat je verwachtte en wat er gebeurde. Heb je logboeken, stuur die dan mee.
settings-info-copy-url = Link voor foutmeldingen kopiëren
settings-info-copy-url-failed = Kan de link niet kopiëren
settings-info-url-copied = Link voor foutmeldingen gekopieerd

## Cover art and file dialogs

settings-cover-crop-title = Hoes bijsnijden
settings-cover-crop-help = Sleep om te verplaatsen, scrol of knijp om te zoomen
settings-cover-crop-use = Afbeelding gebruiken
settings-project-cover-dialog = Hoesafbeelding kiezen
settings-audio-metronome-dialog = Metronoomgeluid kiezen
settings-audio-metronome-setting-load-failed = Kan de instelling voor het metronoomgeluid niet laden
settings-audio-metronome-unavailable-title = Metronoomgeluid niet gevonden
settings-audio-metronome-unavailable-message = Het gekozen geluid is niet beschikbaar, dus gebruiken we de standaardklik.
settings-audio-metronome-choose-failed = Kan metronoomgeluid niet kiezen
settings-audio-metronome-load-failed = Kan metronoomgeluid niet laden
settings-audio-metronome-restore-failed = Kan het standaard metronoomgeluid niet terugzetten
settings-audio-metronome-not-saved = Het metronoomgeluid is gewijzigd, maar kon niet worden opgeslagen
settings-appearance-background-dialog = Achtergrond van de werkruimte kiezen
settings-appearance-font-dialog = Lettertype van de app kiezen
settings-appearance-theme-dialog = Kleurenthema kiezen
settings-appearance-theme-too-large = Het kleurenthemabestand is groter dan 1 MB

## Color theme files

settings-theme-invalid = Ongeldig kleurenthema:
settings-theme-invalid-json = Het bestand is geen geldige JSON: { $reason }
settings-theme-not-object = Het thema moet een JSON-object zijn.
settings-theme-unknown-field = Onbekend veld "{ $field }".
settings-theme-missing-field = "{ $field }" ontbreekt.
settings-theme-colors-not-object = "colors" moet een object met kleurrollen zijn.
settings-theme-name-not-text = "name" moet tekst zijn.
settings-theme-name-empty = "name" mag niet leeg zijn.
settings-theme-name-too-long = "name" mag hoogstens { $maximum } tekens lang zijn.
settings-theme-brightness-invalid = "brightness" moet "light" of "dark" zijn.
settings-theme-missing-color = Verplichte kleur "{ $role }" ontbreekt.
settings-theme-color-invalid = Kleur "{ $role }" moet worden geschreven als "#RRGGBB" of "#RRGGBBAA".
settings-theme-unknown-color = Onbekende kleur "{ $role }".
