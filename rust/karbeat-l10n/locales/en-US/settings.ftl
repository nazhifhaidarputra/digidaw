## Language

settings-language-title = Language
settings-language-field = App language
settings-language-system = System default ({ $language })
settings-language-help = Changes the language of menus, dialogs and messages. Plugin parameters keep the names their plugins give them.
settings-language-change-title = Change language?
settings-language-change-warning = You are going to change your app language. Remember where the menu is so that you are not lost in translation. Are you sure you want to change your language?
settings-language-change-confirm = Change language
settings-language-change-failed = Could not change the language
settings-language-load-failed = Could not load the language settings

## Settings screen

settings-title = Settings
settings-close = Close settings
settings-page-placeholder = This page isn't ready yet.
settings-menu-general = General
settings-menu-general-description = Undo history, auto save, folders and other app-wide settings.
settings-menu-host-devices = Host & Devices
settings-menu-host-devices-description = Choose the audio host, the devices to play and record with, and your MIDI controllers.
settings-menu-project = Project
settings-menu-project-description = Edit the details saved with this project.
settings-menu-appearance = Appearance
settings-menu-appearance-description = Change the theme, colors, background and font.
settings-menu-audio = Audio
settings-menu-audio-description = Set the DSP sample rate, block size and metronome sound.
settings-menu-key-bindings = Key Bindings
settings-menu-key-bindings-description = See and change the keyboard shortcuts.
settings-menu-plugins = Plugins
settings-menu-plugins-description = Find third-party plugins and choose which folders to scan.
settings-menu-logs = Logs
settings-menu-logs-description = Look through recent logs and choose how much detail they capture.
settings-menu-info = Info
settings-menu-info-description = See the version, clear the cache and report bugs.

## General

settings-general-history-limit = Maximum undo history entries
settings-general-history-entries = { $count ->
    [one] { $count } entry
   *[other] { $count } entries
}
settings-general-history-help = A lower limit uses less memory. Lowering it removes the oldest undo and redo steps right away, and Disabled clears both histories.
settings-general-auto-save = Auto save
settings-general-auto-save-enable = Enable auto save
settings-general-auto-save-interval = Auto save every
settings-general-auto-save-help = Auto save keeps a recovery copy of your unsaved changes and never overwrites your project file. If { -app-name } crashes, it offers to restore the copy the next time you open it.
settings-general-interval-seconds = { $count ->
    [one] { $count } second
   *[other] { $count } seconds
}
settings-general-interval-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
settings-general-folders = Folders
settings-general-project-folder = Default project folder
settings-general-project-folder-unset = Not set. Your system chooses where the save and open dialogs start.
settings-general-project-folder-choose = Choose default project folder
settings-general-export-folder = Default export folder
settings-general-export-folder-unset = Not set. You choose a folder each time you export.
settings-general-export-folder-choose = Choose default export folder
settings-general-folder-missing = This folder no longer exists, so it isn't used.
settings-general-recent-projects = Recent projects
settings-general-recent-projects-show = Show recent projects
settings-general-recent-projects-help = Shows the projects you opened recently under Open recent in the Project menu. Hiding them doesn't clear the list.
settings-general-load-failed = Could not load settings
settings-general-history-apply-failed = Could not apply history limit
settings-general-history-update-failed = Could not update history limit
settings-general-history-not-saved = The new history limit works for now, but couldn't be saved
settings-general-auto-save-load-failed = Could not load auto save settings
settings-general-auto-save-apply-failed = Could not apply auto save settings
settings-general-auto-save-update-failed = Could not update auto save
settings-general-auto-save-not-saved = The auto save change works for now, but couldn't be saved
settings-general-folder-choose-failed = Could not choose a folder
settings-general-folder-save-failed = Could not save the folder
settings-general-recent-projects-save-failed = Could not save the recent projects setting

## Audio

