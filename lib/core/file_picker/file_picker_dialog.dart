import 'dart:async';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/file_picker/file_browser_service.dart';
import 'package:karbeat/core/file_picker/file_preview.dart';
import 'package:karbeat/core/file_picker/file_type_filter.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/formatter.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/popup_select.dart';
import 'package:path/path.dart' as p;

enum FilePickerMode { open, save, folder }

/// The paths the user chose, and the folder to open in next time.
typedef FilePickerChoice = ({List<String> paths, String folder});

enum _SortColumn { name, size, modified }

/// The app's own file picker. Pops a [FilePickerChoice], or null when
/// cancelled.
class FilePickerDialog extends ConsumerStatefulWidget {
  const FilePickerDialog({
    super.key,
    required this.mode,
    required this.title,
    required this.confirmLabel,
    this.filters = const [],
    this.suggestedName = '',
    this.startFolder,
    this.allowsMultiple = false,
  });

  final FilePickerMode mode;
  final String title;
  final String confirmLabel;

  /// Kinds of files offered. Empty when choosing a folder.
  final List<FileTypeFilter> filters;

  /// File name filled in when saving.
  final String suggestedName;

  /// Folder shown first; the home folder when null or missing.
  final String? startFolder;

  /// Whether Ctrl and Shift clicks choose several files to open.
  final bool allowsMultiple;

  @override
  ConsumerState<FilePickerDialog> createState() => _FilePickerDialogState();
}

class _FilePickerDialogState extends ConsumerState<FilePickerDialog> {
  static const _rowHeight = 32.0;
  static const _previewWidth = 240.0;
  static const _doubleClick = Duration(milliseconds: 400);

  /// Characters Windows rejects in a file name, besides path separators.
  static final _windowsReserved = RegExp(r'[<>:"|?*]');

  final _pathController = TextEditingController();
  final _nameController = TextEditingController();
  final _searchController = TextEditingController();
  final _scrollController = ScrollController();
  final _listFocus = FocusNode(debugLabel: 'File picker list');

  List<FilePlace> _places = const [];
  String _folder = '';
  List<FileEntry> _entries = const [];
  bool _isLoading = true;

  /// Why [_folder] could not be listed.
  String? _folderError;

  /// Why the typed path or name was refused.
  String? _inputError;

  /// Counts folder changes, so a slow listing cannot replace a newer one.
  int _request = 0;

  String? _selected;

  /// Paths of all files chosen with Ctrl or Shift; empty when only [_selected]
  /// is.
  final Set<String> _marked = {};
  DateTime? _selectedAt;
  int _filterIndex = 0;
  bool _showHidden = false;
  _SortColumn _sortColumn = _SortColumn.name;
  bool _ascending = true;

  FileBrowserService get _service => ref.read(fileBrowserServiceProvider);
  FileTypeFilter? get _filter => widget.filters.elementAtOrNull(_filterIndex);

  @override
  void initState() {
    super.initState();
    final name = widget.suggestedName;
    final extension = p.extension(name);
    // Typing replaces the name and leaves the extension.
    _nameController.value = TextEditingValue(
      text: name,
      selection: TextSelection(
        baseOffset: 0,
        extentOffset: name.length - extension.length,
      ),
    );
    unawaited(_start());
  }

  @override
  void dispose() {
    _pathController.dispose();
    _nameController.dispose();
    _searchController.dispose();
    _scrollController.dispose();
    _listFocus.dispose();
    super.dispose();
  }

  Future<void> _start() async {
    unawaited(
      _service.places().then((places) {
        if (mounted) setState(() => _places = places);
      }),
    );
    final start = widget.startFolder;
    final exists =
        start != null &&
        await _service.typeOf(start) == FileSystemEntityType.directory;
    if (mounted) await _openFolder(exists ? start : _service.home);
  }

