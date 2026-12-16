import 'dart:async';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/master_scope_state.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/telemetry_polling_suppression.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/oklch.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/project.dart';

/// The master output drawn as a waveform or a spectrum. Clicking it switches
/// between the two.
///
/// Subscribes the engine's master scope while mounted and polls it at the
/// engine's ~30 Hz telemetry rate.
class MasterScope extends ConsumerStatefulWidget {
  const MasterScope({super.key});

  /// Mono frames of the waveform drawn across the scope's width.
  static const int waveformFrames = 1024;

  /// Spectrum bands drawn across the scope's width.
  static const int spectrumBands = 96;

  @override
  ConsumerState<MasterScope> createState() => _MasterScopeState();
}

class _MasterScopeState extends ConsumerState<MasterScope>
    with SingleTickerProviderStateMixin {
  static const _pollInterval = Duration(microseconds: 33333);

  /// How far a spectrum band falls per poll, so peaks fade instead of
  /// flickering.
  static const double _spectrumFall = 0.035;

  late final Ticker _ticker;
  late final DawContext _dawContext;
  final _frame = _ScopeFrame();
  Duration _lastPoll = -_pollInterval;

  @override
  void initState() {
    super.initState();
    _dawContext = ref.read(projectProvider.notifier).dawContext;
    _ticker = createTicker(_poll)..start();
    unawaited(_setSubscribed(true));
  }

  void _poll(Duration elapsed) {
    // Polling faster than the engine publishes would re-read one snapshot.
    if (elapsed - _lastPoll < _pollInterval) return;
    _lastPoll = elapsed;
    if (ref.read(telemetryPollingSuppressionProvider) != 0) return;
    final scope = getMasterScopeSync(
      ctx: _dawContext,
      waveformFrames: MasterScope.waveformFrames,
      bands: MasterScope.spectrumBands,
    );
    if (scope == null) return;
    _frame.update(scope, _spectrumFall);
  }

  Future<void> _setSubscribed(bool active) async {
    try {
      await setMasterScopeSubs(ctx: _dawContext, active: active);
    } catch (error, stackTrace) {
      AppLogger.error(
        'Could not update master scope subscription',
        error: error,
        stackTrace: stackTrace,
      );
      if (active && mounted) {
        ref
            .read(notificationProvider.notifier)
            .error(error, title: tr('workspace-master-scope-unavailable'));
      }
    }
  }

  @override
  void dispose() {
    unawaited(_setSubscribed(false));
    _ticker.dispose();
    _frame.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final mode = ref.watch(masterScopeModeProvider);
    final tooltip = switch (mode) {
      MasterScopeMode.waveform => tr('workspace-master-scope-waveform'),
      MasterScopeMode.spectrum => tr('workspace-master-scope-spectrum'),
    };

    return Tooltip(
      message: tooltip,
      waitDuration: const Duration(milliseconds: 600),
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: () => ref.read(masterScopeModeProvider.notifier).toggle(),
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: colors.surfaceContainerLowest,
              borderRadius: AppRadius.circular(AppRadius.xs),
              border: Border.all(color: colors.border),
            ),
            child: ClipRRect(
              borderRadius: AppRadius.inner(AppRadius.xs, 1),
              child: RepaintBoundary(
                child: CustomPaint(
                  size: Size.infinite,
                  painter: _MasterScopePainter(
                    frame: _frame,
                    mode: mode,
                    line: colors.primary,
                    grid: colors.outlineVariant.withValues(alpha: 0.5),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The latest scope data, repainting its listeners when it changes.
class _ScopeFrame extends ChangeNotifier {
  Float32List waveform = Float32List(0);
  final Float32List spectrum = Float32List(MasterScope.spectrumBands);
  bool _silent = true;

  void update(MasterScopeDto scope, double fall) {
    waveform = scope.waveform;
    var silent = true;
    final count = scope.spectrum.length < spectrum.length
        ? scope.spectrum.length
        : spectrum.length;
    for (var i = 0; i < count; i++) {
      final fallen = spectrum[i] - fall;
      final level = scope.spectrum[i];
      spectrum[i] = level > fallen ? level : (fallen > 0 ? fallen : 0);
      if (spectrum[i] > 0) silent = false;
    }
    for (final sample in waveform) {
      if (sample != 0) {
        silent = false;
        break;
      }
    }
    // A silent scope stays drawn as is; only changes repaint.
    if (silent && _silent) return;
    _silent = silent;
    notifyListeners();
  }
}

class _MasterScopePainter extends CustomPainter {
  final _ScopeFrame frame;
  final MasterScopeMode mode;
  final Color line;
  final Color grid;

  _MasterScopePainter({
    required this.frame,
    required this.mode,
    required this.line,
    required this.grid,
  }) : super(repaint: frame);

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    switch (mode) {
      case MasterScopeMode.waveform:
        _paintWaveform(canvas, size);
      case MasterScopeMode.spectrum:
        _paintSpectrum(canvas, size);
    }
  }

  void _paintWaveform(Canvas canvas, Size size) {
    final mid = size.height / 2;
    canvas.drawLine(
      Offset(0, mid),
      Offset(size.width, mid),
      Paint()
        ..color = grid
        ..strokeWidth = 1,
    );
    final samples = frame.waveform;
    if (samples.length < 2) return;

    final path = Path();
    final step = size.width / (samples.length - 1);
    for (var i = 0; i < samples.length; i++) {
      final sample = samples[i].clamp(-1.0, 1.0);
      final point = Offset(i * step, mid - sample * mid);
      if (i == 0) {
        path.moveTo(point.dx, point.dy);
      } else {
        path.lineTo(point.dx, point.dy);
      }
    }
    canvas.drawPath(
      path,
      Paint()
        ..color = line
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.2
        ..strokeJoin = StrokeJoin.round,
    );
  }

  void _paintSpectrum(Canvas canvas, Size size) {
    final bands = frame.spectrum;
    final width = size.width / bands.length;
    final gap = width > 3 ? 1.0 : 0.0;
    final paint = Paint()
      ..shader = OklchGradient.linear(
        begin: Alignment.bottomCenter,
        end: Alignment.topCenter,
        colors: [line.withValues(alpha: 0.55), line],
      ).createShader(Offset.zero & size);
    for (var i = 0; i < bands.length; i++) {
      final height = bands[i].clamp(0.0, 1.0) * size.height;
      if (height <= 0) continue;
      canvas.drawRect(
        Rect.fromLTWH(i * width, size.height - height, width - gap, height),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(_MasterScopePainter oldDelegate) =>
      oldDelegate.mode != mode ||
      oldDelegate.line != line ||
      oldDelegate.grid != grid ||
      oldDelegate.frame != frame;
}
