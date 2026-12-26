import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/piano_roll/view/scrollable_virtual_keyboard.dart';
import 'package:karbeat/src/rust/api/audio.dart' as audio_api;
import 'package:karbeat/src/rust/api/project.dart';

/// Piano keyboard that plays the instrument [generatorId], for hearing a
/// sound while shaping it.
class GeneratorPreviewKeyboard extends ConsumerStatefulWidget {
  const GeneratorPreviewKeyboard({
    super.key,
    required this.ctx,
    required this.generatorId,
  });

  final DawContext ctx;
  final int generatorId;

  @override
  ConsumerState<GeneratorPreviewKeyboard> createState() =>
      _GeneratorPreviewKeyboardState();
}

class _GeneratorPreviewKeyboardState
    extends ConsumerState<GeneratorPreviewKeyboard> {
  static const int _velocity = 100;

  final Set<int> _activeNotes = {};
  bool _closing = false;

  @override
  void deactivate() {
    // The keyboard releases its keys while it is disposed, when this state
    // can no longer rebuild.
    _closing = true;
    super.deactivate();
  }

  @override
  void activate() {
    super.activate();
    _closing = false;
  }

  @override
  void dispose() {
    for (final note in _activeNotes.toList()) {
      _send(note, isOn: false);
    }
    super.dispose();
  }

  Future<void> _send(int note, {required bool isOn}) async {
    final result = await attemptAsync(
      () => audio_api.playPreviewNoteGenerator(
        ctx: widget.ctx,
        generatorId: widget.generatorId,
        noteKey: note,
        velocity: _velocity,
        isOn: isOn,
      ),
    );
    if (!mounted) return;
    if (result case Error(:final error)) {
      ref.read(notificationProvider.notifier).error(error);
    }
  }

  void _noteOn(int note) {
    setState(() => _activeNotes.add(note));
    _send(note, isOn: true);
  }

  void _noteOff(int note) {
    if (_closing) return;
    setState(() => _activeNotes.remove(note));
    _send(note, isOn: false);
  }

  @override
  Widget build(BuildContext context) {
    return ScrollableVirtualKeyboard(
      height: 104,
      onNoteOn: _noteOn,
      onNoteOff: _noteOff,
      activeNotes: _activeNotes,
      initialCenterNote: 72,
    );
  }
}