  Future<void> _openFolder(String folder) async {
    final request = ++_request;
    setState(() {
      _folder = p.normalize(folder);
      _pathController.text = _folder;
      _searchController.clear();
      _isLoading = true;
      _folderError = null;
      _inputError = null;
      _selected = null;
      _marked.clear();
      _entries = const [];
    });
    final result = await _service.list(_folder);
    if (!mounted || request != _request) return;
    setState(() {
      _isLoading = false;
      switch (result) {
        case Ok(:final value):
          _entries = value;
        case Error():
          _folderError = tr('common-file-unreadable');
      }
    });
    if (_scrollController.hasClients) _scrollController.jumpTo(0);
  }

  void _openParent() {
    final parent = p.dirname(_folder);
    if (parent != _folder) unawaited(_openFolder(parent));
  }

  /// The entries to show, folders first.
  List<FileEntry> get _visibleEntries {
    final query = _searchController.text.trim().toLowerCase();
    final direction = _ascending ? 1 : -1;
    return _entries.where((entry) {
      if (!_showHidden && entry.name.startsWith('.')) return false;
      if (query.isNotEmpty && !entry.name.toLowerCase().contains(query)) {
        return false;
      }
      if (entry.isFolder) return true;
      return widget.mode != FilePickerMode.folder &&
          (_filter?.accepts(entry.name) ?? true);
    }).toList()..sort((a, b) {
      if (a.isFolder != b.isFolder) return a.isFolder ? -1 : 1;
      final byColumn = switch (_sortColumn) {
        _SortColumn.name => 0,
        _SortColumn.size => a.size.compareTo(b.size),
        _SortColumn.modified => a.modified.compareTo(b.modified),
      };
      final order = byColumn != 0
          ? byColumn
          : a.name.toLowerCase().compareTo(b.name.toLowerCase());
      return order * direction;
    });
  }

  FileEntry? get _selectedEntry {
    for (final entry in _entries) {
      if (entry.path == _selected) return entry;
    }
    return null;
  }

  /// Whether any file offered can be seen or heard before it is opened.
  bool get _offersPreview =>
      widget.mode == FilePickerMode.open &&
      widget.filters.any(
        (filter) => filter.extensions.any(
          (extension) => filePreviewKindOfExtension(extension) != null,
        ),
      );

  bool get _canConfirm => switch (widget.mode) {
    FilePickerMode.open => _selectedEntry != null,
    FilePickerMode.save => _nameController.text.trim().isNotEmpty,
    FilePickerMode.folder =>
      _selectedEntry != null || (!_isLoading && _folderError == null),
  };

  void _select(FileEntry entry) {
    setState(() {
      _selected = entry.path;
      _marked.clear();
      _inputError = null;
      if (widget.mode == FilePickerMode.save && !entry.isFolder) {
        _nameController.text = entry.name;
      }
    });
  }

  /// Adds [entry] to the chosen files, or takes it away.
  void _toggleMark(FileEntry entry) {
    setState(() {
      if (_marked.isEmpty) {
        if (_selectedEntry case final selected? when !selected.isFolder) {
          _marked.add(selected.path);
        }
      }
      if (_marked.remove(entry.path)) {
        _selected = _marked.lastOrNull;
      } else {
        _marked.add(entry.path);
        _selected = entry.path;
      }
    });
  }

  /// Chooses the files from the selected one to [entry].
  void _markTo(FileEntry entry) {
    final entries = _visibleEntries;
    final end = entries.indexWhere((other) => other.path == entry.path);
    final selected = entries.indexWhere((other) => other.path == _selected);
    final start = selected == -1 ? end : selected;
    final range = entries.sublist(
      math.min(start, end),
      math.max(start, end) + 1,
    );

    setState(() {
      _marked.addAll([
        for (final entry in range)
          if (!entry.isFolder) entry.path,
      ]);
      _selected = entry.path;
    });
  }