settings-audio-description = These settings are for the app's own audio processing. The device stream below is read-only, and it's fine if its values differ.
settings-audio-sample-rate = DSP sample rate
settings-audio-hertz = { $value } Hz
settings-audio-block-size = DSP block size
settings-audio-frames = { $count ->
    [one] { $count } frame
   *[other] { $count } frames
}
settings-audio-block-latency = One DSP block is about { $milliseconds } ms long. Smaller blocks lower the latency but make your CPU work harder.
settings-audio-applying = Applying…
settings-audio-revert = Revert
settings-audio-metronome = Metronome sound
settings-audio-metronome-default = Default click
settings-audio-metronome-choose = Choose sound
settings-audio-metronome-use-default = Use default
settings-audio-metronome-help = Your sound plays as recorded on offbeats and an octave higher on the downbeat. Each beat cuts off whatever is left of the previous one.
settings-audio-device-stream = Device stream (read-only)
settings-audio-device-stream-starting = The device stream is starting…
settings-audio-device-output = Output: { $device }
settings-audio-device-sample-rate = Device sample rate: { $value } Hz
settings-audio-device-buffer = Device callback buffer: { $count } frames
settings-audio-device-channels = Channels: { $count }
settings-audio-reset-title = DSP settings reset
settings-audio-reset-message = The saved DSP values aren't supported, so the defaults are back.
settings-audio-initialize-failed = Could not set up the DSP settings
settings-audio-apply-failed = Could not apply DSP settings
settings-audio-not-saved = The DSP change works for now, but couldn't be saved

## Host & Devices

settings-host-description = Choose where audio plays and which device your audio tracks record from.
settings-host-audio-host = Audio host
settings-host-system-default = System default
settings-host-output-device = Output device
settings-host-system-default-output = System default output
settings-host-current-default = { $device } (current default)
settings-host-audio-input = Audio input
settings-host-input-enable = Enable audio input
settings-host-input-help = Lets audio tracks record and monitor the input device. It turns on by itself when you arm a track.
settings-host-input-device = Input device
settings-host-system-default-input = System default input
settings-host-input-retry = Look for input devices again
settings-host-stream-summary = { $device } · { $rate } Hz · { $channels } channels
settings-host-retry = Look for devices again
settings-host-fallback-active = { $reason } Audio is playing on the system default output.
settings-host-active-stream = Active device stream
settings-host-active-stream-summary = { $rate } Hz · { $frames } frames · { $channels } channels
settings-host-output-load-failed = Could not load output settings
settings-host-input-load-failed = Could not load input settings
settings-host-discover-hosts-failed = Could not find the audio hosts
settings-host-saved-host-unavailable = The audio host you chose isn't available.
settings-host-saved-output-unavailable = The output device you chose isn't available.
settings-host-output-fallback-title = Audio output changed
settings-host-output-fallback-message = { $reason } We're using the system default output instead.
settings-host-output-replaced-title = Playing on another device
settings-host-output-replaced-message = The output you chose isn't available, so audio is playing on { $device }.
settings-host-output-replaced-reason = Reason: { $reason }
settings-host-output-replaced-retry = Try the selected output again
settings-host-output-replaced-retry-failed = Could not try the selected output again
settings-host-input-enabled-not-saved = Audio input is on, but the setting couldn't be saved
settings-host-input-fallback-title = Audio input changed
settings-host-input-fallback-message = The input device you chose isn't available, so we're using the system default input.
settings-host-input-change-failed = Could not change audio input
settings-host-input-not-saved = The audio input change works for now, but couldn't be saved
settings-host-midi = MIDI controllers
settings-host-midi-help = Controllers you turn on play and record the armed MIDI tracks. If no track is armed, they play the selected one.
settings-host-midi-none = No MIDI controllers found. Plug one in and it will show up here.
settings-host-midi-unavailable = Could not connect. Another app may be using this controller.
settings-host-midi-load-failed = Could not load MIDI controller settings
settings-host-midi-change-failed = Could not change the MIDI controller
settings-host-midi-not-saved = The MIDI controller change works for now, but couldn't be saved
settings-host-discover-outputs-failed = Could not find the output devices
settings-host-output-change-failed = Could not change audio output
settings-host-output-not-saved = The audio output change works for now, but couldn't be saved

