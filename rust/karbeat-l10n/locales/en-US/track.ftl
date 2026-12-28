track-the-selected-range-holds-no = There's no automation curve in this range
track-remove-automation = Remove automation?
track-automation-title = Automation: { $sourceName } › { $lane }
track-paste-curve = Paste curve
track-insert-template = Insert template
track-manage-curve-templates = Manage curve templates…
track-remove-automation-action = Remove automation
track-automation-source-lane = { $sourceName } › { $lane }
track-point = Point: { $lane }
track-set-value = Set value
track-copy-value = Copy value
track-paste-value = Paste value ({ $normalizedValue })
track-curve-type = Curve type
track-delete-point = Delete point
track-set-value-title = Set value: { $lane }
track-set = Set
track-range = Range: { $lane }
track-copy-curve = Copy curve
track-cut-curve = Cut curve
track-save-as-template = Save as template…
track-paste-curve-to-fit-range = Paste curve to fit range
track-insert-template-to-fit-range = Insert template to fit range
track-clear-selection = Clear selection
track-delete-points-in-range = Delete points in range
track-save-curve-as-template = Save curve as template
track-template-points = { $template } ({ $pointsCount } points)
track-template-name = Template name
track-curve-templates = Curve templates
track-rename-template = Rename template
track-curve-point = Curve point
track-this-clip-no-longer-exists = This clip no longer exists.
track-rename-clip = Rename Clip
track-new-clip-name = New clip name
track-loop-time = Loop time
track-milliseconds = Milliseconds
track-reset-tension = Reset tension
track-remove = Remove { $title }
track-sustain = Sustain
track-reset-sustain = Reset sustain
track-envelope-point = Envelope point
track-attack = Attack
track-decay = Decay
track-release = Release
track-close-channel-panel = Close channel panel
track-plugin-delay-compensation = Plugin delay compensation
track-this-plugin-has-no-automatable = This plugin has no parameters to automate.
track-no-parameters-match-this-search = No parameters match this search.
track-already-automated = Already automated
track-search-parameters = Search parameters...
track-add-sample-directory = Add sample directory
track-import-audio = Import audio
track-close-right-panel = Close right panel
track-browser = Browser
track-sources = Sources
track-go-to-plugin-screen = Go to plugin screen
track-rename-instrument = Rename instrument...
track-change-instrument = Change instrument...
track-add-automation-on = Add automation on...
track-input-channel = Input channel
track-rename-track = Rename Track
track-new-track-name = New track name
track-change-color = Change Color
track-select-track-color = Select Track Color
track-move-up = Move Up
track-move-down = Move Down
track-delete-track = Delete Track
track-clone-track = Clone Track
track-height-all = Height of all tracks (Alt + scroll)
track-height-reset = Reset the height of all tracks
track-reorder = Reorder { $track }
track-output-level = { $trackName } output level
track-go-to-clip-information = Go to Clip Information
track-go-to-piano-roll = Go to Piano Roll
track-go-to-audio-properties = Go to Audio Properties
track-make-unique = Make unique
track-unable-to-preview-sample = Can't preview this sample
track-close-sample-browser = Close sample browser
track-add-directory = Add directory
track-right-panel = Right Panel
track-resizing-audio-clips-stretches-their = Stretch the audio when you resize a clip
track-stretch = Stretch
track-master-track = Master Track
track-track-options = Track Options
track-paste = Paste
track-copy = Copy
track-cut = Cut
track-add-new-track = Add New Track
track-audio-track = Audio Track
track-add-generator = Add generator...
track-rename-cue-marker = Rename Cue Marker
track-marker-name = Marker name
track-cue-marker-color = Cue Marker Color
track-timeline = Timeline
track-add-cue-marker-here = Add Cue Marker Here
track-make-range-loop-region = Make this range a loop region
track-set-loop-start-here = Set Loop Start Here
track-set-loop-end-here = Set Loop End Here
track-loop-selected-clips = Loop Selected Clips
track-clear-loop-region = Clear Loop Region
track-punch-in-here = Punch In Here
track-punch-out-here = Punch Out Here
track-punch-range = Make this range the punch region
track-punch-loop-region = Set Punch Region to Loop Region
track-clear-punch-region = Clear Punch Region
track-export-loop-region = Export Loop Region…
track-bounce-loop-region-to-new = Bounce Loop Region to New Source
track-marker-tooltip = Drag to move, right click for options

