import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/features/setting/models/general_settings_state.dart';
import 'package:karbeat/features/setting/services/general_settings_provider.dart';
import 'package:karbeat/shared/models/export_audio.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
part 'export_project_state.freezed.dart';

@freezed
abstract class ExportProjectStateData with _$ExportProjectStateData {
  const factory ExportProjectStateData({
    String? exportDirectory,
    @Default(ExportFormat.wav)
    ExportFormat selectedFormat,
    @Default(BitDepthDTO.bitPerSample(16))
    BitDepthDTO selectedBitDepth,
    @Default(SampleRate.hz44100)
    SampleRate selectedSampleRate,
    @Default(TailHandling.leaveRemainder)
    TailHandling tailHandling,
    @Default(false)
    bool openFolderAfterExport,
    @Default(ExportRangeMode.wholeSong)
    ExportRangeMode rangeMode,
  }) = _ExportProjectStateData;
}

class ExportProjectNotifier extends Notifier<ExportProjectStateData> {
  @override
  ExportProjectStateData build() {
    // Initialize with the default state
    return const ExportProjectStateData();
  }

  void updateExportDirectory(String directory) {
    state = state.copyWith(exportDirectory: directory);
  }

  void updateFormat(ExportFormat format) {
    // Automatically switch the associated bit depth/bitrate setting 
    // to a safe default whenever the format changes.
    final BitDepthDTO newBitDepth = switch (format) {
      ExportFormat.wav ||
      ExportFormat.flac =>
        const BitDepthDTO.bitPerSample(16),
      ExportFormat.mp3 ||
      ExportFormat.ogg =>
        const BitDepthDTO.bitPerSecond(192),
      // A MIDI file has no audio, so the setting keeps its value.
      ExportFormat.midi => state.selectedBitDepth,
    };

    state = state.copyWith(
      selectedFormat: format,
      selectedBitDepth: newBitDepth,
      // Opus only encodes at 48 kHz
      selectedSampleRate: format == ExportFormat.ogg
          ? SampleRate.hz48000
          : state.selectedSampleRate,
    );
  }

  void updateBitDepth(BitDepthDTO bitDepth) {
    state = state.copyWith(selectedBitDepth: bitDepth);
  }

  void updateSampleRate(SampleRate sampleRate) {
    state = state.copyWith(selectedSampleRate: sampleRate);
  }

  void updateTailHandling(TailHandling tailHandling) {
    state = state.copyWith(tailHandling: tailHandling);
  }

  void updateRangeMode(ExportRangeMode rangeMode) {
    state = state.copyWith(rangeMode: rangeMode);
  }

  void setOpenFolderAfterExport(bool value) {
    state = state.copyWith(openFolderAfterExport: value);
  }
}

/// Provider to access the export project state and its mutator methods
final exportProjectProvider = NotifierProvider<ExportProjectNotifier, ExportProjectStateData>(
  ExportProjectNotifier.new,
);

/// Folder exports go to: the one picked in the export panel, otherwise the
/// default export folder from the General settings.
final exportDirectoryProvider = Provider<String?>((ref) {
  return ref.watch(exportProjectProvider.select((s) => s.exportDirectory)) ??
      ref.watch(
        generalSettingsProvider.select(
          (s) => s.usableFolder(DefaultFolder.export),
        ),
      );
});