## Project

settings-project-image-open-failed = Could not open the image
settings-project-cover-save-failed = Could not save the cover
settings-project-updated = Project information updated
settings-project-title = Title
settings-project-title-required = Enter a title
settings-project-author = Author
settings-project-author-help = Separate multiple artists with ;
settings-project-genre = Genre
settings-project-version = Project version
settings-project-description = Description
settings-project-created-at = Created at
settings-project-saving = Saving…
settings-project-save = Save project info
settings-project-cover = Cover art
settings-project-cover-help = A square image that is added to the audio you export
settings-project-cover-choose = Choose image…
settings-project-cover-replace = Replace…
settings-project-changed-banner = The project changed, and this form still has edits you haven't saved.
settings-project-keep-edits = Keep edits
settings-project-reload = Reload project

## Appearance

settings-appearance-color-theme = Color theme
settings-appearance-load-theme = Load JSON theme
settings-appearance-color-theme-help = A color theme brings its own brightness and colors. To use the theme mode and accent palette, choose Default.
settings-appearance-theme-mode = Theme mode
settings-appearance-mode-system = System
settings-appearance-mode-light = Light
settings-appearance-mode-dark = Dark
settings-appearance-accent = Accent palette
settings-appearance-background = Workspace background
settings-appearance-background-default = Default background
settings-appearance-background-choose = Choose image
settings-appearance-background-crop = Image crop
settings-appearance-background-crop-preview = Preview
settings-appearance-background-crop-help = Drag inside the frame to move it, or drag a corner to resize it. The preview has the same shape as your window.
settings-appearance-background-crop-reset = Show whole image
settings-appearance-background-fit = Image fit
settings-appearance-background-opacity = Background opacity: { $percent }%
settings-appearance-font = Application font
settings-appearance-font-system = System font
settings-appearance-font-system-named = System font ({ $family })
settings-appearance-font-default = { $family } (default)
settings-appearance-font-file = Font file: { $file }
settings-appearance-font-search = Search fonts
settings-appearance-font-choose = Choose TTF or OTF
settings-appearance-assets-help = { -app-name } uses your files from where they are now. If you move or delete one, the default comes back.
settings-appearance-theme = Theme
settings-appearance-theme-remove = Remove theme
settings-appearance-theme-remove-title = Remove color theme?
settings-appearance-theme-remove-message = “{ $name }” will be removed from the theme menu.{ $active ->
    [yes] {" "}You're using it now, so { -app-name } will go back to the Default theme.
   *[no] {""}
}

    The file { $file } isn't deleted, so you can add it again with Load JSON theme.
settings-appearance-palette-purple = Purple
settings-appearance-palette-blue = Blue
settings-appearance-palette-teal = Teal
settings-appearance-palette-orange = Orange
settings-appearance-palette-red = Red
settings-appearance-palette-green = Green
settings-appearance-palette-pink = Pink
settings-appearance-palette-cyan = Cyan
settings-appearance-palette-indigo = Indigo
settings-appearance-palette-amber = Amber
settings-appearance-palette-lime = Lime
settings-appearance-palette-magenta = Magenta
settings-appearance-palette-graphite = Graphite
settings-appearance-fit-cover = Cover
settings-appearance-fit-contain = Contain
settings-appearance-fit-fill = Fill
settings-appearance-load-failed = Could not load appearance settings
settings-appearance-background-unavailable-title = Can't find your background image
settings-appearance-background-unavailable-message = The background image you chose isn't available, so the default background is back.
settings-appearance-font-unavailable-title = Can't find your font
settings-appearance-font-unavailable-default-message = The font you chose isn't available, so the default font is back.
settings-appearance-theme-unavailable-title = Can't use a color theme
settings-appearance-theme-unavailable-message = { $count ->
    [one] A color theme file is missing or no longer valid, so we removed it from the theme menu.
   *[other] { $count } color theme files are missing or no longer valid, so we removed them from the theme menu.
}
settings-appearance-theme-apply-failed = Could not apply color theme
settings-appearance-theme-choose-failed = Could not choose color theme
settings-appearance-theme-load-failed = Could not load color theme
settings-appearance-theme-remove-failed = Could not remove color theme
settings-appearance-background-choose-failed = Could not choose background image
settings-appearance-font-choose-failed = Could not choose font
settings-appearance-font-load-failed = Could not load font
settings-appearance-not-saved = The new look works for now, but couldn't be saved

