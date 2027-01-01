import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/presets.dart' as preset_api;
import 'package:karbeat/src/rust/api/project.dart';

/// Loads, saves, and deletes presets of a built-in plugin.
class PluginPresetBar extends ConsumerStatefulWidget {
  const PluginPresetBar({
    super.key,
    required this.target,
    required this.revision,
    required this.replace,
  });

  final UiPluginTarget target;

  /// Changes whenever all settings were replaced, which can change the preset.
  final int revision;

  /// Runs a function that replaces all settings of the plugin.
  final Future<bool> Function(Future<void> Function() change) replace;

  @override
  ConsumerState<PluginPresetBar> createState() => _PluginPresetBarState();
}

class _PluginPresetBarState extends ConsumerState<PluginPresetBar> {
  /// Null until they are listed for the first time.
  preset_api.UiPluginPresets? _presets;

  /// Whether a preset is being loaded.
  bool _isLoading = false;

  DawContext get _ctx => ref.read(projectProvider.notifier).dawContext;

  @override
  void initState() {
    super.initState();
    _list();
  }

  @override
  void didUpdateWidget(PluginPresetBar oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.revision != widget.revision) _list();
  }

  Future<void> _list() async {
    final result = await attemptAsync(
      () => preset_api.getPluginPresets(ctx: _ctx, target: widget.target),
    );
    if (!mounted) return;
    switch (result) {
      case Ok(:final value):
        setState(() => _presets = value);
      case Error(:final error):
        _report(error, tr('plugins-preset-list-failed'));
        // The default settings and saving still work.
        setState(
          () => _presets ??= const preset_api.UiPluginPresets(
            factory_: [],
            saved: [],
          ),
        );
    }
  }

  void _report(Exception error, String title) =>
      ref.read(notificationProvider.notifier).error(error, title: title);

  // ==========================================================================
  // LOADING
  // ==========================================================================

  Future<void> _load(Future<void> Function() change) async {
    if (_isLoading) return;
    setState(() => _isLoading = true);
    await widget.replace(change);
    if (mounted) setState(() => _isLoading = false);
  }

  Future<void> _loadDefault() => _load(
    () =>
        preset_api.loadDefaultPluginSettings(ctx: _ctx, target: widget.target),
  );

  Future<void> _loadFactory(int index) => _load(
    () => preset_api.loadFactoryPreset(
      ctx: _ctx,
      target: widget.target,
      index: index,
    ),
  );

  Future<void> _loadSaved(String name) => _load(
    () => preset_api.loadPluginPreset(
      ctx: _ctx,
      target: widget.target,
      name: name,
    ),
  );

  /// Loads the preset before or after the current one, all around the list.
  void _step(preset_api.UiPluginPresets presets, int direction) {
    final names = [
      for (final preset in presets.factory_) preset.name,
      ...presets.saved,
    ];
    final current = names.indexWhere((name) => name == presets.current);
    final from = current == -1 && direction < 0 ? 0 : current;
    final next = (from + direction) % names.length;
    final factoryCount = presets.factory_.length;
    if (next < factoryCount) {
      _loadFactory(next);
    } else {
      _loadSaved(names[next]);
    }
  }

  // ==========================================================================
  // SAVING AND DELETING
  // ==========================================================================

  Future<void> _save(preset_api.UiPluginPresets presets) async {
    final current = presets.current;
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _SavePresetDialog(
        initialName: presets.saved.contains(current) ? current! : '',
        existing: presets.saved,
        onSave: (name, {required replace}) => attemptAsync(
          () => preset_api.savePluginPreset(
            ctx: _ctx,
            target: widget.target,
            name: name,
            replace: replace,
          ),
        ),
      ),
    );
    if (saved == true && mounted) await _list();
  }

  Future<void> _delete(String name) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(tr('plugins-preset-delete-title', {'name': name})),
        content: Text(tr('plugins-preset-delete-message')),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: Text(tr('common-cancel')),
          ),
          FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: Theme.of(context).colorScheme.error,
              foregroundColor: Theme.of(context).colorScheme.onError,
            ),
            onPressed: () => Navigator.pop(context, true),
            child: Text(tr('plugins-preset-delete')),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;

    final result = await attemptAsync(
      () => preset_api.deletePluginPreset(
        ctx: _ctx,
        target: widget.target,
        name: name,
      ),
    );
    if (!mounted) return;
    if (result case Error(:final error)) {
      _report(error, tr('plugins-preset-delete-failed'));
    }
    await _list();
  }

  // ==========================================================================
  // MENU
  // ==========================================================================

  List<DropdownEntry> _entries(preset_api.UiPluginPresets presets) {
    final saved = [
      for (final name in presets.saved)
        DropdownItem(
          label: name,
          isChecked: name == presets.current,
          onSelected: () => _loadSaved(name),
        ),
    ];

    return [
      DropdownItem(
        label: tr('plugins-preset-default'),
        isChecked: false,
        onSelected: _loadDefault,
      ),
      const DropdownDivider(),
      ..._factoryEntries(presets),
      // A long menu keeps them together in one row.
      if (presets.factory_.isNotEmpty && saved.isNotEmpty)
        DropdownSubmenu(
          label: tr('plugins-preset-saved'),
          isChecked: presets.saved.contains(presets.current),
          entries: (_) => saved,
        )
      else
        ...saved,
      if (presets.factory_.isNotEmpty || saved.isNotEmpty)
        const DropdownDivider(),
      DropdownItem(
        label: tr('plugins-preset-save-as'),
        isChecked: false,
        onSelected: () => _save(presets),
      ),
      if (presets.saved.isNotEmpty)
        DropdownSubmenu(
          label: tr('plugins-preset-delete'),
          isChecked: false,
          entries: (_) => [
            for (final name in presets.saved)
              DropdownItem(label: name, onSelected: () => _delete(name)),
          ],
        ),
    ];
  }

  /// Presets of the plugin, in a submenu for each category that has a name.
  List<DropdownEntry> _factoryEntries(preset_api.UiPluginPresets presets) {
    final categories = <String, List<DropdownItem>>{};
    for (final (index, preset) in presets.factory_.indexed) {
      (categories[preset.category] ??= []).add(
        DropdownItem(
          label: preset.name,
          isChecked: preset.name == presets.current,
          onSelected: () => _loadFactory(index),
        ),
      );
    }

    return [
      for (final MapEntry(key: category, value: items) in categories.entries)
        if (category.isEmpty)
          ...items
        else
          DropdownSubmenu(
            label: category,
            isChecked: items.any((item) => item.isChecked ?? false),
            entries: (_) => items,
          ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final presets = _presets;
    final isNarrow = MediaQuery.sizeOf(context).width < 700;
    final canLoad = presets != null && !_isLoading;
    final canStep =
        canLoad && (presets.factory_.isNotEmpty || presets.saved.isNotEmpty);

    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        SizedBox(
          width: isNarrow ? 120 : 220,
          child: PluginDropdownButton(
            label: tr('plugins-preset'),
            value: presets == null
                ? ''
                : presets.current ?? tr('plugins-preset-none'),
            isEnabled: canLoad,
            entries: (_) => presets == null ? const [] : _entries(presets),
          ),
        ),
        // The menu does the same where there is no room for these.
        if (!isNarrow) ...[
          IconButton(
            onPressed: canStep ? () => _step(presets, -1) : null,
            tooltip: tr('plugins-preset-previous'),
            icon: const Icon(Icons.chevron_left),
          ),
          IconButton(
            onPressed: canStep ? () => _step(presets, 1) : null,
            tooltip: tr('plugins-preset-next'),
            icon: const Icon(Icons.chevron_right),
          ),
        ],
      ],
    );
  }
}

