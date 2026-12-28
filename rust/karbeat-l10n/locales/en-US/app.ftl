## Startup

app-settings-reset-title = Settings reset
app-settings-reset-message = We couldn't read the settings in { $file } ({ $reason }), so the defaults are in use. Your old file was kept as { $backup }.

## Crash recovery

app-crash-recovery-unavailable = Crash recovery is unavailable
app-crash-discard-failed = Could not discard the recovered project
app-crash-report-export-failed = Could not export the report
app-crash-report-saved = Report saved
app-crash-report-exported = Crash report saved to { $path }
app-crash-report-exported-with-log = Crash report saved to { $path }, and its log to { $log }
app-crash-reports-delete-failed = Could not delete crash reports

## Timeline

app-timeline-loop-set-failed = Could not set the loop region
app-timeline-loop-clear-failed = Could not clear the loop region
app-timeline-punch-set-failed = Could not set the punch region
app-timeline-punch-clear-failed = Could not clear the punch region
app-timeline-rift-failed = Could not open the time rift
app-timeline-cue-add-failed = Could not add the cue marker
app-timeline-cue-remove-failed = Could not remove the cue marker
app-timeline-cue-edit-failed = Could not edit the cue marker
app-timeline-bounce-failed = Could not bounce the loop region
app-timeline-bounced-title = Bounced to a new source
app-timeline-bounced-message = You'll find the loop region in the source list.

## Background work

app-job-cancelled = Background job { $id } was cancelled.
app-job-failed = A background task failed
app-blocking-timeout-title = This is taking a while
app-blocking-timeout-message = “{ $task }” didn't finish within { $seconds } s. It carries on in the background, so you can keep working.
app-blocking-cancelled = “{ $task }” was cancelled before it started.
app-blocking-failed = Something went wrong

## Recording

app-recording-arm-failed = Could not arm the track
app-recording-input-on-title = Audio input on
app-recording-input-on-message = Audio input was off, so we turned it on. You can change the input device in Settings.
app-recording-nothing-title = Nothing to record
app-recording-nothing-message = Select an audio or MIDI track to record on first.
app-recording-past-punch-message = Playback started after the punch-out point. Move the playhead before it, or turn off punch in/out.
app-punch-no-region-title = No punch region
app-punch-no-region-message = Right-click the timeline ruler to choose where recording punches in and out.
app-recording-save-failed = Could not save the recording
app-recordings-save-failed = Could not save the recordings

## Project

app-project-recover-failed = Could not recover the project
app-project-audio-load-failed = Could not load audio
app-project-source-delete-failed = Could not delete the audio source
app-project-source-replace-failed = Could not replace the audio source
app-project-pattern-delete-failed = Could not delete the pattern
app-project-midi-import-failed = Could not import the MIDI file
app-project-info-update-failed = Could not update project information
app-project-undo-failed = Could not undo
app-project-redo-failed = Could not redo
app-project-refresh-failed = { $action }: project refresh failed
app-project-instrument-rename-failed = Could not rename the instrument
app-project-trim-failed = Could not trim the audio
app-project-envelope-edit-failed = Could not edit the waveform envelope

## Automation targets

app-automation-missing-effect = Missing effect
app-automation-missing-instrument = Missing instrument
app-automation-track = Track
app-automation-bus = Bus
app-automation-master = Master
app-automation-transport = Transport
app-automation-other-group = Other

## Tracks

app-tracks-input-change-failed = Could not change the track input
app-tracks-samples-audio-only = Audio samples can only go on audio tracks
app-tracks-move-type-mismatch = Can't move { $source ->
    [audio] audio
    [midi] MIDI
   *[automation] automation
} { $count ->
    [one] clip
   *[other] clips
} to { $target ->
    [audio] an audio
    [midi] a MIDI
   *[automation] an automation
} track

## Mixer channel templates

app-mixer-template-save-failed = Could not save channel template
app-mixer-template-saved = Saved channel template to { $path }
app-mixer-template-load-failed = Could not load channel template
app-mixer-template-loaded = Loaded channel template
app-mixer-template-skipped = Some plugins aren't available and were skipped: { $plugins }
app-track-clone-failed = Could not clone the track
app-track-cloned = Track cloned
app-track-clone-skipped = Some plugins aren't available and were skipped: { $plugins }

## Menu bar

app-menu-project = Project
app-menu-new-project = New project
app-menu-open-project = Open project
app-menu-open-recent = Open recent
app-menu-save-project = Save Project
app-menu-save-as = Save As...
app-menu-import = Import...
app-menu-import-audio = Import Audio
app-menu-import-midi = Import MIDI
app-menu-export-project = Export Project
app-menu-settings = Settings
app-menu-quit = Quit { -app-name }
app-menu-edit = Edit
app-menu-undo = Undo
app-menu-redo = Redo
app-menu-view = View
app-menu-zoom-in = Zoom in
app-menu-zoom-out = Zoom out

app-project-saved-title = Project saved
app-project-saved-message = Your project is saved to { $path }

## Updates

# Shown at the top of the workspace once a newer release is known. $version is its tag, such as v0.11.0.
app-update-available = New Update { $version }
app-update-downloading = Downloading update… { $percent }%
app-update-installing = Installing update…
app-update-ready = Restart to update
app-update-notification-title = Update available
app-update-notification-message = { -app-name } { $version } is available. Click "New Update" at the top to install it.
app-update-dialog-title = Update to { $version }?
app-update-dialog-message = { -app-name } { $version } is available, and you have version { $current }. We'll download and install it, then restart { -app-name }.
app-update-dialog-install = Download and install
app-update-dialog-later = Later
app-update-dialog-release-page = Release page
app-update-dialog-installing = Installing the update. Your system may ask for your password.
app-update-dialog-ready = { -app-name } { $version } is ready. Restart now to finish updating.
app-update-dialog-restart = Restart now
app-update-dialog-failed = The update didn't work: { $reason }
# $package is how this copy was installed, such as flatpak or source.
app-update-dialog-unsupported = This copy of { -app-name } was installed as "{ $package }", so it can't update itself. Update it the way you installed it, or download { $version } from the release page.
app-update-error-status = The update server replied with status { $status }.
app-update-error-response = We couldn't read the update server's reply.
app-update-error-no-package = This release has no "{ $package }" package.
app-update-error-no-checksum = This release has no checksum for { $file }.
app-update-error-checksum = The downloaded file is damaged: its checksum doesn't match.
app-update-error-download-size = The download stopped before the whole file arrived.
app-update-error-install = The installer stopped with exit code { $code }.
app-update-error-cancelled = The download was cancelled.
app-update-error-not-ready = The update isn't installed yet.
app-update-error-restart = Could not start the new version: { $reason }
app-tracks-group-edit-failed = Could not change the track group
app-tracks-clone-other-lanes-title = Clips stay on their own tracks
app-tracks-clone-other-lanes = You copied these clips from several tracks, so they can only be pasted onto those same tracks. Click one of the tracks and paste again.
