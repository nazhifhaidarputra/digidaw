import 'package:flutter/material.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_modulation.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/generated/plugins/plugins.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// The patch, the modulation, and the edits that the sections of the Wavi
/// screen share.
mixin WaviEditing<T extends AbstractPluginScreen>
    on AbstractPluginScreenState<T>, PluginControls<T> {
  static const int matrixRows = 32;

  static final Map<String, plugin_api.UiPluginParameter> _specs = {
    for (final spec in WaviSpecs.allParameters) spec.path: spec,
  };

  late final wavi_api.UiWaviCatalog catalog = wavi_api.waviCatalog();

  late final Map<int, wavi_api.UiWaviDestination> _destinations = {
    for (final destination in catalog.destinations)
      destination.paramId: destination,
  };

  /// What Wavi saves besides its parameters; `null` until it has loaded.
  wavi_api.UiWaviPatch? patch;

  /// Why the patch could not be loaded.
  Exception? patchError;

  List<WaviRow> _rows = const [];

  /// The last edit of the patch, which the next one waits for.
  Future<void> _lastEdit = Future.value();
  int _openEdits = 0;

  int get generatorId => switch (widget.target) {
    plugin_api.UiPluginTarget_Generator(:final field0) => field0,
    _ => throw StateError('Wavi is an instrument, not an effect'),
  };

  @override
  void initState() {
    super.initState();
    loadPatch();
  }

  @override
  void onParametersUpdated() {
    super.onParametersUpdated();
    _rows = [for (var index = 0; index < matrixRows; index++) _readRow(index)];
  }

  // ==========================================================================
  // PARAMETERS
  // ==========================================================================

  /// The parameter at [path], such as `osc0/level_db`.
  plugin_api.UiPluginParameter spec(String path) =>
      _specs[path] ?? (throw ArgumentError.value(path, 'path'));

  /// Name of a parameter without a [word] its surroundings already say.
  String nameWithout(String path, String word) =>
      spec(path).name.replaceFirst(word, '').trim();

  /// Knob that modulation sources can be dropped on.
  Widget waviKnob(
    String path, {
    required String Function(double value) format,
    KnobTaper taper = KnobTaper.linear,
    double diameter = 46,
    String? label,
  }) {
    final parameter = spec(path);
    final destination = _destinations[parameter.id];
    if (destination == null) {
      return knob(
        parameter,
        format: format,
        taper: taper,
        diameter: diameter,
        label: label,
      );
    }

    final rows = rowsTo(destination.index);
    final position = taper.toPosition(
      valueOf(parameter),
      parameter.min,
      parameter.max,
    );
    return ModulationTarget(
      name: destination.name,
      rows: rows,
      sources: catalog.sources,
      onAssign: (source) => assign(source, destination.index),
      onAmount: (row, amount) => moveTo(rowSpec(row, 'amount'), amount),
      onAmountStart: (row) => beginParameterEdit(rowSpec(row, 'amount').id),
      onAmountEnd: (row) => endParameterEdit(rowSpec(row, 'amount').id),
      onRemove: clearRow,
      child: knob(
        parameter,
        format: format,
        taper: taper,
        diameter: diameter,
        label: label,
        range: modulatedRange(position, rows),
      ),
    );
  }

  // ==========================================================================
  // MODULATION
  // ==========================================================================

  List<WaviRow> get rows => _rows;

  plugin_api.UiPluginParameter rowSpec(int row, String id) =>
      spec('mod$row/$id');

  WaviRow _readRow(int index) {
    int whole(String id) => valueOf(rowSpec(index, id)).round();
    return (
      index: index,
      enabled: flagOf(rowSpec(index, 'on')),
      source: whole('source'),
      destination: whole('destination'),
      amount: valueOf(rowSpec(index, 'amount')),
    );
  }

  /// Rows of the matrix that move [destination].
  List<WaviRow> rowsTo(int destination) => [
    for (final row in _rows)
      if (row.source != 0 && row.destination == destination) row,
  ];

  /// Lets [source] move [destination]. The engine picks the matrix row.
  Future<void> assign(int source, int destination) async {
    if (rowsTo(destination).any((row) => row.source == source)) return;
    final result = await attemptAsync(
      () => wavi_api.assignWaviModulation(
        ctx: ctx,
        generatorId: generatorId,
        source: source,
        destination: destination,
        amount: isBipolarSource(source) ? 0.25 : 0.5,
      ),
    );
    if (result case Error(:final error)) {
      _report(error, tr('plugins-wavi-assign-failed'));
    }
  }

  void clearRow(int row) {
    setOnce(rowSpec(row, 'source'), 0);
    setOnce(rowSpec(row, 'destination'), 0);
  }

  // ==========================================================================
  // PATCH
  // ==========================================================================

  Future<void> loadPatch() async {
    final result = await attemptAsync(
      () => wavi_api.getWaviPatch(ctx: ctx, generatorId: generatorId),
    );
    if (!mounted) return;
    setState(() {
      switch (result) {
        case Ok(:final value):
          patch = value;
          patchError = null;
        case Error(:final error):
          patchError = error;
      }
    });
  }

  /// Runs an edit of the patch after the ones before it, and shows what came
  /// of it. Returns whether it worked; a failure is reported.
  Future<bool> editPatch(Future<void> Function() edit) {
    _openEdits++;
    final done = _lastEdit.then((_) => _runEdit(edit));
    _lastEdit = done;
    return done;
  }

  Future<bool> _runEdit(Future<void> Function() edit) async {
    final result = await attemptAsync(edit);
    _openEdits--;
    if (!mounted) return false;
    if (result case Error(:final error)) {
      _report(error, tr('plugins-wavi-edit-failed'));
    }
    // With more edits to come, the patch would show a state they replace.
    if (_openEdits == 0) await loadPatch();
    return result.isOk();
  }

  Future<void> undoEdit() =>
      _stepHistory(ref.read(projectProvider.notifier).undoLastAction);

  Future<void> redoEdit() =>
      _stepHistory(ref.read(projectProvider.notifier).redoLastAction);

  Future<void> _stepHistory(Future<Result<void>> Function() step) async {
    await step();
    if (mounted) await loadPatch();
  }

  void _report(Exception error, String title) {
    if (!mounted) return;
    ref.read(notificationProvider.notifier).error(error, title: title);
  }
}
