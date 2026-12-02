import 'package:flutter_riverpod/flutter_riverpod.dart';

/// What the master output scope in the workspace info bar draws.
enum MasterScopeMode { waveform, spectrum }

/// Read: `ref.watch(masterScopeModeProvider)`
/// Mutate: `ref.read(masterScopeModeProvider.notifier).toggle()`
final masterScopeModeProvider =
    NotifierProvider<MasterScopeModeNotifier, MasterScopeMode>(
      MasterScopeModeNotifier.new,
    );

class MasterScopeModeNotifier extends Notifier<MasterScopeMode> {
  @override
  MasterScopeMode build() => MasterScopeMode.waveform;

  /// Switches between the waveform and the spectrum.
  void toggle() {
    state = switch (state) {
      MasterScopeMode.waveform => MasterScopeMode.spectrum,
      MasterScopeMode.spectrum => MasterScopeMode.waveform,
    };
  }
}
