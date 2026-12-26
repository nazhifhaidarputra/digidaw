import 'dart:math';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/shared/models/piano_key.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/pattern.dart';
import 'package:karbeat/core/utils/formatter.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/piano_roll/services/midi_keyboard_service.dart';
import 'package:karbeat/features/piano_roll/view/controller_lane_editor.dart';
import 'package:karbeat/features/piano_roll/view/midi_keyboard_expression.dart';
import 'package:karbeat/core/widgets/shortcut_focus_anchor.dart';
import 'package:karbeat/core/widgets/popup_select.dart';

const double _panelRadius = AppRadius.md;

/// Width of the panel at its normal size. Its height follows from its content.
const double _panelWidth = 880;

const _pitchBend = UiControllerTarget.pitchBend();
const _modulation = UiControllerTarget.control(number: 1);

/// Controllers the knob's menu always offers: the common ones without a
/// control of their own on the keyboard.
final _knobControllers = commonControllers.where(
  (target) => !{sustainPedal, _pitchBend, _modulation}.contains(target),
);

class FloatingMidiKeyboard extends ConsumerStatefulWidget {
  const FloatingMidiKeyboard({super.key});

  @override
  ConsumerState<FloatingMidiKeyboard> createState() =>
      _FloatingMidiKeyboardState();
}

class _FloatingMidiKeyboardState extends ConsumerState<FloatingMidiKeyboard> {
  /// Null until the first layout, which knows how much room there is.
  double? _x;
  double _y = 100;

  final FocusNode _focusNode = FocusNode(debugLabel: 'Floating MIDI keyboard');
  final Set<int> _activeNotes = {};
  final Map<PhysicalKeyboardKey, int> _keyboardNotes = {};

  /// Controllers moved so far, from 0 to 1. The others are at rest.
  final Map<UiControllerTarget, double> _controllers = {};

  /// The sustain pedal is down while its button is latched or Tab is held.
  bool _pedalLatched = false;
  bool _pedalKeyHeld = false;

  late final MidiKeyboardService _keyboard;

  final _panelKey = GlobalKey();

  /// Width the corner was dragged to so far, before the size limits.
  double _resizeWidth = 0;

