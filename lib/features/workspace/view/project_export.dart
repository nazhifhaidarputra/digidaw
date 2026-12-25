import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/export_project_state.dart';
import 'package:karbeat/app/providers/telemetry_polling_suppression.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/providers/timeline_state.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/constants/audio_format.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/shortcut_focus_anchor.dart';
import 'package:karbeat/features/workspace/services/export_service.dart';
import 'package:karbeat/features/workspace/services/project_file_dialogs.dart';
import 'package:karbeat/shared/models/export_audio.dart';
import 'package:karbeat/src/rust/api/jobs.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/timeline.dart';
import 'package:karbeat/core/widgets/popup_select.dart';

const double _panelRadius = AppRadius.lg;

class ProjectExportPanel extends ConsumerStatefulWidget {
  final VoidCallback onClose;

  const ProjectExportPanel({super.key, required this.onClose});

  @override
  ConsumerState<ConsumerStatefulWidget> createState() {
    return _ProjectExportPanelState();
  }
}

class _ProjectExportPanelState extends ConsumerState<ProjectExportPanel> {
  late TextEditingController _nameController;
  final FocusNode _panelFocus = FocusNode(debugLabel: 'ProjectExportPanel');

  bool _isExporting = false;
  bool _cancelRequested = false;
  double _exportProgress = 0.0;