  void _onEntryTap(FileEntry entry) {
    _listFocus.requestFocus();
    if (widget.allowsMultiple && !entry.isFolder) {
      final keyboard = HardwareKeyboard.instance;
      if (keyboard.isShiftPressed) return _markTo(entry);
      if (keyboard.isControlPressed || keyboard.isMetaPressed) {
        return _toggleMark(entry);
      }
    }
    final now = DateTime.now();
    final previous = _selectedAt;
    final isDoubleClick =
        _selected == entry.path &&
        previous != null &&
        now.difference(previous) < _doubleClick;
    // A third click starts over instead of opening again.
    _selectedAt = isDoubleClick ? null : now;
    if (isDoubleClick) {
      _activate(entry);
    } else {
      _select(entry);
    }
  }

  void _activate(FileEntry entry) {
    if (entry.isFolder) {
      unawaited(_openFolder(entry.path));
    } else {
      _select(entry);
      unawaited(_confirm());
    }
  }

  Future<void> _confirm() async {
    final entry = _selectedEntry;
    switch (widget.mode) {
      case FilePickerMode.open when _marked.isNotEmpty:
        _finishAll([
          for (final entry in _visibleEntries)
            if (_marked.contains(entry.path)) entry.path,
        ]);
      case FilePickerMode.open:
        if (entry == null) return;
        if (entry.isFolder) {
          await _openFolder(entry.path);
        } else {
          _finish(entry.path);
        }
      case FilePickerMode.folder:
        _finish(entry?.path ?? _folder);
      case FilePickerMode.save:
        await _confirmSave();
    }
  }

  Future<void> _confirmSave() async {
    final name = _nameController.text.trim();
    if (name.isEmpty) return;
    if (Platform.isWindows && _windowsReserved.hasMatch(p.basename(name))) {
      _refuse(tr('common-file-name-invalid', {'characters': '< > : " | ? *'}));
      return;
    }
    // The name may also be a path, absolute or from this folder.
    final typed = _resolve(name);
    if (await _service.typeOf(typed) == FileSystemEntityType.directory) {
      if (mounted) await _openFolder(typed);
      return;
    }
    // Checked with its extension, since that is the file that gets written.
    final path = _filter?.complete(typed) ?? typed;
    final parent = p.dirname(path);
    if (await _service.typeOf(parent) != FileSystemEntityType.directory) {
      _refuse(tr('common-file-missing', {'path': parent}));
      return;
    }
    final existing = await _service.typeOf(path);
    if (existing == FileSystemEntityType.directory) {
      if (mounted) await _openFolder(path);
      return;
    }
    if (existing != FileSystemEntityType.notFound &&
        !await _confirmReplace(p.basename(path))) {
      return;
    }
    _finish(path);
  }

