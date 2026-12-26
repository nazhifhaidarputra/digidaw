import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/src/rust/api/settings.dart' as settings_api;

final workspaceSettingsServiceProvider = Provider<WorkspaceSettingsService>(
  (_) => WorkspaceSettingsService(),
);

/// Stores how the workspace was last left.
class WorkspaceSettingsService {
  /// The last save. The next one waits for it, so the newest state is the one
  /// that stays stored.
  Future<Result<void>> _lastSave = Future.value(Result.ok(null));

  Future<Result<settings_api.UiWorkspaceSettings>> load() =>
      attemptAsync(settings_api.loadWorkspaceSettings);

  Future<Result<void>> save(settings_api.UiWorkspaceSettings settings) =>
      _lastSave = _lastSave.then(
        (_) => attemptAsync(
          () => settings_api.saveWorkspaceSettings(settings: settings),
        ),
      );
}