  @override
  void initState() {
    super.initState();
    _keyboard = ref.read(midiKeyboardServiceProvider);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _focusNode.requestFocus();
    });
  }

  @override
  void dispose() {
    // Lets go of the keys, the pedal and the wheels.
    _keyboard.releaseAll();
    _focusNode.dispose();
    super.dispose();
  }

  String _getGeneratorName(UiGeneratorInstance instance) {
    return switch (instance.instanceType) {
      UiGeneratorInstanceType_Plugin(:final field0) => field0.label,
    };
  }

  KeyEventResult _handleKeyEvent(
    KeyEvent event, {
    required int baseKey,
    required int? generatorId,
  }) {
    if (event.logicalKey == LogicalKeyboardKey.tab &&
        !isShortcutModifierPressed) {
      _setPedal(keyHeld: event is! KeyUpEvent, generatorId: generatorId);
      return KeyEventResult.handled;
    }

    if (event is KeyDownEvent) {
      final note = pianoNoteForKeyEvent(event, baseKey: baseKey);
      if (note == null) return KeyEventResult.ignored;

      if (!_keyboardNotes.containsKey(event.physicalKey)) {
        final isSounding = _keyboardNotes.containsValue(note);
        _keyboardNotes[event.physicalKey] = note;
        if (!isSounding) _handleNoteOn(note, generatorId);
      }
      return KeyEventResult.handled;
    }

    if (event is KeyRepeatEvent) {
      return pianoNoteForKeyEvent(event, baseKey: baseKey) == null
          ? KeyEventResult.ignored
          : KeyEventResult.handled;
    }

    if (event is KeyUpEvent) {
      final note = _keyboardNotes.remove(event.physicalKey);
      if (note != null) {
        if (!_keyboardNotes.containsValue(note)) _handleNoteOff(note);
        return KeyEventResult.handled;
      }
    }

    return KeyEventResult.ignored;
  }

  /// Lets go of what computer keys hold; their key-up may go elsewhere.
  void _releaseComputerKeys() {
    final notes = _keyboardNotes.values.toSet();
    _keyboardNotes.clear();
    notes.forEach(_handleNoteOff);
    _setPedal(keyHeld: false);
  }

  double _controllerValue(UiControllerTarget target) =>
      _controllers[target] ?? _keyboard.neutralOf(target);

  void _moveController(
    UiControllerTarget target,
    double value,
    int? generatorId,
  ) {
    setState(() => _controllers[target] = value);
    _report(_keyboard.control(target, value, generatorId: generatorId));
  }

  void _setPedal({bool? latched, bool? keyHeld, int? generatorId}) {
    final wasDown = _pedalLatched || _pedalKeyHeld;
    setState(() {
      _pedalLatched = latched ?? _pedalLatched;
      _pedalKeyHeld = keyHeld ?? _pedalKeyHeld;
    });
    final isDown = _pedalLatched || _pedalKeyHeld;
    if (isDown == wasDown) return;
    _moveController(sustainPedal, isDown ? 1 : 0, generatorId);
  }

  Future<void> _pickKnob(UiControllerTarget? picked) async {
    final target = picked ?? await askControllerNumber(context);
    if (target == null || !mounted) return;
    ref.read(workspaceStateProvider.notifier).setMidiKeyboardKnob(target);
  }

  @override
  Widget build(BuildContext context) {
    final kState = ref.watch(
      workspaceStateProvider.select((state) => state.floatingMidiKeyboardState),
    );

    // Safely unwrap the async project state
    final IMap<int, UiGeneratorInstance> generators = ref
        .watch(projectProvider)
        .maybeWhen(
          data: (project) => project.generators,
          orElse: () => const IMapConst<int, UiGeneratorInstance>({}),
        );

    // A deleted synth leaves the keyboard following the track.
    final generatorId = generators.containsKey(kState.selectedGeneratorId)
        ? kState.selectedGeneratorId
        : null;

    final screen = MediaQuery.sizeOf(context);
    final scale = min(kState.scale, screen.width / _panelWidth);
    // A panel wider than the space right of it opens further left.
    _x ??= min(100, max(0, screen.width - _panelWidth * scale));

    return Positioned(
      left: _x,
      top: _y,
      child: KeyboardFocusRegion(
        focusNode: _focusNode,
        onFocusChange: (hasFocus) {
          if (!hasFocus && mounted) _releaseComputerKeys();
        },
        onKeyEvent: (_, event) => _handleKeyEvent(
          event,
          baseKey: kState.baseKey,
          generatorId: generatorId,
        ),
        child: Stack(
          children: [
            // The whole panel scales, which keeps its proportions.
            SizedBox(
              key: _panelKey,
              width: _panelWidth * scale,
              child: FittedBox(
                fit: BoxFit.fitWidth,
                child: _buildPanel(kState, generators, generatorId, scale),
              ),
            ),
            Positioned(
              right: 0,
              bottom: 0,
              child: PanelResizeGrip(
                onStart: () => _resizeWidth = _panelWidth * scale,
                onDrag: _resize,
              ),
            ),
          ],
        ),
      ),
    );
  }

  /// Resizes the panel by a drag of its corner, along its diagonal.
  void _resize(Offset delta) {
    final size = _panelKey.currentContext?.size;
    if (size == null || size.isEmpty) return;
    // Counted past the limits too, so the corner stays under the pointer.
    _resizeWidth +=
        (delta.dx * size.width + delta.dy * size.height) *
        size.width /
        (size.width * size.width + size.height * size.height);
    ref
        .read(workspaceStateProvider.notifier)
        .setMidiKeyboardScale(_resizeWidth / _panelWidth);
  }

  Widget _buildPanel(
    FloatingMidiKeyboardFieldState kState,
    IMap<int, UiGeneratorInstance> generators,
    int? generatorId,
    double scale,
  ) {
    final colors = Theme.of(context).colorScheme;
    return Material(
      color: Colors.transparent,
      elevation: 12,
      shadowColor: colors.depthShadow,
      borderRadius: AppRadius.circular(_panelRadius),
      child: Container(
        width: _panelWidth,
        decoration: BoxDecoration(
          color: colors.surfaceContainer,
          borderRadius: AppRadius.circular(_panelRadius),
          border: Border.all(color: colors.border),
          boxShadow: AppDepth.shadows(colors, DepthLevel.high),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            _buildTitleBar(kState, scale),
            _buildControls(kState, generators, generatorId),
            _buildKeys(kState, generatorId),
            // Room for the grip below the keys.
            const SizedBox(height: PanelResizeGrip.extent),
          ],
        ),
      ),
    );
  }

  /// Moves the panel, and closes it.
  Widget _buildTitleBar(FloatingMidiKeyboardFieldState kState, double scale) {
    final colors = Theme.of(context).colorScheme;
    return GestureDetector(
      onPanUpdate: (details) {
        // The delta is in the panel's own, scaled pixels.
        setState(() {
          _x = (_x ?? 0) + details.delta.dx * scale;
          _y += details.delta.dy * scale;
        });
      },
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
        decoration: BoxDecoration(
          color: colors.surfaceContainerHigh,
          // Inside the panel's one-pixel border.
          borderRadius: BorderRadius.vertical(
            top: Radius.circular(AppRadius.concentric(_panelRadius, 1)),
          ),
          border: Border(bottom: BorderSide(color: colors.border)),
        ),
        child: Row(
          children: [
            Icon(
              Icons.drag_indicator,
              color: colors.onSurfaceVariant,
              size: 16,
            ),
            const SizedBox(width: 8),
            Text(
              tr('piano-roll-midi-controller'),
              style: TextStyle(
                color: colors.onSurface,
                fontSize: 12,
                fontWeight: FontWeight.bold,
                letterSpacing: 2,
              ),
            ),
            const Spacer(),
            Tooltip(
              message: tr('piano-roll-octave-key', {
                'octave': kState.baseOctave,
                'key': midiPitchClassName(kState.basePitchClass),
              }),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: colors.surfaceContainerLowest,
                  borderRadius: AppRadius.circular(AppRadius.xs),
                  border: Border.all(color: colors.border),
                ),
                child: Text(
                  kState.baseNoteLabel,
                  style: TextStyle(
                    color: colors.primary,
                    fontSize: 12,
                    fontWeight: FontWeight.bold,
                  ),
                ),
              ),
            ),
            const SizedBox(width: 8),
            InkWell(
              onTap: () => ref
                  .read(workspaceStateProvider.notifier)
                  .toggleFloatingMidiKeyboard(),
              child: Icon(
                Icons.close,
                color: colors.onSurfaceVariant,
                size: 16,
              ),
            ),
          ],
        ),
      ),
    );
  }

  /// Every control in one row. Each has a fixed width, so long translations
  /// are cut off instead of pushing the others out; the synth menu takes the
  /// rest.
  Widget _buildControls(
    FloatingMidiKeyboardFieldState kState,
    IMap<int, UiGeneratorInstance> generators,
    int? generatorId,
  ) {
    final workspace = ref.read(workspaceStateProvider.notifier);
    final target = kState.knobTarget;
    const gap = SizedBox(width: 12);
    return Container(
      padding: const EdgeInsets.all(12),
      color: Theme.of(context).colorScheme.surfaceContainerLow,
      child: Row(
        children: [
          _buildStepControl(
            tr('piano-roll-octave'),
            '${kState.baseOctave}',
            () => workspace.setMidiKeyboardOctave(kState.baseOctave - 1),
            () => workspace.setMidiKeyboardOctave(kState.baseOctave + 1),
          ),
          gap,
          _buildKeySelector(
            kState.basePitchClass,
            workspace.setMidiKeyboardKey,
          ),
          gap,
          _buildStepControl(
            tr('piano-roll-range'),
            '${kState.keyRange}',
            () => workspace.setMidiKeyboardRange(kState.keyRange - 1),
            () => workspace.setMidiKeyboardRange(kState.keyRange + 1),
          ),
          gap,
          MidiKeyboardKnob(
            key: const ValueKey('midi-keyboard-velocity'),
            labelWidth: 66,
            label: MidiKeyboardLabel(tr('piano-roll-velocity')),
            value: kState.velocity.toDouble(),
            neutral: 100,
            min: 1,
            onChanged: (value) =>
                workspace.setMidiKeyboardVelocity(value.round()),
          ),
          gap,
          SustainPedalButton(
            isDown: _pedalLatched || _pedalKeyHeld,
            onPressed: () =>
                _setPedal(latched: !_pedalLatched, generatorId: generatorId),
          ),
          gap,
          MidiKeyboardKnob(
            key: const ValueKey('midi-keyboard-knob'),
            labelWidth: 126,
            label: PopupSelect<UiControllerTarget?>(
              value: target,
              isExpanded: true,
              menuMaxHeight: 320,
              tooltip: tr('piano-roll-knob-choose'),
              items: [
                for (final choice in {..._knobControllers, target})
                  PopupSelectItem(
                    value: choice,
                    label: controllerLabel(choice),
                  ),
                PopupSelectItem(
                  value: null,
                  label: tr('piano-roll-controller-other'),
                ),
              ],
              onChanged: _pickKnob,
            ),
            value: _controllerValue(target) * 127,
            neutral: _keyboard.neutralOf(target) * 127,
            onChanged: (value) =>
                _moveController(target, value / 127, generatorId),
          ),
          gap,
          Expanded(child: _buildSynthMenu(generators, generatorId)),
        ],
      ),
    );
  }

  Widget _buildSynthMenu(
    IMap<int, UiGeneratorInstance> generators,
    int? generatorId,
  ) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      height: 36,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      decoration: BoxDecoration(
        color: colors.surfaceContainerLowest,
        border: Border.all(color: colors.border),
        borderRadius: AppRadius.circular(AppRadius.xs),
      ),
      child: PopupSelect<int?>(
        value: generatorId,
        isExpanded: true,
        tooltip: tr('piano-roll-follow-track-help'),
        icon: Icon(Icons.arrow_drop_down, color: colors.primary),
        style: TextStyle(color: colors.primary, fontSize: 12),
        onChanged: ref
            .read(workspaceStateProvider.notifier)
            .setMidiKeyboardGenerator,
        items: [
          PopupSelectItem(value: null, label: tr('piano-roll-follow-track')),
          for (final MapEntry(:key, :value) in generators.entries)
            PopupSelectItem(value: key, label: _getGeneratorName(value)),
        ],
      ),
    );
  }

  /// The wheels and the keys.
  Widget _buildKeys(FloatingMidiKeyboardFieldState kState, int? generatorId) =>
      SizedBox(
        height: 120,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const SizedBox(width: 6),
            _buildWheel(
              _pitchBend,
              label: tr('piano-roll-pitch-wheel'),
              generatorId: generatorId,
              springsBack: true,
            ),
            _buildWheel(
              _modulation,
              label: tr('piano-roll-mod-wheel'),
              generatorId: generatorId,
            ),
            const SizedBox(width: 6),
            Expanded(
              child: _CustomVirtualKeyboard(
                startNote: kState.baseKey,
                totalKeys: kState.keyRange,
                activeNotes: _activeNotes,
                onNoteOn: (note) => _handleNoteOn(note, generatorId),
                onNoteOff: _handleNoteOff,
              ),
            ),
          ],
        ),
      );

  Widget _buildWheel(
    UiControllerTarget target, {
    required String label,
    required int? generatorId,
    bool springsBack = false,
  }) => MidiWheel(
    label: label,
    tooltip: controllerLabel(target),
    value: _controllerValue(target),
    neutral: _keyboard.neutralOf(target),
    springsBack: springsBack,
    onChanged: (value) => _moveController(target, value, generatorId),
  );

  Widget _buildStepControl(
    String label,
    String value,
    VoidCallback onDec,
    VoidCallback onInc,
  ) {
    final colors = Theme.of(context).colorScheme;
    return SizedBox(
      width: 88,
      child: Column(
        children: [
          Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: colors.onSurfaceVariant,
              fontSize: 10,
              fontWeight: FontWeight.bold,
            ),
          ),
          const SizedBox(height: 4),
          SizedBox(
            height: 32,
            child: Row(
              children: [
                InkWell(
                  onTap: onDec,
                  child: Icon(
                    Icons.remove_circle_outline,
                    color: colors.onSurfaceVariant,
                    size: 20,
                  ),
                ),
                const SizedBox(width: 6),
                Container(
                  width: 36,
                  alignment: Alignment.center,
                  child: Text(
                    value,
                    style: TextStyle(
                      color: colors.primary,
                      fontSize: 16,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ),
                const SizedBox(width: 6),
                InkWell(
                  onTap: onInc,
                  child: Icon(
                    Icons.add_circle_outline,
                    color: colors.onSurfaceVariant,
                    size: 20,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildKeySelector(int pitchClass, ValueChanged<int> onChanged) {
    final colors = Theme.of(context).colorScheme;
    return SizedBox(
      width: 66,
      child: Column(
        children: [
          Text(
            tr('piano-roll-key'),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: colors.onSurfaceVariant,
              fontSize: 10,
              fontWeight: FontWeight.bold,
            ),
          ),
          const SizedBox(height: 4),
          Container(
            height: 32,
            padding: const EdgeInsets.symmetric(horizontal: 8),
            decoration: BoxDecoration(
              color: colors.surfaceContainerLowest,
              border: Border.all(color: colors.border),
              borderRadius: AppRadius.circular(AppRadius.xs),
            ),
            child: PopupSelect<int>(
              value: pitchClass,
              icon: Icon(
                Icons.arrow_drop_down,
                color: colors.primary,
                size: 18,
              ),
              style: TextStyle(
                color: colors.primary,
                fontSize: 12,
                fontWeight: FontWeight.bold,
              ),
              onChanged: onChanged,
              items: [
                for (var pitch = 0; pitch < midiPitchClassNames.length; pitch++)
                  PopupSelectItem(
                    value: pitch,
                    label: midiPitchClassNames[pitch],
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  void _handleNoteOn(int note, int? generatorId) {
    setState(() => _activeNotes.add(note));
    final velocity = ref
        .read(workspaceStateProvider)
        .floatingMidiKeyboardState
        .velocity;
    _report(
      _keyboard.noteOn(note, velocity: velocity, generatorId: generatorId),
    );
  }

  void _handleNoteOff(int note) {
    setState(() => _activeNotes.remove(note));
    _report(_keyboard.noteOff(note));
  }

  void _report(Result<void> result) {
    if (result case Error(:final error)) {
      AppLogger.error('Failed to play the on-screen keyboard', error: error);
      ref.read(notificationProvider.notifier).error(error);
    }
  }
}

// ==== Custom Keyboard logic ====

class _CustomVirtualKeyboard extends StatelessWidget {
  final int startNote;
  final int totalKeys;
  final Set<int> activeNotes;
  final Function(int) onNoteOn;
  final Function(int) onNoteOff;

  const _CustomVirtualKeyboard({
    required this.startNote,
    required this.totalKeys,
    required this.activeNotes,
    required this.onNoteOn,
    required this.onNoteOff,
  });

  bool _isBlack(int note) {
    int n = note % 12;
    return n == 1 || n == 3 || n == 6 || n == 8 || n == 10;
  }

  /// The white key at or immediately below [note].
  ///
  /// Every black key has a white key right below it, so this walks back at
  /// most one semitone.
  int _whiteKeyAtOrBefore(int note) {
    var result = note;
    while (_isBlack(result) && result > 0) {
      result--;
    }
    return result;
  }

  /// The white key at or immediately above [note].
  int _whiteKeyAtOrAfter(int note) {
    var result = note;
    while (_isBlack(result) && result < 127) {
      result++;
    }
    return result;
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final lastNote = (startNote + totalKeys - 1).clamp(0, 127);

        // A piano is built from white keys: each black key sits in the gap
        // between the two white keys it belongs to. Striking a range that
        // starts or ends on a black key would leave that key without a gap,
        // so the drawn range is extended to the surrounding white keys.
        final firstDrawnNote = _whiteKeyAtOrBefore(startNote.clamp(0, 127));
        final lastDrawnNote = _whiteKeyAtOrAfter(lastNote);

        final whiteNotes = <int>[
          for (var note = firstDrawnNote; note <= lastDrawnNote; note++)
            if (!_isBlack(note)) note,
        ];
        if (whiteNotes.isEmpty) return const SizedBox.shrink();

        final whiteKeyWidth = constraints.maxWidth / whiteNotes.length;
        final blackKeyWidth = whiteKeyWidth * 0.62;
        final blackKeyHeight = constraints.maxHeight * 0.6;
        final whiteIndexByNote = <int, int>{
          for (var index = 0; index < whiteNotes.length; index++)
            whiteNotes[index]: index,
        };

        return Stack(
          children: [
            Row(
              children: [
                for (final note in whiteNotes)
                  _PianoKey(
                    note: note,
                    isBlack: false,
                    width: whiteKeyWidth,
                    height: constraints.maxHeight,
                    isPressed: activeNotes.contains(note),
                    onNoteOn: onNoteOn,
                    onNoteOff: onNoteOff,
                  ),
              ],
            ),
            for (var note = firstDrawnNote; note <= lastDrawnNote; note++)
              if (_isBlack(note))
                Positioned(
                  // Black keys are centred on the boundary of the white keys
                  // before and after them.
                  left:
                      (whiteIndexByNote[note - 1]! + 1) * whiteKeyWidth -
                      (blackKeyWidth / 2),
                  width: blackKeyWidth,
                  height: blackKeyHeight,
                  child: _PianoKey(
                    note: note,
                    isBlack: true,
                    width: blackKeyWidth,
                    height: blackKeyHeight,
                    isPressed: activeNotes.contains(note),
                    onNoteOn: onNoteOn,
                    onNoteOff: onNoteOff,
                  ),
                ),
          ],
        );
      },
    );
  }
}

class _PianoKey extends StatefulWidget {
  final int note;
  final bool isBlack;
  final bool isPressed;
  final double width;
  final double height;
  final Function(int) onNoteOn;
  final Function(int) onNoteOff;

  const _PianoKey({
    required this.note,
    required this.isBlack,
    required this.isPressed,
    required this.width,
    required this.height,
    required this.onNoteOn,
    required this.onNoteOff,
  });

  @override
  State<_PianoKey> createState() => _PianoKeyState();
}

class _PianoKeyState extends State<_PianoKey> {
  bool _touchActive = false;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final isActive = widget.isPressed || _touchActive;

    return Listener(
      onPointerDown: (_) {
        Focus.of(context).requestFocus();
        setState(() => _touchActive = true);
        widget.onNoteOn(widget.note);
      },
      onPointerUp: (_) {
        setState(() => _touchActive = false);
        widget.onNoteOff(widget.note);
      },
      onPointerCancel: (_) {
        setState(() => _touchActive = false);
        widget.onNoteOff(widget.note);
      },
      child: Container(
        width: widget.width,
        height: widget.height,
        decoration: BoxDecoration(
          color: isActive
              ? colors.primary
              : (widget.isBlack ? Colors.black : Colors.white),
          border: Border.all(color: Colors.black, width: 1),
          borderRadius: const BorderRadius.only(
            bottomLeft: Radius.circular(4),
            bottomRight: Radius.circular(4),
          ),
          boxShadow: [
            if (!isActive && widget.isBlack)
              const BoxShadow(
                color: Colors.black54,
                offset: Offset(1, 1),
                blurRadius: 1,
              ),
          ],
        ),
        child: Align(
          alignment: Alignment.bottomCenter,
          child: Padding(
            padding: const EdgeInsets.only(bottom: 6.0),
            child: Text(
              _getNoteLabel(widget.note),
              style: TextStyle(
                color: isActive
                    ? Colors.black
                    : (widget.isBlack ? Colors.white54 : Colors.grey.shade600),
                fontSize: 8,
                fontWeight: FontWeight.bold,
              ),
            ),
          ),
        ),
      ),
    );
  }

  String _getNoteLabel(int note) {
    // Only show C notes label to reduce clutter unless it's the very first note
    if (note % 12 == 0) return numToMidiKey(note);
    return "";
  }
}