  @override
  void initState() {
    super.initState();
    final projectState = ref.read(projectProvider).value;
    _nameController = TextEditingController(
      text: projectState?.metadata.name ?? 'Untitled',
    );

    // Ensure the export directory text field updates dynamically when typing the name
    _nameController.addListener(() {
      setState(() {});
    });

    // Pull focus out of the workspace, so no page region keeps serving keys
    // while the panel is open.
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _panelFocus.requestFocus();
    });
  }

  @override
  void dispose() {
    _nameController.dispose();
    _panelFocus.dispose();
    super.dispose();
  }

  Future<void> _pickSavePath() async {
    final exportState = ref.read(exportProjectProvider);
    final format = exportState.selectedFormat;
    final extension = format.extension;

    final outputFile = await pickAudioExportFileToSave(
      fileName: _nameController.text,
      extension: extension,
      initialDirectory: ref.read(exportDirectoryProvider),
    );

    if (outputFile != null) {
      final file = File(outputFile);

      // Update global export state
      ref
          .read(exportProjectProvider.notifier)
          .updateExportDirectory(file.parent.path);

      // Extract filename without extension to cleanly update the local name controller
      final nameWithExt = file.uri.pathSegments.last;
      final nameWithoutExt = nameWithExt.toLowerCase().endsWith('.$extension')
          ? nameWithExt.substring(0, nameWithExt.length - extension.length - 1)
          : nameWithExt;
      _nameController.text = nameWithoutExt;
    }
  }

  Future<void> _handleExport() async {
    final exportState = ref.read(exportProjectProvider);
    final exportDirectory = ref.read(exportDirectoryProvider);

    final ctx = ref.read(projectProvider.notifier).dawContext;

    if (exportDirectory == null) {
      ref
          .read(notificationProvider.notifier)
          .warn(tr('workspace-export-choose-directory'));
      return;
    }

    // Without a loop region the panel shows, and exports, the whole song
    final range = switch ((
      exportState.rangeMode,
      ref.read(loopRegionProvider),
    )) {
      (ExportRangeMode.loopRegion, final UiLoopRegion region) =>
        ExportRangeDTO.ticks(
          startTick: region.startTick,
          endTick: region.endTick,
        ),
      _ => const ExportRangeDTO.song(),
    };

    setState(() {
      _isExporting = true;
      _cancelRequested = false;
      _exportProgress = 0.0;
    });

    try {
      await (() async {
        // Consume the progress stream using values straight from the provider state
        final progressStream = exportProject(
          ctx: ctx,
          path: exportDirectory,
          soundfileName: _nameController.text,
          format: exportState.selectedFormat,
          bitDepth: exportState.selectedBitDepth,
          sampleRate: exportState.selectedSampleRate,
          tailHandling: exportState.tailHandling,
          range: range,
        );

        await for (final progress in progressStream) {
          if (!mounted) break;
          setState(() {
            _exportProgress = progress;
          });
        }
      }).suppressesTelemetryPolling(
        ref.read(telemetryPollingSuppressionProvider.notifier),
      )();
    } catch (e) {
      // A cancelled render fails on purpose and leaves no file behind
      if (!_cancelRequested) {
        ref
            .read(notificationProvider.notifier)
            .error(e, title: tr('workspace-export-failed'));
      }
    } finally {
      if (mounted) {
        setState(() {
          _isExporting = false;
        });
      }
    }

    // Stay open after a cancel so the export can be adjusted and started again
    if (_cancelRequested || !mounted) return;

    if (exportState.openFolderAfterExport) {
      // Best effort to open folder
      if (Platform.isWindows) {
        Process.run('explorer.exe', [exportDirectory]);
      } else if (Platform.isMacOS) {
        Process.run('open', [exportDirectory]);
      } else if (Platform.isLinux) {
        Process.run('xdg-open', [exportDirectory]);
      }
    }

    widget.onClose();
  }

  /// Stops the running export. The render deletes its unfinished file.
  Future<void> _cancelExport() async {
    final jobs = ref.read(backgroundJobsProvider);
    final job = jobs.active.values
        .where((job) => job.kind == UiJobKind.projectExport)
        .firstOrNull;
    if (job == null) return;
    setState(() => _cancelRequested = true);
    await ref.read(backgroundJobsProvider.notifier).cancel(job.id);
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final size = MediaQuery.of(context).size;
    final exportState = ref.watch(exportProjectProvider);
    final exportDirectory = ref.watch(exportDirectoryProvider);
    final exportNotifier = ref.read(exportProjectProvider.notifier);
    final hasLoopRegion = ref.watch(loopRegionProvider) != null;
    final isMidi = exportState.selectedFormat == ExportFormat.midi;

    return KeyboardFocusRegion(
      focusNode: _panelFocus,
      child: Center(
        child: Material(
          color: Colors.transparent,
          child: Container(
            width: size.width * 0.5,
            height: size.height * 0.65,
            decoration: BoxDecoration(
              color: colors.surfaceContainerLow,
              borderRadius: AppRadius.circular(_panelRadius),
              boxShadow: AppDepth.shadows(colors, DepthLevel.high),
              border: Border.all(color: colors.border),
            ),
            child: Column(
              children: [
                // Header
                Container(
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: colors.surfaceContainer,
                    // Inside the panel's one-pixel border.
                    borderRadius: BorderRadius.vertical(
                      top: Radius.circular(
                        AppRadius.concentric(_panelRadius, 1),
                      ),
                    ),
                  ),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text(
                        tr('workspace-export-title'),
                        style: TextStyle(
                          color: colors.onSurface,
                          fontSize: 18,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                      IconButton(
                        icon: Icon(Icons.close, color: colors.onSurfaceVariant),
                        onPressed: _isExporting ? null : widget.onClose,
                        splashRadius: 20,
                        padding: EdgeInsets.zero,
                        constraints: const BoxConstraints(),
                      ),
                    ],
                  ),
                ),

                // Body
                Expanded(
                  child: Padding(
                    padding: const EdgeInsets.all(24),
                    child: ListView(
                      children: [
                        // File Name
                        _buildSectionTitle(tr('workspace-export-file-name')),
                        TextField(
                          controller: _nameController,
                          style: TextStyle(color: colors.onSurface),
                          decoration: InputDecoration(
                            filled: true,
                            fillColor: colors.surfaceContainerHigh,
                            border: OutlineInputBorder(
                              borderRadius: AppRadius.circular(AppRadius.xs),
                            ),
                            isDense: true,
                          ),
                        ),
                        const SizedBox(height: 16),

                        // Directory
                        _buildSectionTitle(tr('workspace-export-location')),
                        TextField(
                          readOnly: true,
                          style: TextStyle(
                            color: exportDirectory == null
                                ? colors.onSurfaceVariant
                                : colors.onSurface,
                          ),
                          decoration: InputDecoration(
                            hintText: tr('workspace-export-select-directory'),
                            hintStyle: TextStyle(
                              color: colors.onSurfaceVariant,
                            ),
                            filled: true,
                            fillColor: colors.surfaceContainerHigh,
                            border: OutlineInputBorder(
                              borderRadius: AppRadius.circular(AppRadius.xs),
                              borderSide: BorderSide.none,
                            ),
                            isDense: true,
                            contentPadding: const EdgeInsets.symmetric(
                              horizontal: 12,
                              vertical: 12,
                            ),
                            // The three dots button
                            suffixIcon: IconButton(
                              icon: Icon(
                                Icons.more_horiz,
                                color: colors.onSurfaceVariant,
                              ),
                              onPressed: _isExporting ? null : _pickSavePath,
                            ),
                          ),
                          controller: TextEditingController(
                            text: exportDirectory == null
                                ? ""
                                : "$exportDirectory${Platform.pathSeparator}${_nameController.text}.${exportState.selectedFormat.extension}",
                          ),
                        ),
                        const SizedBox(height: 24),
                        Divider(color: colors.borderSubtle),
                        const SizedBox(height: 16),

                        // Format Settings Row
                        Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Expanded(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  _buildSectionTitle(
                                    tr('workspace-export-format'),
                                  ),
                                  _buildDropdown<ExportFormat>(
                                    value: exportState.selectedFormat,
                                    items: ExportFormat.values,
                                    itemLabel: (f) => f.label,
                                    onChanged: exportNotifier.updateFormat,
                                  ),
                                ],
                              ),
                            ),
                            const SizedBox(width: 16),
                            if (isMidi)
                              // The audio settings do not apply to notes.
                              Expanded(
                                child: Text(
                                  tr('workspace-export-midi-help'),
                                  style: TextStyle(
                                    color: colors.onSurfaceVariant,
                                    fontSize: 12,
                                  ),
                                ),
                              )
                            else
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    _buildSectionTitle(
                                      tr('workspace-export-sample-rate'),
                                    ),
                                    _buildDropdown<SampleRate>(
                                      value: exportState.selectedSampleRate,
                                      items:
                                          exportState.selectedFormat ==
                                              ExportFormat.ogg
                                          ? oggSampleRateOptions
                                          : SampleRate.values,
                                      itemLabel: (s) => s.label,
                                      onChanged:
                                          exportNotifier.updateSampleRate,
                                    ),
                                  ],
                                ),
                              ),
                          ],
                        ),
                        const SizedBox(height: 16),

                        // Format Settings - Row 2 (Bit Depth/Rate & Tail Handling)
                        if (!isMidi) ...[
                          Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    _buildSectionTitle(
                                      tr('workspace-export-bit-depth'),
                                    ),
                                    _buildDropdown<BitDepthDTO>(
                                      value: exportState.selectedBitDepth,
                                      items: switch (exportState
                                          .selectedFormat) {
                                        ExportFormat.wav => bitPerSampleOptions,
                                        ExportFormat.flac =>
                                          flacBitPerSampleOptions,
                                        ExportFormat.mp3 ||
                                        ExportFormat.ogg => bitPerSecondOptions,
                                        // Its panel has no bit depth.
                                        ExportFormat.midi => const [],
                                      },
                                      itemLabel: (b) => switch (b) {
                                        BitDepthDTO_BitPerSample(
                                          :final field0,
                                        ) =>
                                          field0.toString(),
                                        BitDepthDTO_BitPerSecond(
                                          :final field0,
                                        ) =>
                                          field0.toString(),
                                      },
                                      suffix:
                                          exportState.selectedFormat ==
                                                  ExportFormat.wav ||
                                              exportState.selectedFormat ==
                                                  ExportFormat.flac
                                          ? "-bit"
                                          : " kbps",
                                      onChanged: exportNotifier.updateBitDepth,
                                    ),
                                  ],
                                ),
                              ),
                              const SizedBox(width: 16),
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    _buildSectionTitle(
                                      tr('workspace-export-tail'),
                                    ),
                                    _buildDropdown<TailHandling>(
                                      value: exportState.tailHandling,
                                      items: TailHandling.values,
                                      itemLabel: (tail) => switch (tail) {
                                        TailHandling.cutRemainder => tr(
                                          'workspace-export-tail-cut',
                                        ),
                                        TailHandling.leaveRemainder => tr(
                                          'workspace-export-tail-leave',
                                        ),
                                        TailHandling.wrapRemainder => tr(
                                          'workspace-export-tail-wrap',
                                        ),
                                      },
                                      onChanged:
                                          exportNotifier.updateTailHandling,
                                    ),
                                  ],
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 16),
                        ],
                        _buildSectionTitle(tr('workspace-export-range')),
                        Tooltip(
                          message: isMidi
                              ? tr('workspace-export-range-help-midi')
                              : tr('workspace-export-range-help'),
                          child: _buildDropdown<ExportRangeMode>(
                            value: hasLoopRegion
                                ? exportState.rangeMode
                                : ExportRangeMode.wholeSong,
                            items: hasLoopRegion
                                ? ExportRangeMode.values
                                : const [ExportRangeMode.wholeSong],
                            itemLabel: (mode) => mode.label,
                            onChanged: exportNotifier.updateRangeMode,
                          ),
                        ),
                        const SizedBox(height: 16),
                        // Options
                        Row(
                          children: [
                            Checkbox(
                              value: exportState.openFolderAfterExport,
                              activeColor: colors.primary,
                              onChanged: _isExporting
                                  ? null
                                  : (val) {
                                      if (val != null) {
                                        exportNotifier.setOpenFolderAfterExport(
                                          val,
                                        );
                                      }
                                    },
                            ),
                            Text(
                              tr('workspace-export-open-folder'),
                              style: TextStyle(color: colors.onSurfaceVariant),
                            ),
                          ],
                        ),

                        const SizedBox(height: 16),

                        // Progress Bar
                        if (_isExporting) ...[
                          Text(
                            tr('workspace-export-rendering', {
                              'percent': (_exportProgress * 100).toInt(),
                            }),
                            style: TextStyle(
                              color: colors.onSurfaceVariant,
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(height: 8),
                          LinearProgressIndicator(
                            value: _exportProgress,
                            backgroundColor: colors.surfaceContainerHighest,
                            color: colors.primary,
                          ),
                        ],
                      ],
                    ),
                  ),
                ),

                // Footer / Actions
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 24,
                    vertical: 16,
                  ),
                  decoration: BoxDecoration(
                    border: Border(top: BorderSide(color: colors.border)),
                  ),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      TextButton(
                        onPressed: !_isExporting
                            ? widget.onClose
                            : _cancelRequested
                            ? null
                            : _cancelExport,
                        child: Text(
                          _isExporting
                              ? tr('workspace-export-cancel')
                              : tr('common-cancel'),
                        ),
                      ),
                      const SizedBox(width: 16),
                      ElevatedButton(
                        onPressed: _isExporting ? null : _handleExport,
                        style: ElevatedButton.styleFrom(
                          backgroundColor: colors.primary,
                          foregroundColor: colors.onPrimary,
                          padding: const EdgeInsets.symmetric(
                            horizontal: 24,
                            vertical: 16,
                          ),
                        ),
                        child: _isExporting
                            ? SizedBox(
                                width: 16,
                                height: 16,
                                child: CircularProgressIndicator(
                                  strokeWidth: 2,
                                  color: colors.onPrimary,
                                ),
                              )
                            : Text(
                                isMidi
                                    ? tr('workspace-file-export')
                                    : tr('workspace-export-start'),
                              ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildSectionTitle(String title) {
    final colors = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Text(
        title.toUpperCase(),
        style: TextStyle(
          color: colors.onSurfaceVariant,
          fontSize: 10,
          fontWeight: FontWeight.bold,
          letterSpacing: 1.1,
        ),
      ),
    );
  }

  Widget _buildDropdown<T>({
    required T value,
    required List<T> items,
    required ValueChanged<T> onChanged,
    required String Function(T) itemLabel,
    String suffix = "",
  }) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12),
      decoration: BoxDecoration(
        color: colors.surfaceContainerHigh,
        borderRadius: AppRadius.circular(AppRadius.xs),
      ),
      child: PopupSelect<T>(
        value: value,
        isExpanded: true,
        style: TextStyle(color: colors.onSurface, fontSize: 14),
        items: [
          for (final item in items)
            PopupSelectItem(value: item, label: "${itemLabel(item)}$suffix"),
        ],
        onChanged: _isExporting ? null : onChanged,
      ),
    );
  }
}