track-point-value-range = Value ({ $minimum } to { $maximum })
track-point-value-sets = Sets { $value }
track-point-value-invalid = { $lane } can't have this value
track-lane-range = { $minimum } to { $maximum }
track-remove-automation-message = Remove “{ $lane }” and all its automation points for good?
track-lane-expand = Expand lane
track-lane-shrink = Shrink lane
track-automation-unlink = Unlink automation
track-automation-relink = Relink automation
track-curve-linear = Linear
track-curve-exponential = Exponential
track-curve-logarithmic = Logarithmic
track-curve-s-curve = S-curve
track-curve-bezier = Bezier
track-curve-step = Step (hold)
track-curve-stairs = Stairs
track-curve-smooth-stairs = Smooth stairs
track-curve-pulse = Pulse
track-curve-wave = Wave (sine)
track-curve-triangle = Triangle
track-curve-half-sine = Half sine
track-point-at-tick = Value { $value }  at tick { $tick }
track-reset-count = Reset count
track-tension-count = Count { $count }
track-tension-value = Tension { $tension }
track-tension-handle-tooltip = Drag to bend the curve, double-click to reset
track-curve-add-first-point = Double-click to add the first point
track-range-ticks = Ticks { $start } to { $end }
track-templates-saved = { $count } saved
track-templates-empty = No templates yet. Drag across an automation lane with the Select tool, then right-click the range and choose "Save as template".
track-template-summary = { $points ->
    [one] { $points } point
   *[other] { $points } points
}, { $beats } beats
track-parameter-choices = { $type } · { $count } choices
track-add-automation-on-owner = Add automation on { $owner }
track-parameters-load-failed = Could not load plugin parameters.
track-envelope-gain = Gain { $decibels } dB
track-info-name = Name: { $name }
track-info-type = Type: { $type ->
    [audio] AUDIO
    [midi] MIDI
   *[automation] AUTOMATION
}
track-replace = Replace
track-monitor-start = Monitor input
track-monitor-stop = Stop monitoring input
track-arm = Arm for recording
track-armed = Armed: recording starts when you press play. Click to disarm.
track-recording-active = Recording. Click to stop and keep the take.
track-recording = Recording
track-input-stereo = Ch { $first }+{ $second } (stereo)
track-input-mono = Ch { $channel } (mono)
track-clips-selected = { $count ->
    [one] { $count } Clip
   *[other] { $count } Clips
}
track-automation-lanes = { $count ->
    [one] { $count } automation lane
   *[other] { $count } automation lanes
}
track-loop-to-selection = Set Loop Region to Selection
track-loop-to-clip = Set Loop Region to Clip
track-show-waveform-envelope = Show waveform envelope
track-show-clip-envelope = Show clip envelope
track-right-side-panel = Right Side Panel
track-sample-browser = Sample Browser
track-sample-browser-empty = Add a folder to browse its audio samples.
track-place-here = Place Here
track-clip-audio = Audio clip
track-clip-midi = MIDI clip
track-clip-start = Start (bar.beat)
track-clip-length = Length
track-clip-length-value = { $beats } beats · { $seconds } s
track-clip-offset = Content offset
track-clip-beats = { $beats } beats
track-clip-looping = Looping
track-clip-pitch = Pitch
track-clip-automation-audio-only = Volume, pan, pitch and loop automation only work on audio clips. A MIDI clip plays through its track's instrument, so use an automation lane on the track instead.
track-pan-center = Center
track-pan-hint = Pan, -100 (left) to 100 (right)
track-pitch-hint = Pitch in semitones
track-loop-time-hint = Loop time in milliseconds
track-shape-left-to-right = Left to right
track-shape-right-to-left = Right to left
track-shape-rise-octave = Rise an octave
track-shape-fall-octave = Fall an octave
track-shape-stutter-roll = Stutter roll
track-shape-speed-up = Smooth speed-up
track-shape-slow-down = Slow down
track-shape-clear-curve = Clear curve
track-loop-clip = Loop this clip
track-custom = Custom...
track-hint-volume = Drag the Attack, Decay, Sustain and Release handles to shape the fade. Double-click to add a point, drag a ring to bend the line between two points, and right-click a point to choose its curve.
track-hint-loop = Each repeat lasts as long as the loop time where it starts, so a falling line speeds up the stutter. Drag a ring to bend a line. Hold Shift while dragging to move a point off the note values.
track-hint-curve = Double-click to add a point, or double-click a point to delete it. Drag a ring to bend a line, and double-click the ring to straighten it. Right-click a point for its value and curve. Hold Shift while dragging to move a point freely.

track-loop-follows-curve = Follows the curve
track-regions-selected = { $count ->
    [one] { $count } Region
   *[other] { $count } Regions
}
track-loop-to-region = Set Loop Region to Region
track-save-region-as-template = Save as template
track-dissolve-regions = Dissolve (keep points)
track-rename-region = Rename Region
track-region-name = Region name
track-paste-regions = Paste regions
track-create-region-from-range = Create region from range
track-clips-regions = Clips
track-timeline-items-empty = No clips or automation regions yet.
track-item-audio = Audio
track-item-midi = MIDI
track-item-empty = Empty
track-item-region = Automation region
track-item-details = { $kind } · { $owner }
track-item-id = #{ $id }
track-items-selected = { $count } Selected
track-duplicate = Duplicate
track-quantize-clips = Quantize
track-quantize-clip-starts = Quantize start times
track-legato-clips = Legato
track-time-rift-length = { $bars ->
    [one] { $bars } bar
   *[other] { $bars } bars
}

## Track groups

track-group-create = Group tracks
track-group-name = Group name
track-group-default-name = Group { $number }
track-group-name-required = Enter a group name
track-group-tracks-required = Select at least one track
track-group-now-in = Now in { $group }
track-group-move-to = Move to group
track-group-new = New group…
track-group-remove-track = Remove from { $group }
track-group-rename = Rename group
track-group-change-color = Change group color
track-group-collapse = Collapse group
track-group-expand = Expand group
track-group-mute = Mute group
track-group-unmute = Unmute group
track-group-solo = Solo group
track-group-unsolo = Unsolo group
track-group-reorder = Reorder group { $group }
track-group-track-count = { $count ->
    [one] 1 track
   *[other] { $count } tracks
}
track-group-route-to-bus = Route group members to bus…
track-group-route-title = Send the tracks of { $group } to
track-group-route-new-bus = New bus “{ $group }”
track-group-delete = Delete group
track-group-delete-with-tracks = Delete group and its tracks
track-group-delete-with-tracks-title = Delete { $group } and its tracks?
track-group-delete-with-tracks-body = { $count ->
    [one] This deletes 1 track with its clips, instrument, effects and automation. If it has external plugins, you can't undo this.
   *[other] This deletes { $count } tracks with their clips, instruments, effects and automation. If any of them has external plugins, you can't undo this.
}
track-group-none-active-title = No track group selected
track-group-none-active = Select a group, or a track in a group, and try again.
track-item-details-grouped = { $kind } · { $group } › { $owner }
