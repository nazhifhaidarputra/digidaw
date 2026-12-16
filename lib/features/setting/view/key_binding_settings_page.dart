import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/input/input.dart';
import 'package:karbeat/core/input/shortcut_models.dart';
import 'package:karbeat/core/l10n/localizer.dart';

class KeyBindingSettingsPage extends ConsumerStatefulWidget {
  const KeyBindingSettingsPage({super.key});

  @override
  ConsumerState<KeyBindingSettingsPage> createState() =>
      _KeyBindingSettingsPageState();
}

class _KeyBindingSettingsPageState
    extends ConsumerState<KeyBindingSettingsPage> {
  final _searchController = TextEditingController();

  @override
  void initState() {
    super.initState();
    _searchController.addListener(_refresh);
  }

  @override
  void dispose() {
    _searchController
      ..removeListener(_refresh)
      ..dispose();
    super.dispose();
  }

  void _refresh() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final shortcutState = ref.watch(shortcutManagerProvider);
    final catalog = ref.watch(shortcutCatalogProvider);
    final manager = ref.read(shortcutManagerProvider.notifier);
    final active = manager.activeChords();
    final query = _searchController.text.trim().toLowerCase();
    final visible = catalog
        .where(
          (shortcut) =>
              query.isEmpty ||
              shortcut.title.toLowerCase().contains(query) ||
              shortcut.category.toLowerCase().contains(query),
        )
        .toList(growable: false);

    // Only the rows in view are built: every row formats its messages, and
    // building all of them made the page slow to open.
    return CustomScrollView(
      slivers: [
        SliverPadding(
          padding: const EdgeInsets.all(32),
          sliver: SliverConstrainedCrossAxis(
            maxExtent: 820,
            sliver: SliverMainAxisGroup(
              slivers: [
                SliverToBoxAdapter(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        tr('settings-menu-key-bindings'),
                        key: const ValueKey('settings-page-keyBinding'),
                        style: Theme.of(context).textTheme.headlineSmall,
                      ),
                      const SizedBox(height: 20),
                      Row(
                        children: [
                          Expanded(
                            child: TextField(
                              key: const ValueKey('shortcut-search'),
                              controller: _searchController,
                              decoration: InputDecoration(
                                labelText: tr('settings-keys-search'),
                                prefixIcon: Icon(Icons.search),
                                border: OutlineInputBorder(),
                              ),
                            ),
                          ),
                          const SizedBox(width: 12),
                          OutlinedButton.icon(
                            key: const ValueKey('reset-all-shortcuts'),
                            onPressed: shortcutState.overrides.isEmpty
                                ? null
                                : _confirmResetAll,
                            icon: const Icon(Icons.restart_alt),
                            label: Text(tr('settings-keys-reset-all')),
                          ),
                        ],
                      ),
                      const SizedBox(height: 20),
                      if (visible.isEmpty) Text(tr('settings-keys-no-match')),
                    ],
                  ),
                ),
                ..._buildGroups(visible, active, shortcutState.overrides),
                SliverToBoxAdapter(
                  child: Padding(
                    padding: const EdgeInsets.only(top: 16),
                    child: Text(
                      tr('settings-keys-capture-hint', {
                        'hint': shortcutSupportHint,
                      }),
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  /// One sliver group per category: its heading, then its rows on a card.
  List<Widget> _buildGroups(
    List<DawShortcut> shortcuts,
    IMap<String, ShortcutChord> active,
    IMap<String, ShortcutChord> overrides,
  ) {
    final theme = Theme.of(context);
    final cardShape = ShapeDecoration(
      color: theme.cardTheme.color ?? theme.colorScheme.surfaceContainerLow,
      shape:
          theme.cardTheme.shape ??
          RoundedRectangleBorder(
            borderRadius: AppRadius.circular(AppRadius.md),
          ),
    );
    final categories = shortcuts.map((shortcut) => shortcut.category).toSet();
    return [
      for (final category in categories)
        SliverMainAxisGroup(
          slivers: [
            SliverToBoxAdapter(
              child: Padding(
                padding: const EdgeInsets.only(top: 12, bottom: 6),
                child: Text(category, style: theme.textTheme.titleMedium),
              ),
            ),
            _rows(
              shortcuts
                  .where((item) => item.category == category)
                  .toList(growable: false),
              active,
              overrides,
              cardShape,
            ),
          ],
        ),
    ];
  }

  Widget _rows(
    List<DawShortcut> shortcuts,
    IMap<String, ShortcutChord> active,
    IMap<String, ShortcutChord> overrides,
    ShapeDecoration cardShape,
  ) {
    return DecoratedSliver(
      decoration: cardShape,
      sliver: SliverList.builder(
        itemCount: shortcuts.length,
        itemBuilder: (context, index) {
          final shortcut = shortcuts[index];
          // Splashes paint on the card, not under it.
          return Material(
            type: MaterialType.transparency,
            child: _ShortcutRow(
              shortcut: shortcut,
              activeChord: active[shortcut.id]!,
              overridden: overrides.containsKey(shortcut.id),
              onChange: () => _capture(shortcut),
              onReset: () => unawaited(
                ref
                    .read(shortcutManagerProvider.notifier)
                    .resetOne(shortcut.id),
              ),
            ),
          );
        },
      ),
    );
  }

  Future<void> _capture(DawShortcut shortcut) async {
    final chord = await showDialog<ShortcutChord>(
      context: context,
      builder: (context) => _ShortcutCaptureDialog(title: shortcut.title),
    );
    if (chord == null || !mounted) return;
    final result = await ref
        .read(shortcutManagerProvider.notifier)
        .remap(shortcut.id, chord);
    if (!mounted || result.isOk()) return;
    ScaffoldMessenger.of(
      context,
    ).showSnackBar(SnackBar(content: Text(result.err().toString())));
  }

  Future<void> _confirmResetAll() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(tr('settings-keys-reset-all-title')),
        content: Text(tr('settings-keys-reset-all-message')),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(tr('common-cancel')),
          ),
          FilledButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(tr('settings-keys-reset-all')),
          ),
        ],
      ),
    );
    if (confirmed == true) {
      await ref.read(shortcutManagerProvider.notifier).resetAll();
    }
  }
}