  Future<bool> _confirmReplace(String name) async {
    if (!mounted) return false;
    final replace = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(tr('common-file-exists-title')),
        content: Text(tr('common-file-exists-message', {'name': name})),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(tr('common-cancel')),
          ),
          FilledButton(
            autofocus: true,
            onPressed: () => Navigator.pop(context, true),
            child: Text(tr('common-file-replace')),
          ),
        ],
      ),
    );
    return replace ?? false;
  }

  /// Opens the folder or file typed in the path field.
  Future<void> _openTypedPath(String text) async {
    final path = _resolve(text.trim());
    final type = await _service.typeOf(path);
    if (!mounted) return;
    if (type == FileSystemEntityType.directory) {
      await _openFolder(path);
    } else if (type == FileSystemEntityType.notFound) {
      _refuse(tr('common-file-missing', {'path': path}));
    } else if (widget.mode == FilePickerMode.open &&
        widget.filters.any((filter) => filter.accepts(path))) {
      _finish(path);
    } else {
      await _openFolder(p.dirname(path));
    }
  }

  String _resolve(String text) {
    final expanded = text == '~' || text.startsWith('~/')
        ? '${_service.home}${text.substring(1)}'
        : text;
    return p.normalize(p.join(_folder, expanded));
  }

  void _refuse(String message) {
    if (mounted) setState(() => _inputError = message);
  }

  void _finish(String path) => _finishAll([path]);

  void _finishAll(List<String> paths) {
    if (!mounted || paths.isEmpty) return;
    final folder = widget.mode == FilePickerMode.folder
        ? paths.first
        : p.dirname(paths.first);
    Navigator.of(context).pop<FilePickerChoice>((paths: paths, folder: folder));
  }

  Future<void> _createFolder() async {
    final parent = _folder;
    final name = await showDialog<String>(
      context: context,
      builder: (context) => const _NewFolderDialog(),
    );
    if (name == null || name.isEmpty || !mounted) return;
    final created = await _service.createFolder(parent, name);
    if (!mounted) return;
    switch (created) {
      case Ok(:final value):
        await _openFolder(value);
      case Error():
        _refuse(tr('common-file-folder-create-failed'));
    }
  }

  void _moveSelection(int step) {
    final entries = _visibleEntries;
    if (entries.isEmpty) return;
    final current = entries.indexWhere((entry) => entry.path == _selected);
    final next = current == -1
        ? (step > 0 ? 0 : entries.length - 1)
        : (current + step).clamp(0, entries.length - 1);
    _select(entries[next]);

    final position = _scrollController.position;
    final top = next * _rowHeight;
    final lowest = math.max(0.0, top + _rowHeight - position.viewportDimension);
    if (position.pixels > top) {
      position.jumpTo(top);
    } else if (position.pixels < lowest) {
      position.jumpTo(lowest);
    }
  }

  void _sortBy(_SortColumn column) {
    setState(() {
      _ascending = _sortColumn != column || !_ascending;
      _sortColumn = column;
    });
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return CallbackShortcuts(
      bindings: {
        const SingleActivator(LogicalKeyboardKey.escape): () =>
            Navigator.of(context).pop(),
      },
      child: Dialog(
        clipBehavior: Clip.antiAlias,
        insetPadding: const EdgeInsets.all(24),
        child: ConstrainedBox(
          constraints: BoxConstraints(
            maxWidth: _offersPreview ? 1000 : 860,
            maxHeight: 580,
          ),
          child: LayoutBuilder(
            builder: (context, constraints) {
              final narrow = constraints.maxWidth < 620;
              final previewBeside =
                  _offersPreview && constraints.maxWidth >= 760;
              final selected = _selectedEntry;
              final previewPath = selected == null || selected.isFolder
                  ? null
                  : selected.path;
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 14, 16, 10),
                    child: Text(
                      widget.title,
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                  ),
                  _buildNavigationBar(narrow: narrow),
                  const SizedBox(height: 10),
                  Divider(height: 1, color: colors.outlineVariant),
                  Expanded(
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        _buildPlaces(iconsOnly: narrow),
                        VerticalDivider(width: 1, color: colors.outlineVariant),
                        Expanded(
                          child: _buildFileList(
                            narrow:
                                narrow ||
                                (previewBeside && constraints.maxWidth < 900),
                          ),
                        ),
                        if (previewBeside) ...[
                          VerticalDivider(
                            width: 1,
                            color: colors.outlineVariant,
                          ),
                          SizedBox(
                            width: _previewWidth,
                            child: FilePreview(path: previewPath),
                          ),
                        ],
                      ],
                    ),
                  ),
                  // A small window has no room for an empty preview.
                  if (_offersPreview && !previewBeside && previewPath != null)
                    SizedBox(
                      height: 104,
                      child: FilePreview(path: previewPath),
                    ),
                  Divider(height: 1, color: colors.outlineVariant),
                  _buildFooter(),
                ],
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildNavigationBar({required bool narrow}) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        children: [
          IconButton(
            tooltip: tr('common-file-up'),
            icon: const Icon(Icons.arrow_upward),
            iconSize: 18,
            onPressed: p.dirname(_folder) == _folder ? null : _openParent,
          ),
          const SizedBox(width: 4),
          Expanded(
            flex: 3,
            child: TextField(
              key: const ValueKey('file-picker-path'),
              controller: _pathController,
              style: const TextStyle(fontSize: 13),
              decoration: _fieldDecoration(tr('common-file-path')),
              onSubmitted: _openTypedPath,
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: TextField(
              key: const ValueKey('file-picker-search'),
              controller: _searchController,
              style: const TextStyle(fontSize: 13),
              decoration: _fieldDecoration(
                tr('common-file-search'),
                icon: narrow ? null : Icons.search,
              ),
              onChanged: (_) => setState(() {}),
            ),
          ),
          const SizedBox(width: 4),
          IconButton(
            tooltip: _showHidden
                ? tr('common-file-hidden-hide')
                : tr('common-file-hidden-show'),
            icon: Icon(_showHidden ? Icons.visibility : Icons.visibility_off),
            iconSize: 18,
            isSelected: _showHidden,
            onPressed: () => setState(() => _showHidden = !_showHidden),
          ),
          if (widget.mode != FilePickerMode.open)
            IconButton(
              tooltip: tr('common-file-new-folder'),
              icon: const Icon(Icons.create_new_folder_outlined),
              iconSize: 18,
              onPressed: _isLoading || _folderError != null
                  ? null
                  : _createFolder,
            ),
        ],
      ),
    );
  }

  InputDecoration _fieldDecoration(String hint, {IconData? icon}) {
    return InputDecoration(
      isDense: true,
      hintText: hint,
      prefixIcon: icon == null ? null : Icon(icon, size: 16),
      prefixIconConstraints: const BoxConstraints(minWidth: 32),
      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
      border: OutlineInputBorder(
        borderRadius: AppRadius.circular(AppRadius.xs),
      ),
    );
  }

  Widget _buildPlaces({required bool iconsOnly}) {
    final colors = Theme.of(context).colorScheme;
    return SizedBox(
      width: iconsOnly ? 48 : 168,
      child: Material(
        color: colors.surfaceContainerLow,
        child: ListView(
          padding: const EdgeInsets.symmetric(vertical: 6),
          children: [
            for (final place in _places)
              _PlaceTile(
                icon: _placeIcon(place.kind),
                label: _placeLabel(place),
                isSelected: place.path == _folder,
                iconOnly: iconsOnly,
                onTap: () => unawaited(_openFolder(place.path)),
              ),
          ],
        ),
      ),
    );
  }

  static IconData _placeIcon(FilePlaceKind kind) => switch (kind) {
    FilePlaceKind.home => Icons.home_outlined,
    FilePlaceKind.desktop => Icons.desktop_windows_outlined,
    FilePlaceKind.documents => Icons.description_outlined,
    FilePlaceKind.downloads => Icons.download_outlined,
    FilePlaceKind.music => Icons.library_music_outlined,
    FilePlaceKind.computer => Icons.computer,
    FilePlaceKind.drive => Icons.storage,
  };

  static String _placeLabel(FilePlace place) => switch (place.kind) {
    FilePlaceKind.home => tr('common-file-place-home'),
    FilePlaceKind.desktop => tr('common-file-place-desktop'),
    FilePlaceKind.documents => tr('common-file-place-documents'),
    FilePlaceKind.downloads => tr('common-file-place-downloads'),
    FilePlaceKind.music => tr('common-file-place-music'),
    FilePlaceKind.computer => tr('common-file-place-computer'),
    FilePlaceKind.drive => p.basename(place.path),
  };

  Widget _buildFileList({required bool narrow}) {
    final entries = _visibleEntries;
    return Column(
      children: [
        _FileRowLayout(
          height: 28,
          narrow: narrow,
          name: _buildColumnHeader(_SortColumn.name, 'common-file-column-name'),
          size: _buildColumnHeader(_SortColumn.size, 'common-file-column-size'),
          modified: _buildColumnHeader(
            _SortColumn.modified,
            'common-file-column-modified',
          ),
        ),
        Expanded(
          child: CallbackShortcuts(
            bindings: {
              const SingleActivator(LogicalKeyboardKey.arrowDown): () =>
                  _moveSelection(1),
              const SingleActivator(LogicalKeyboardKey.arrowUp): () =>
                  _moveSelection(-1),
              const SingleActivator(LogicalKeyboardKey.backspace): _openParent,
              const SingleActivator(LogicalKeyboardKey.enter): () {
                if (_marked.isNotEmpty) {
                  unawaited(_confirm());
                } else if (_selectedEntry case final entry?) {
                  _activate(entry);
                }
              },
            },
            child: Focus(
              focusNode: _listFocus,
              autofocus: widget.mode != FilePickerMode.save,
              child: _buildEntries(entries, narrow: narrow),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildColumnHeader(_SortColumn column, String labelId) {
    final colors = Theme.of(context).colorScheme;
    final isSorted = _sortColumn == column;
    return InkWell(
      onTap: () => _sortBy(column),
      child: Row(
        children: [
          Flexible(
            child: Text(
              tr(labelId),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: isSorted ? colors.primary : colors.onSurfaceVariant,
                fontSize: 12,
              ),
            ),
          ),
          if (isSorted)
            Icon(
              _ascending ? Icons.arrow_drop_up : Icons.arrow_drop_down,
              color: colors.primary,
              size: 18,
            ),
        ],
      ),
    );
  }

  Widget _buildEntries(List<FileEntry> entries, {required bool narrow}) {
    if (_isLoading) return const Center(child: CircularProgressIndicator());
    if (entries.isEmpty) {
      return Center(
        child: Text(
          _folderError ?? tr('common-file-empty'),
          style: TextStyle(
            color: Theme.of(context).colorScheme.onSurfaceVariant,
          ),
        ),
      );
    }
    return Scrollbar(
      controller: _scrollController,
      child: ListView.builder(
        controller: _scrollController,
        itemExtent: _rowHeight,
        itemCount: entries.length,
        itemBuilder: (context, index) {
          final entry = entries[index];
          return _FileRow(
            entry: entry,
            isSelected: entry.path == _selected || _marked.contains(entry.path),
            narrow: narrow,
            onTap: () => _onEntryTap(entry),
          );
        },
      ),
    );
  }

  Widget _buildFooter() {
    final colors = Theme.of(context).colorScheme;
    final error = _inputError;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (error != null)
            Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: Text(error, style: TextStyle(color: colors.error)),
            ),
          Row(
            children: [
              Expanded(
                child: widget.mode == FilePickerMode.save
                    ? TextField(
                        key: const ValueKey('file-picker-name'),
                        controller: _nameController,
                        autofocus: true,
                        style: const TextStyle(fontSize: 13),
                        decoration: _fieldDecoration(tr('common-file-name')),
                        onChanged: (_) => setState(() => _inputError = null),
                        onSubmitted: (_) => _confirm(),
                      )
                    : Text(
                        switch (_selected) {
                          _ when _marked.length > 1 => tr(
                            'common-file-selected-count',
                            {'count': _marked.length},
                          ),
                          final path? => path,
                          null when widget.mode == FilePickerMode.folder =>
                            _folder,
                          null => '',
                        },
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: colors.onSurfaceVariant,
                          fontSize: 12,
                        ),
                      ),
              ),
              const SizedBox(width: 12),
              if (widget.filters.length > 1)
                PopupSelect<int>(
                  value: _filterIndex,
                  items: [
                    for (final (index, filter) in widget.filters.indexed)
                      PopupSelectItem(value: index, label: filter.label),
                  ],
                  onChanged: (index) => setState(() {
                    _filterIndex = index;
                    _selected = null;
                  }),
                )
              else if (_filter case final filter?)
                Text(
                  filter.label,
                  style: TextStyle(
                    color: colors.onSurfaceVariant,
                    fontSize: 12,
                  ),
                ),
              const SizedBox(width: 12),
              TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: Text(tr('common-cancel')),
              ),
              const SizedBox(width: 8),
              FilledButton(
                onPressed: _canConfirm ? _confirm : null,
                child: Text(widget.confirmLabel),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _PlaceTile extends StatelessWidget {
  const _PlaceTile({
    required this.icon,
    required this.label,
    required this.isSelected,
    required this.iconOnly,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final bool isSelected;
  final bool iconOnly;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final foreground = isSelected ? colors.primary : colors.onSurface;
    final tile = InkWell(
      onTap: onTap,
      child: Container(
        height: 32,
        color: isSelected ? colors.primary.withValues(alpha: 0.12) : null,
        padding: const EdgeInsets.symmetric(horizontal: 14),
        child: Row(
          children: [
            Icon(icon, size: 18, color: foreground),
            if (!iconOnly) ...[
              const SizedBox(width: 10),
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: foreground, fontSize: 13),
                ),
              ),
            ],
          ],
        ),
      ),
    );
    return iconOnly ? Tooltip(message: label, child: tile) : tile;
  }
}

/// Lines the cells of a file row up with the column titles.
class _FileRowLayout extends StatelessWidget {
  const _FileRowLayout({
    required this.height,
    required this.narrow,
    required this.name,
    required this.size,
    required this.modified,
  });

  final double height;
  final bool narrow;
  final Widget name;
  final Widget size;
  final Widget modified;

  @override
  Widget build(BuildContext context) {
    return Container(
      height: height,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        children: [
          Expanded(child: name),
          const SizedBox(width: 8),
          SizedBox(width: 76, child: size),
          if (!narrow) ...[
            const SizedBox(width: 8),
            SizedBox(width: 148, child: modified),
          ],
        ],
      ),
    );
  }
}

class _FileRow extends StatelessWidget {
  const _FileRow({
    required this.entry,
    required this.isSelected,
    required this.narrow,
    required this.onTap,
  });

  final FileEntry entry;
  final bool isSelected;
  final bool narrow;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final localizations = MaterialLocalizations.of(context);
    final detail = TextStyle(color: colors.onSurfaceVariant, fontSize: 12);
    final modified = entry.modified;

    return Material(
      color: isSelected
          ? colors.primary.withValues(alpha: 0.2)
          : Colors.transparent,
      child: InkWell(
        // The list handles the keyboard, so Tab does not visit every row.
        canRequestFocus: false,
        onTap: onTap,
        child: _FileRowLayout(
          height: _FilePickerDialogState._rowHeight,
          narrow: narrow,
          name: Row(
            children: [
              Icon(
                entry.isFolder
                    ? Icons.folder
                    : Icons.insert_drive_file_outlined,
                size: 18,
                color: entry.isFolder
                    ? colors.primary
                    : colors.onSurfaceVariant,
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  entry.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: colors.onSurface, fontSize: 13),
                ),
              ),
            ],
          ),
          size: Text(
            entry.isFolder ? '' : formatFileSize(entry.size),
            maxLines: 1,
            style: detail,
          ),
          modified: Text(
            '${localizations.formatShortDate(modified)} '
            '${localizations.formatTimeOfDay(TimeOfDay.fromDateTime(modified), alwaysUse24HourFormat: true)}',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: detail,
          ),
        ),
      ),
    );
  }
}

class _NewFolderDialog extends StatefulWidget {
  const _NewFolderDialog();

  @override
  State<_NewFolderDialog> createState() => _NewFolderDialogState();
}

class _NewFolderDialogState extends State<_NewFolderDialog> {
  final _controller = TextEditingController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _submit() => Navigator.pop(context, _controller.text.trim());

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(tr('common-file-new-folder')),
      content: TextField(
        controller: _controller,
        autofocus: true,
        decoration: InputDecoration(labelText: tr('common-file-folder-name')),
        onSubmitted: (_) => _submit(),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(tr('common-cancel')),
        ),
        FilledButton(onPressed: _submit, child: Text(tr('common-file-create'))),
      ],
    );
  }
}