/// Asks for the name of a preset and saves it. Stays open when that fails, and
/// pops true once it worked.
class _SavePresetDialog extends StatefulWidget {
  const _SavePresetDialog({
    required this.initialName,
    required this.existing,
    required this.onSave,
  });

  final String initialName;
  final List<String> existing;
  final Future<Result<void>> Function(String name, {required bool replace})
  onSave;

  @override
  State<_SavePresetDialog> createState() => _SavePresetDialogState();
}

class _SavePresetDialogState extends State<_SavePresetDialog> {
  /// Characters that not every system allows in file names.
  static const _forbidden = r'/\:*?"<>|';

  late final _controller = TextEditingController(text: widget.initialName)
    ..selection = TextSelection(
      baseOffset: 0,
      extentOffset: widget.initialName.length,
    );
  bool _isSaving = false;

  /// Why the last attempt failed.
  String? _failure;

  String get _name => _controller.text.trim();

  bool get _isInvalid => _name.split('').any(_forbidden.contains);

  bool get _exists => widget.existing.contains(_name);

  bool get _canSave => _name.isNotEmpty && !_isInvalid && !_isSaving;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (!_canSave) return;
    setState(() {
      _isSaving = true;
      _failure = null;
    });
    final result = await widget.onSave(_name, replace: _exists);
    if (!mounted) return;
    switch (result) {
      case Ok():
        Navigator.pop(context, true);
      case Error(:final error):
        setState(() {
          _isSaving = false;
          _failure = '$error';
        });
    }
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: Text(tr('plugins-preset-save')),
    content: SizedBox(
      width: 360,
      child: TextField(
        controller: _controller,
        autofocus: true,
        enabled: !_isSaving,
        decoration: InputDecoration(
          labelText: tr('plugins-preset-name'),
          border: const OutlineInputBorder(),
          helperText: _exists
              ? tr('plugins-preset-exists', {'name': _name})
              : null,
          helperMaxLines: 3,
          errorText: _isInvalid
              ? tr('plugins-preset-name-invalid', {
                  'characters': _forbidden.split('').join(' '),
                })
              : _failure,
          errorMaxLines: 5,
        ),
        onChanged: (_) => setState(() => _failure = null),
        onSubmitted: (_) => _save(),
      ),
    ),
    actions: [
      TextButton(
        onPressed: _isSaving ? null : () => Navigator.pop(context),
        child: Text(tr('common-cancel')),
      ),
      FilledButton(
        onPressed: _canSave ? _save : null,
        child: Text(
          _exists ? tr('plugins-preset-replace') : tr('plugins-preset-save'),
        ),
      ),
    ],
  );
}