class _ShortcutRow extends StatelessWidget {
  const _ShortcutRow({
    required this.shortcut,
    required this.activeChord,
    required this.overridden,
    required this.onChange,
    required this.onReset,
  });

  final DawShortcut shortcut;
  final ShortcutChord activeChord;
  final bool overridden;
  final VoidCallback onChange;
  final VoidCallback onReset;

  @override
  Widget build(BuildContext context) {
    final defaultChord = ShortcutChord.fromActivator(shortcut.defaultKey);
    return ListTile(
      key: ValueKey('shortcut-${shortcut.id}'),
      title: Text(shortcut.title),
      subtitle: Text(
        tr('settings-keys-default', {'chord': shortcutLabel(defaultChord)}),
      ),
      trailing: Wrap(
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: 8,
        children: [
          Text(shortcutLabel(activeChord)),
          IconButton(
            tooltip: tr('settings-keys-reset', {'command': shortcut.title}),
            onPressed: overridden ? onReset : null,
            icon: const Icon(Icons.restart_alt),
          ),
          OutlinedButton(
            onPressed: onChange,
            child: Text(tr('settings-keys-change')),
          ),
        ],
      ),
    );
  }
}

class _ShortcutCaptureDialog extends StatefulWidget {
  const _ShortcutCaptureDialog({required this.title});

  final String title;

  @override
  State<_ShortcutCaptureDialog> createState() => _ShortcutCaptureDialogState();
}

class _ShortcutCaptureDialogState extends State<_ShortcutCaptureDialog> {
  final _focusNode = FocusNode();
  String? _error;

  @override
  void dispose() {
    _focusNode.dispose();
    super.dispose();
  }

  KeyEventResult _handleKey(FocusNode node, KeyEvent event) {
    if (event is! KeyDownEvent) return KeyEventResult.handled;
    if (event.logicalKey == LogicalKeyboardKey.escape) {
      Navigator.of(context).pop();
      return KeyEventResult.handled;
    }
    final keyboard = HardwareKeyboard.instance;
    final chord = ShortcutChord(
      logicalKeyId: event.logicalKey.keyId,
      control: keyboard.isControlPressed,
      shift: keyboard.isShiftPressed,
      alt: keyboard.isAltPressed,
      meta: keyboard.isMetaPressed,
    );
    if (!chord.isSupported) {
      setState(() {
        _error = shortcutSupportHint;
      });
      return KeyEventResult.handled;
    }
    Navigator.of(context).pop(chord);
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(tr('settings-keys-change-title', {'command': widget.title})),
      content: Focus(
        autofocus: true,
        focusNode: _focusNode,
        onKeyEvent: _handleKey,
        child: SizedBox(
          width: 360,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(Icons.keyboard, size: 40),
              const SizedBox(height: 12),
              Text(tr('settings-keys-press')),
              if (_error != null) ...[
                const SizedBox(height: 8),
                Text(
                  _error!,
                  key: const ValueKey('shortcut-capture-error'),
                  style: TextStyle(color: Theme.of(context).colorScheme.error),
                ),
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(tr('common-cancel')),
        ),
      ],
    );
  }
}