## Key bindings

settings-keys-search = Search commands
settings-keys-reset-all = Reset all
settings-keys-no-match = No commands match this search.
settings-keys-capture-hint = { $hint } Press Escape to cancel.
settings-keys-reset-all-title = Reset all shortcuts?
settings-keys-reset-all-message = Every command goes back to its default shortcut.
settings-keys-default = Default: { $chord }
settings-keys-reset = Reset { $command }
settings-keys-change = Change
settings-keys-change-title = Change { $command }
settings-keys-press = Press the new shortcut

## Plugins

settings-plugins-description = { -app-name } remembers the plugins it has found and only scans when you ask it to. Each plugin is checked in a separate process, so a faulty one can't crash the app.
settings-plugins-additional-folders = Additional scan folders
settings-plugins-no-additional-folders = You haven't added any folders.
settings-plugins-add-folder = Add folder
settings-plugins-system-folders = System scan folders
settings-plugins-no-system-folders = This system has no standard plugin folders.
settings-plugins-timeout = Time limit per plugin
settings-plugins-scanning = Scanning…
settings-plugins-scan-now = Scan now
settings-plugins-cancelling = Cancelling…
settings-plugins-cancel-scan = Cancel scan
settings-plugins-retry-failed = Retry failed and blocked plugins
settings-plugins-preparing = Preparing scan…
settings-plugins-progress = { $completed } of { $total } modules · { $count ->
    [one] { $count } plugin found
   *[other] { $count } plugins found
}
settings-plugins-scan-cancelled = Scan cancelled. { $count } plugins were kept.
settings-plugins-scan-complete = Scan finished. { $count } plugins found.
settings-plugins-failures = { $count } plugins couldn't be scanned
settings-plugins-external-catalog = External plugins
settings-plugins-catalog-summary = { $available } available, { $unavailable } unavailable
settings-plugins-remove-folder = Remove folder
settings-plugins-folder-choose = Choose plugin folder
settings-plugins-initialize-failed = Could not set up the plugin settings
settings-plugins-folder-choose-failed = Could not choose plugin folder
settings-plugins-save-failed = Could not save plugin settings
settings-plugins-scan-failed = Plugin scan failed
settings-plugins-cancel-failed = Could not cancel plugin scan

## Logs

settings-logs-description = Logs from the app (Flutter) and the audio engine (Rust), each marked with where it came from.
settings-logs-capture-level = Capture level
settings-logs-retained = Retained entries
settings-logs-search = Search logs
settings-logs-display-level = Display level
settings-logs-source = Source
settings-logs-source-all = All
settings-logs-resume = Resume display
settings-logs-pause = Pause display
settings-logs-copy = Copy filtered
settings-logs-export = Export filtered
settings-logs-count = { $shown } shown • { $captured }/{ $maximum } captured{ $paused ->
    [yes] {" "}• display paused
   *[no] {""}
}
settings-logs-empty = No matching log entries.
settings-logs-copy-failed = Could not copy logs
settings-logs-copied = Filtered logs copied
settings-logs-export-failed = Could not export logs
settings-logs-exported = Logs exported to { $path }
settings-logs-export-dialog = Export { -app-name } logs
settings-logs-clear-title = Clear captured logs?
settings-logs-clear-message = This removes everything shown in the log viewer.
settings-logs-clear-confirm = Clear logs
settings-logs-load-failed = Could not load logging settings
settings-logs-not-saved = The logging change works for now, but couldn't be saved

