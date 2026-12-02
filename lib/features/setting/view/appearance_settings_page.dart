import 'dart:async';

import 'package:fast_immutable_collections/fast_immutable_collections.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/app_theme.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/setting/models/app_color_theme.dart';
import 'package:karbeat/features/setting/models/app_fonts.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';
import 'package:karbeat/features/setting/services/appearance_asset_service.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/services/font_preview_provider.dart';

class AppearanceSettingsPage extends ConsumerWidget {
  const AppearanceSettingsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final appearance = ref.watch(
      appearanceSettingsProvider.select(
        (state) => (
          themeMode: state.themeMode,
          palette: state.colorPalette,
          backgroundPath: state.backgroundImagePath,
          backgroundFit: state.backgroundFit,
          overlay: state.backgroundOverlayOpacity,
          font: state.font,
          fontFamily: state.fontFamily,
          colorThemes: state.colorThemes,
          colorThemeSource: state.colorThemeSource,
          customColorThemePaths: state.customColorThemePaths,
        ),
      ),
    );
    final notifier = ref.read(appearanceSettingsProvider.notifier);
    final colorThemeSources = [
      ...AppearanceAssetService.bundledColorThemes,
      ...appearance.customColorThemePaths,
    ];
    final usesColorTheme = appearance.colorThemeSource != null;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(32),
      child: Align(
        alignment: Alignment.topLeft,
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 720),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                tr('settings-menu-appearance'),
                key: const ValueKey('settings-page-appearance'),
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              const SizedBox(height: 24),
              Text(
                tr('settings-appearance-color-theme'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              LayoutBuilder(
                builder: (context, constraints) {
                  final menu = _ColorThemeMenu(
                    themes: [
                      for (final source in colorThemeSources)
                        if (appearance.colorThemes[source] case final theme?)
                          (
                            source: source,
                            theme: theme,
                            removable: appearance.customColorThemePaths
                                .contains(source),
                          ),
                    ],
                    selected: appearance.colorThemeSource,
                    onSelected: (source) =>
                        unawaited(notifier.setColorTheme(source)),
                    onRemove: (source) =>
                        unawaited(_removeColorTheme(context, ref, source)),
                  );
                  final load = FilledButton.tonalIcon(
                    key: const ValueKey('choose-color-theme'),
                    onPressed: () => unawaited(notifier.chooseColorThemeFile()),
                    icon: const Icon(Icons.palette_outlined),
                    label: Text(tr('settings-appearance-load-theme')),
                  );
                  // A narrow page leaves the menu too little room beside
                  // the button, so the button goes below it.
                  if (constraints.maxWidth < 480) {
                    return Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [menu, const SizedBox(height: 8), load],
                    );
                  }
                  return Row(
                    children: [
                      Expanded(child: menu),
                      const SizedBox(width: 12),
                      load,
                    ],
                  );
                },
              ),
              if (usesColorTheme) ...[
                const SizedBox(height: 12),
                Text(tr('settings-appearance-color-theme-help')),
              ],
              const SizedBox(height: 28),
              Text(
                tr('settings-appearance-theme-mode'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              SegmentedButton<AppThemeMode>(
                segments: [
                  ButtonSegment(
                    value: AppThemeMode.system,
                    icon: Icon(Icons.brightness_auto),
                    label: Text(tr('settings-appearance-mode-system')),
                  ),
                  ButtonSegment(
                    value: AppThemeMode.light,
                    icon: Icon(Icons.light_mode_outlined),
                    label: Text(tr('settings-appearance-mode-light')),
                  ),
                  ButtonSegment(
                    value: AppThemeMode.dark,
                    icon: Icon(Icons.dark_mode_outlined),
                    label: Text(tr('settings-appearance-mode-dark')),
                  ),
                ],
                selected: {appearance.themeMode},
                onSelectionChanged: usesColorTheme
                    ? null
                    : (selection) {
                        unawaited(notifier.setThemeMode(selection.single));
                      },
              ),
              const SizedBox(height: 28),
              Text(
                tr('settings-appearance-accent'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 10,
                runSpacing: 10,
                children: AppColorPalette.values
                    .map((palette) {
                      final selected = palette == appearance.palette;
                      return ChoiceChip(
                        key: ValueKey('palette-${palette.name}'),
                        selected: selected,
                        avatar: CircleAvatar(
                          backgroundColor: AppTheme.seedColor(palette),
                        ),
                        label: Text(_paletteLabel(palette)),
                        onSelected: usesColorTheme
                            ? null
                            : (_) {
                                unawaited(notifier.setColorPalette(palette));
                              },
                      );
                    })
                    .toList(growable: false),
              ),
              const SizedBox(height: 32),
              Text(
                tr('settings-appearance-background'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              Text(
                appearance.backgroundPath == null
                    ? tr('settings-appearance-background-default')
                    : _fileName(appearance.backgroundPath!),
                key: const ValueKey('background-file-name'),
                overflow: TextOverflow.ellipsis,
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  FilledButton.tonalIcon(
                    key: const ValueKey('choose-background'),
                    onPressed: () =>
                        unawaited(notifier.chooseBackgroundImage()),
                    icon: const Icon(Icons.image_outlined),
                    label: Text(tr('settings-appearance-background-choose')),
                  ),
                  OutlinedButton.icon(
                    key: const ValueKey('clear-background'),
                    onPressed: appearance.backgroundPath == null
                        ? null
                        : () => unawaited(notifier.clearBackgroundImage()),
                    icon: const Icon(Icons.restart_alt),
                    label: Text(tr('settings-audio-metronome-use-default')),
                  ),
                ],
              ),
              const SizedBox(height: 16),
              DropdownButtonFormField<AppBackgroundFit>(
                key: const ValueKey('background-fit'),
                initialValue: appearance.backgroundFit,
                decoration: InputDecoration(
                  labelText: tr('settings-appearance-background-fit'),
                ),
                items: AppBackgroundFit.values
                    .map(
                      (fit) => DropdownMenuItem(
                        value: fit,
                        child: Text(_backgroundFitLabel(fit)),
                      ),
                    )
                    .toList(growable: false),
                onChanged: (fit) {
                  if (fit != null) unawaited(notifier.setBackgroundFit(fit));
                },
              ),
              const SizedBox(height: 16),
              Text(
                tr('settings-appearance-overlay', {
                  'percent': (appearance.overlay * 100).round(),
                }),
              ),
              Slider(
                key: const ValueKey('background-overlay'),
                value: appearance.overlay,
                min: 0,
                max: 0.9,
                divisions: 18,
                label: '${(appearance.overlay * 100).round()}%',
                onChanged: (value) {
                  unawaited(notifier.setBackgroundOverlayOpacity(value));
                },
              ),
              const SizedBox(height: 28),
              Text(
                tr('settings-appearance-font'),
                style: Theme.of(context).textTheme.titleMedium,
              ),
              const SizedBox(height: 8),
              _FontMenu(
                font: appearance.font,
                fontFamily: appearance.fontFamily,
                onSelected: (font) => unawaited(notifier.setFont(font)),
              ),
              const SizedBox(height: 8),
              FilledButton.tonalIcon(
                key: const ValueKey('choose-font'),
                onPressed: () => unawaited(notifier.chooseCustomFont()),
                icon: const Icon(Icons.font_download_outlined),
                label: Text(tr('settings-appearance-font-choose')),
              ),
              const SizedBox(height: 24),
              Card(
                child: Padding(
                  padding: EdgeInsets.all(20),
                  child: Text(tr('settings-appearance-assets-help')),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

typedef _ColorThemeEntry = ({
  String source,
  AppColorTheme theme,
  bool removable,
});

/// Picks the colour theme. Themes loaded from a file have a remove button in
/// the open menu.
class _ColorThemeMenu extends StatelessWidget {
  const _ColorThemeMenu({
    required this.themes,
    required this.selected,
    required this.onSelected,
    required this.onRemove,
  });

  final List<_ColorThemeEntry> themes;

  /// Source of the active theme; null is Default.
  final String? selected;
  final ValueChanged<String?> onSelected;
  final ValueChanged<String> onRemove;

  @override
  Widget build(BuildContext context) {
    return DropdownButtonFormField<String?>(
      key: const ValueKey('color-theme-menu'),
      initialValue: selected,
      isExpanded: true,
      decoration: InputDecoration(labelText: tr('settings-appearance-theme')),
      items: [
        DropdownMenuItem(
          key: ValueKey('color-theme-default'),
          value: null,
          child: _ColorThemeLabel(name: tr('common-default')),
        ),
        for (final entry in themes)
          DropdownMenuItem(
            key: ValueKey('color-theme-${entry.source}'),
            value: entry.source,
            child: _ColorThemeLabel(
              name: entry.theme.name,
              color: entry.theme.primary,
              tooltip: entry.removable ? entry.source : null,
              trailing: entry.removable
                  ? Builder(
                      builder: (menuContext) => IconButton(
                        key: ValueKey('remove-color-theme-${entry.source}'),
                        tooltip: tr('settings-appearance-theme-remove'),
                        visualDensity: VisualDensity.compact,
                        icon: const Icon(Icons.close, size: 18),
                        onPressed: () {
                          // Close the menu first so the warning is not
                          // shown behind it.
                          Navigator.of(menuContext).pop();
                          onRemove(entry.source);
                        },
                      ),
                    )
                  : null,
            ),
          ),
      ],
      // The closed menu shows the active theme without its remove button.
      selectedItemBuilder: (context) => [
        _ColorThemeLabel(name: tr('common-default')),
        for (final entry in themes)
          _ColorThemeLabel(name: entry.theme.name, color: entry.theme.primary),
      ],
      onChanged: onSelected,
    );
  }
}

class _ColorThemeLabel extends StatelessWidget {
  const _ColorThemeLabel({
    required this.name,
    this.color,
    this.tooltip,
    this.trailing,
  });

  final String name;

  /// Swatch of the theme's primary colour; Default has none.
  final Color? color;
  final String? tooltip;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final swatch = color;
    final label = Text(name, overflow: TextOverflow.ellipsis);
    return Row(
      children: [
        if (swatch == null)
          const Icon(Icons.palette_outlined, size: 18)
        else
          CircleAvatar(radius: 9, backgroundColor: swatch),
        const SizedBox(width: 12),
        Expanded(
          child: tooltip == null
              ? label
              : Tooltip(message: tooltip, child: label),
        ),
        ?trailing,
      ],
    );
  }
}

/// Asks before removing a loaded theme file from the theme menu.
Future<void> _removeColorTheme(
  BuildContext context,
  WidgetRef ref,
  String source,
) async {
  final appearance = ref.read(appearanceSettingsProvider);
  final name = appearance.colorThemes[source]?.name ?? _fileName(source);
  final active = appearance.colorThemeSource == source;
  final confirmed = await showDialog<bool>(
    context: context,
    builder: (dialogContext) => AlertDialog(
      key: const ValueKey('remove-color-theme-dialog'),
      title: Text(tr('settings-appearance-theme-remove-title')),
      content: Text(
        tr('settings-appearance-theme-remove-message', {
          'name': name,
          'active': active ? 'yes' : 'no',
          'file': _fileName(source),
        }),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(dialogContext).pop(false),
          child: Text(tr('common-cancel')),
        ),
        FilledButton(
          key: const ValueKey('confirm-remove-color-theme'),
          onPressed: () => Navigator.of(dialogContext).pop(true),
          child: Text(tr('common-remove')),
        ),
      ],
    ),
  );
  if (confirmed != true) return;
  await ref.read(appearanceSettingsProvider.notifier).removeColorTheme(source);
}

String _paletteLabel(AppColorPalette palette) => switch (palette) {
  AppColorPalette.purple => tr('settings-appearance-palette-purple'),
  AppColorPalette.blue => tr('settings-appearance-palette-blue'),
  AppColorPalette.teal => tr('settings-appearance-palette-teal'),
  AppColorPalette.orange => tr('settings-appearance-palette-orange'),
  AppColorPalette.red => tr('settings-appearance-palette-red'),
  AppColorPalette.green => tr('settings-appearance-palette-green'),
  AppColorPalette.pink => tr('settings-appearance-palette-pink'),
  AppColorPalette.cyan => tr('settings-appearance-palette-cyan'),
  AppColorPalette.indigo => tr('settings-appearance-palette-indigo'),
  AppColorPalette.amber => tr('settings-appearance-palette-amber'),
  AppColorPalette.lime => tr('settings-appearance-palette-lime'),
  AppColorPalette.magenta => tr('settings-appearance-palette-magenta'),
  AppColorPalette.graphite => tr('settings-appearance-palette-graphite'),
};

String _backgroundFitLabel(AppBackgroundFit fit) => switch (fit) {
  AppBackgroundFit.cover => tr('settings-appearance-fit-cover'),
  AppBackgroundFit.contain => tr('settings-appearance-fit-contain'),
  AppBackgroundFit.fill => tr('settings-appearance-fit-fill'),
};

/// One font the menu offers.
typedef _FontEntry = ({
  AppFontChoice value,
  String label,

  /// Family to show [label] in, or null for the interface font.
  String? previewFamily,
});

/// Picks the interface font: the system font, the bundled fonts, and the
/// loaded font file when one is in use.
///
/// The closed field shows only the current font. The list is built when the
/// menu opens, and only its visible rows are laid out, each in its own font
/// once that preview has loaded (see [FontPreviewNotifier]). A menu that
/// laid out every family up front, as `DropdownMenu` does even while closed,
/// made the Appearance page slow to open.
class _FontMenu extends StatefulWidget {
  const _FontMenu({
    required this.font,
    required this.fontFamily,
    required this.onSelected,
  });

  /// The font in use.
  final AppFontChoice font;

  /// The family the theme uses for [font]; for the system font, the name
  /// the desktop gave.
  final String? fontFamily;

  final ValueChanged<AppFontChoice> onSelected;

  @override
  State<_FontMenu> createState() => _FontMenuState();
}

class _FontMenuState extends State<_FontMenu> {
  final _controller = MenuController();

  String _label(AppFontChoice font) => switch (font) {
    SystemFontChoice() when widget.fontFamily != null => tr(
      'settings-appearance-font-system-named',
      {'family': widget.fontFamily!},
    ),
    SystemFontChoice() => tr('settings-appearance-font-system'),
    BundledFontChoice(:final family) when family == AppFonts.defaultFamily =>
      tr('settings-appearance-font-default', {'family': family}),
    BundledFontChoice(:final family) => family,
    FileFontChoice(:final path) => tr('settings-appearance-font-file', {
      'file': _fileName(path),
    }),
  };

  void _select(AppFontChoice choice) {
    _controller.close();
    if (choice != widget.font) widget.onSelected(choice);
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) => MenuAnchor(
        controller: _controller,
        crossAxisUnconstrained: false,
        menuChildren: [
          _FontList(
            width: constraints.maxWidth,
            current: widget.font,
            labelOf: _label,
            onSelected: _select,
          ),
        ],
        builder: (context, controller, _) => InkWell(
          key: const ValueKey('font-menu'),
          onTap: () =>
              controller.isOpen ? controller.close() : controller.open(),
          child: InputDecorator(
            decoration: InputDecoration(
              labelText: tr('settings-appearance-font'),
              suffixIcon: Icon(
                controller.isOpen ? Icons.arrow_drop_up : Icons.arrow_drop_down,
              ),
            ),
            child: Text(
              _label(widget.font),
              key: const ValueKey('font-menu-current'),
              overflow: TextOverflow.ellipsis,
            ),
          ),
        ),
      ),
    );
  }
}

/// The open font menu: a search field over a lazily built list.
class _FontList extends ConsumerStatefulWidget {
  const _FontList({
    required this.width,
    required this.current,
    required this.labelOf,
    required this.onSelected,
  });

  final double width;
  final AppFontChoice current;
  final String Function(AppFontChoice font) labelOf;
  final ValueChanged<AppFontChoice> onSelected;

  @override
  ConsumerState<_FontList> createState() => _FontListState();
}

class _FontListState extends ConsumerState<_FontList> {
  static const double _height = 360;
  static const double _rowHeight = 40;

  final _search = TextEditingController();

  @override
  void initState() {
    super.initState();
    _search.addListener(_refresh);
  }

  @override
  void dispose() {
    _search
      ..removeListener(_refresh)
      ..dispose();
    super.dispose();
  }

  void _refresh() => setState(() {});

  List<_FontEntry> _entries(ISet<String> previews) {
    final current = widget.current;
    return [
      (
        value: const AppFontChoice.system(),
        label: widget.labelOf(const AppFontChoice.system()),
        previewFamily: null,
      ),
      for (final family in AppFonts.bundled)
        (
          value: AppFontChoice.bundled(family),
          label: widget.labelOf(AppFontChoice.bundled(family)),
          previewFamily: previews.contains(family)
              ? FontPreviewNotifier.previewFamily(family)
              : null,
        ),
      if (current is FileFontChoice)
        (
          value: current,
          label: widget.labelOf(current),
          previewFamily: ref.read(appearanceSettingsProvider).fontFamily,
        ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final query = _search.text.trim().toLowerCase();
    final entries = _entries(ref.watch(fontPreviewProvider))
        .where((entry) => entry.label.toLowerCase().contains(query))
        .toList(growable: false);
    final colors = Theme.of(context).colorScheme;

    return SizedBox(
      width: widget.width,
      height: _height,
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 8, 12, 4),
            child: TextField(
              key: const ValueKey('font-search'),
              controller: _search,
              autofocus: true,
              decoration: InputDecoration(
                isDense: true,
                prefixIcon: const Icon(Icons.search),
                hintText: tr('settings-appearance-font-search'),
              ),
              onSubmitted: (_) {
                if (entries.isNotEmpty) widget.onSelected(entries.first.value);
              },
            ),
          ),
          Expanded(
            child: ListView.builder(
              // The menu panel scrolls with the primary controller already.
              primary: false,
              itemCount: entries.length,
              itemExtent: _rowHeight,
              itemBuilder: (context, index) {
                final entry = entries[index];
                final selected = entry.value == widget.current;
                return InkWell(
                  onTap: () => widget.onSelected(entry.value),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 16),
                    child: Row(
                      children: [
                        Expanded(
                          child: Text(
                            entry.label,
                            key: ValueKey('font-entry-${entry.label}'),
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(
                              fontFamily: entry.previewFamily,
                              color: selected ? colors.primary : null,
                            ),
                          ),
                        ),
                        if (selected)
                          Icon(Icons.check, size: 18, color: colors.primary),
                      ],
                    ),
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

String _fileName(String path) {
  final segments = path.replaceAll('\\', '/').split('/');
  return segments.lastWhere(
    (segment) => segment.isNotEmpty,
    orElse: () => path,
  );
}
