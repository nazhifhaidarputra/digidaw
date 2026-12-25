## Export ranges

workspace-export-range-whole-song = Whole song
workspace-export-range-loop = Loop region

## Crash recovery

workspace-recovery-unclean-title = { -app-name } did not close properly
workspace-recovery-forced-title = { -app-name } was force closed
workspace-recovery-reports-title = Crash reports
workspace-recovery-reports-help = Crash reports stay on this computer. Export one to share it when reporting a bug.
workspace-recovery-nothing = There is nothing left to recover.
workspace-recovery-delete-reports = Delete reports
workspace-recovery-auto-saved = Unsaved work was auto saved
workspace-recovery-saved-from = "{ $name }" from { $time }
workspace-recovery-discard = Discard
workspace-recovery-recover = Recover
workspace-recovery-export-report = Export report
workspace-recovery-export-dialog = Export crash report

## Recent projects

workspace-recent-read-failed = Could not read recent projects
workspace-recent-empty = No recent projects
workspace-recent-clear = Clear Recently Opened
workspace-recent-clear-failed = Could not clear the recent projects
workspace-recent-missing-title = Project not found
workspace-recent-missing-message = "{ $name }" no longer exists. Remove it from Open recent?
workspace-recent-remove-failed = Could not remove the recent project

## Unsaved changes

workspace-unsaved-title = Unsaved changes
workspace-unsaved-message = Save the changes to "{ $name }" before closing it? Unsaved changes will be lost.
workspace-unsaved-discard = Don't save

## Export panel

workspace-export-title = Export Project
workspace-export-choose-directory = Please select an export directory first.
workspace-export-failed = Export failed
workspace-export-file-name = File Name
workspace-export-location = Export Location
workspace-export-select-directory = Select Directory...
workspace-export-format = Format
workspace-export-sample-rate = Sample Rate
workspace-export-bit-depth = Bit Depth / Bitrate
workspace-export-tail = Tail Handling
workspace-export-tail-cut = Cut Remainder
workspace-export-tail-leave = Leave Remainder
workspace-export-tail-wrap = Wrap Remainder
workspace-export-range = Range
workspace-export-range-help = A loop region export starts mid-song: notes that began before it stay silent.
workspace-export-range-help-midi = A loop region export starts at the loop start. Notes that reach over its edges are cut there.
workspace-export-midi-help = Saves the notes, pedal, pitch bend, CC and tempo of the MIDI tracks. Audio tracks are left out.
workspace-export-open-folder = Open folder after export
workspace-export-rendering = Rendering: { $percent }%
workspace-export-cancel = Cancel Export
workspace-export-start = Export Audio

## Files

workspace-file-type-project = Digidaw Project (.dgdaw)
workspace-file-type-karbeat-project = Karbeat Project (.karbeat)
workspace-file-type-channel-template = Channel Template (.effch)
workspace-file-type-audio = { $format } Audio (.{ $extension })
workspace-file-export = Export
workspace-file-open-project = Open project
workspace-file-save-project = Save project
workspace-file-save-template = Save channel template
workspace-file-open-template = Load channel template
workspace-saving-project = Saving project...
workspace-loading-project = Loading project...
workspace-creating-project = Creating project...
workspace-untitled = Untitled
workspace-sample-folder-dialog = Add sample source directory
workspace-mixer-telemetry-unavailable = Mixer telemetry unavailable
workspace-master-scope-unavailable = Master output scope unavailable
workspace-master-scope-waveform = Master output waveform. Click to show the spectrum.
workspace-master-scope-spectrum = Master output spectrum. Click to show the waveform.
workspace-loudness-unavailable = Loudness meter unavailable
workspace-loudness-tooltip = Loudness and peak of the final mix. M: the last 400 ms, S: the last 3 seconds, I: since the last reset. Click to reset I and the peak.
workspace-loudness-peak = Peak

## Control panel

workspace-view-tracks = Tracks
workspace-view-piano-roll = Piano Roll
workspace-view-mixer = Mixer
workspace-view-source = Source
workspace-transport-play = Play
workspace-transport-pause = Pause
workspace-transport-stop = Stop
workspace-transport-loop = Loop
workspace-snap-to-grid = Snap to Grid
workspace-follow-playhead = Follow Playhead
workspace-metronome = Metronome
workspace-count-in = { $bars ->
    [0] Count-in before recording: off
    [one] Count-in before recording: { $bars } bar
   *[other] Count-in before recording: { $bars } bars
}
workspace-punch = Punch in/out: record only inside the punch region
workspace-midi-keyboard = MIDI KB
workspace-tool-pan-select = Pan/Select
workspace-tool-slice = Slice
workspace-tool-cut = Cut
workspace-tool-draw = Draw
workspace-tool-move = Move
workspace-tool-delete = Delete
workspace-tool-range-select = Range Select
workspace-tool-select = Select
workspace-tool-resize = Resize
workspace-tool-time-rift = Time Rift
workspace-readout-signature = SIG
workspace-readout-bar = BAR
workspace-readout-beat = BEAT
workspace-readout-time = TIME
workspace-readout-count-in = COUNT-IN
workspace-dock-switch-view = Switch view
workspace-dock-pick-tool = Pick tool
workspace-dock-more = More controls

## Tempo

workspace-tempo = Tempo
workspace-tempo-automated-hint = Tempo automation drives the tempo. Changes set the project tempo, which plays while the automation is off.