## Info

settings-info-description = { -app-name } is a cross-platform digital audio workstation built with Flutter and Rust.
settings-info-application = Application
settings-info-version-unavailable = Can't find the version information.
settings-info-name = Name
settings-info-version = Version
settings-info-distribution = Package
settings-info-distribution-debian = Debian package (.deb)
settings-info-distribution-rpm = RPM package
settings-info-distribution-appimage = AppImage
settings-info-distribution-archive = Archive (.tar.gz)
settings-info-distribution-flatpak = Flatpak
settings-info-distribution-snap = Snap
settings-info-distribution-windows-installer = Windows installer
settings-info-distribution-windows-portable = Windows portable (.zip)
settings-info-distribution-chocolatey = Chocolatey
settings-info-distribution-scoop = Scoop
settings-info-distribution-winget = WinGet
settings-info-distribution-source = Built from source
settings-info-cache = Cache
settings-info-cache-size = Size
settings-info-cache-clearable = Can be cleared
settings-info-cache-help = Clearing removes leftover audio from closed projects and earlier bounces. Your plugin list, project covers and the files your open projects use are kept.
settings-info-cache-clear = Clear cache
settings-info-cache-clear-title = Clear the cache?
settings-info-cache-clear-message = This permanently deletes { $size } of leftover files. Your saved projects aren't touched.
settings-info-cache-cleared = Cache cleared, { $size } freed
settings-info-cache-clear-failed = Could not clear the cache
settings-info-cache-unavailable = Couldn't read the cache size.
settings-info-report-bug = Report a bug
settings-info-report-bug-help = Please tell us your { -app-name } version, your operating system, how to make the bug happen, what you expected, what happened instead, and add any useful logs.
settings-info-copy-url = Copy bug report URL
settings-info-copy-url-failed = Could not copy URL
settings-info-url-copied = Bug report URL copied

## Cover art and file dialogs

settings-cover-crop-title = Crop cover
settings-cover-crop-help = Drag to move, scroll or pinch to zoom
settings-cover-crop-use = Use image
settings-project-cover-dialog = Choose a cover image
settings-audio-metronome-dialog = Choose metronome sound
settings-audio-metronome-setting-load-failed = Could not load the metronome sound setting
settings-audio-metronome-unavailable-title = Can't find your metronome sound
settings-audio-metronome-unavailable-message = The metronome sound you chose isn't available, so the default click is back.
settings-audio-metronome-choose-failed = Could not choose metronome sound
settings-audio-metronome-load-failed = Could not load metronome sound
settings-audio-metronome-restore-failed = Could not restore the default metronome sound
settings-audio-metronome-not-saved = The new metronome sound works for now, but couldn't be saved
settings-appearance-background-dialog = Choose workspace background
settings-appearance-font-dialog = Choose application font
settings-appearance-theme-dialog = Choose color theme
settings-appearance-theme-too-large = The color theme file is larger than 1 MB

## Color theme files

settings-theme-invalid = This color theme can't be used:
settings-theme-invalid-json = The file isn't valid JSON: { $reason }
settings-theme-not-object = The theme must be a JSON object.
settings-theme-unknown-field = Unknown field "{ $field }".
settings-theme-missing-field = Missing "{ $field }".
settings-theme-colors-not-object = "colors" must be an object of color roles.
settings-theme-name-not-text = "name" must be text.
settings-theme-name-empty = "name" can't be empty.
settings-theme-name-too-long = "name" can have at most { $maximum } characters.
settings-theme-brightness-invalid = "brightness" must be "light" or "dark".
settings-theme-missing-color = Missing required color "{ $role }".
settings-theme-color-invalid = Color "{ $role }" must be written as "#RRGGBB" or "#RRGGBBAA".
settings-theme-unknown-color = Unknown color "{ $role }".
