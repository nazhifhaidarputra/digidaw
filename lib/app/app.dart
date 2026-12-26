import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/app_update_provider.dart';
import 'package:karbeat/app/providers/background_jobs_provider.dart';
import 'package:karbeat/app/providers/crash_recovery_provider.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/app_theme.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/providers/workspace_state.dart';
import 'package:karbeat/core/file_picker/file_picker.dart';
import 'package:karbeat/core/input/input.dart';
import 'package:karbeat/core/input/text_input_shortcut_manager.dart';
import 'package:karbeat/core/l10n/fluent_localizer.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/services/crash_report_service.dart';
import 'package:karbeat/core/services/rust_log_bridge.dart';
import 'package:karbeat/core/utils/logger.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/core/widgets/blocking_task_overlay.dart';
import 'package:karbeat/core/widgets/notification_overlay.dart';
import 'package:karbeat/features/misc/error_init_screen.dart';
import 'package:karbeat/features/misc/loading_screen.dart';
import 'package:karbeat/features/plugins/services/audio_plugins_service.dart';
import 'package:karbeat/features/setting/services/appearance_settings_provider.dart';
import 'package:karbeat/features/setting/services/audio_settings_provider.dart';
import 'package:karbeat/features/setting/services/general_settings_provider.dart';
import 'package:karbeat/features/setting/services/host_devices_settings_provider.dart';
import 'package:karbeat/features/setting/services/language_provider.dart';
import 'package:karbeat/features/setting/services/log_provider.dart';
import 'package:karbeat/features/setting/services/metronome_sound_provider.dart';
import 'package:karbeat/features/setting/services/midi_controllers_provider.dart';
import 'package:karbeat/features/setting/services/plugin_settings_provider.dart';
import 'package:karbeat/features/setting/services/workspace_settings_provider.dart';
import 'package:karbeat/features/workspace/view/main_screen.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/api/settings.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:path_provider/path_provider.dart';

class KarbeatApp extends ConsumerStatefulWidget {
  const KarbeatApp({super.key});

  @override
  ConsumerState<KarbeatApp> createState() => _KarbeatAppState();
}

class _KarbeatAppState extends ConsumerState<KarbeatApp> {
  bool _isRustInitialized = false;
  Object? _rustError;
  StackTrace? _rustStackTrace;
  DawContext? _dawContextLifetimeAnchor;
  late final Future<void> _initialization;
  late final bool Function(Object, StackTrace) _uncaughtErrorHandler;
  bool Function(Object, StackTrace)? _previousUncaughtErrorHandler;
  late final FlutterExceptionHandler _frameworkErrorHandler;
  FlutterExceptionHandler? _previousFrameworkErrorHandler;
  final TextInputAwareShortcutManager _shortcutManager =
      TextInputAwareShortcutManager();

  @override
  void initState() {
    super.initState();
    _previousUncaughtErrorHandler = PlatformDispatcher.instance.onError;
    _uncaughtErrorHandler = (error, stackTrace) {
      AppLogger.error(
        'Unhandled asynchronous application error',
        error: error,
        stackTrace: stackTrace,
      );
      final recorded = CrashReportService.recordUncaughtError(
        error,
        stackTrace,
      );
      if (recorded case Error<void>(error: final recordError)) {
        AppLogger.warn('Crash report was not recorded: $recordError');
      }
      if (mounted) {
        ref
            .read(notificationProvider.notifier)
            .error(error, stackTrace: stackTrace);
      }
      _previousUncaughtErrorHandler?.call(error, stackTrace);
      return true;
    };
    PlatformDispatcher.instance.onError = _uncaughtErrorHandler;

    _previousFrameworkErrorHandler = FlutterError.onError;
    _frameworkErrorHandler = (details) {
      final recorded = CrashReportService.recordFrameworkError(details);
      if (recorded case Error<void>(error: final recordError)) {
        AppLogger.warn('Crash report was not recorded: $recordError');
      }
      _previousFrameworkErrorHandler?.call(details);
    };
    FlutterError.onError = _frameworkErrorHandler;
    _initialization = _initializeApplication();
  }

  @override
  void dispose() {
    if (identical(PlatformDispatcher.instance.onError, _uncaughtErrorHandler)) {
      PlatformDispatcher.instance.onError = _previousUncaughtErrorHandler;
    }
    if (identical(FlutterError.onError, _frameworkErrorHandler)) {
      FlutterError.onError = _previousFrameworkErrorHandler;
    }
    final dawContext = _dawContextLifetimeAnchor;
    if (dawContext != null) {
      unawaited(_retainDawContextUntilInitializationCompletes(dawContext));
    }
    _shortcutManager.dispose();
    super.dispose();
  }

  Future<void> _retainDawContextUntilInitializationCompletes(
    DawContext dawContext,
  ) async {
    await _initialization;
    // Reading the opaque handle after awaiting keeps its Rust Arc reachable
    // until all startup preference work has settled.
    if (dawContext.isDisposed) {
      AppLogger.warn(
        'DawContext was disposed before application startup settled',
      );
    }
  }

  Future<void> _initializeApplication() async {
    try {
      // Settings live in Rust, so the library loads before anything reads them.
      await RustLib.init();
      L10n.localizer = FluentLocalizer();
      if (!mounted) return;
      await _openSettings();
      if (!mounted) return;
      await ref.read(appearanceSettingsProvider.notifier).initialize();
      await ref.read(shortcutManagerProvider.notifier).initialize();

      if (!mounted) return;
      // Subscribe before any project work so every job's events are seen.
      ref.read(backgroundJobsProvider);
      final rustLogs = ref.read(rustLogBridgeProvider).start();
      if (rustLogs.isErr()) {
        AppLogger.warn(
          'Rust logs are unavailable in the log viewer: ${rustLogs.err()}',
        );
      }

      // ProjectNotifier creates DawContext before its first asynchronous FFI
      // call. Awaiting the provider makes that context fully usable before any
      // plugin-backed preferences are initialized.
      await ref.read(projectProvider.future);
      if (!mounted) return;

      final dawContext = ref.read(projectProvider.notifier).dawContext;
      _dawContextLifetimeAnchor = dawContext;
      // Crash reporting starts before the remaining startup work so failures
      // there are captured. A failure is reported but does not block startup.
      await ref.read(crashRecoveryProvider.notifier).initialize(dawContext);
      if (!mounted) return;
      await ref.read(pluginSettingsProvider.notifier).initialize();
      if (!mounted) return;
      await ref.read(audioPluginProvider.future);
      if (!mounted) return;
      await ref.read(generalSettingsProvider.notifier).initialize(dawContext);
      if (!mounted) return;
      await ref
          .read(hostDevicesSettingsProvider.notifier)
          .initialize(dawContext);
      if (!mounted) return;
      await ref.read(midiControllersProvider.notifier).initialize(dawContext);
      if (!mounted) return;
      await ref.read(audioSettingsProvider.notifier).initialize(dawContext);
      if (!mounted) return;
      await ref.read(metronomeSoundProvider.notifier).initialize(dawContext);
      if (!mounted) return;
      await ref.read(workspaceSettingsProvider.notifier).initialize();
      if (!mounted) return;
      await ref.read(logProvider.notifier).initialize();
      if (!mounted) return;
      await ref
          .read(workspaceStateProvider.notifier)
          .initializeSampleBrowser(dawContext);
      if (!mounted) return;

      setState(() {
        _isRustInitialized = true;
      });
      // Runs in the background; a newer release is announced once.
      unawaited(ref.read(appUpdateProvider.notifier).checkForUpdate());
    } catch (e, stackTrace) {
      if (mounted) {
        ref
            .read(notificationProvider.notifier)
            .error(e, stackTrace: stackTrace);
        setState(() {
          _rustError = e;
          _rustStackTrace = stackTrace;
        });
      }
    }
  }

  /// Opens the settings store under the application-support directory,
  /// activates the saved language and warns about settings files that had to
  /// be reset.
  Future<void> _openSettings() async {
    final support = await getApplicationSupportDirectory();
    final recovered = await openSettings(supportDir: support.path);
    if (!mounted) return;
    await ref.read(languageProvider.notifier).initialize();
    for (final file in recovered) {
      ref
          .read(notificationProvider.notifier)
          .warn(
            tr('app-settings-reset-message', {
              'file': file.file,
              'reason': file.reason,
              'backup': file.backup,
            }),
            title: tr('app-settings-reset-title'),
          );
    }
  }

  /// Rebuilds every widget once, so each `tr` call in a build method shows
  /// the new language. Widget state and open routes are kept.
  void _rebuildForLanguage() {
    void markNeedsBuild(Element element) {
      element.markNeedsBuild();
      element.visitChildren(markNeedsBuild);
    }

    (context as Element).visitChildren(markNeedsBuild);
  }

  @override
  Widget build(BuildContext context) {
    final appearance = ref.watch(
      appearanceSettingsProvider.select(
        (state) => (
          themeMode: state.themeMode,
          palette: state.colorPalette,
          fontFamily: state.fontFamily,
          colorTheme: state.colorTheme,
        ),
      ),
    );
    // A loaded colour theme sets its own brightness, so it replaces both the
    // light and the dark theme.
    final colorTheme = appearance.colorTheme;
    final customTheme = colorTheme == null
        ? null
        : AppTheme.custom(colorTheme, fontFamily: appearance.fontFamily);
    final lightTheme =
        customTheme ??
        AppTheme.light(appearance.palette, fontFamily: appearance.fontFamily);
    final darkTheme =
        customTheme ??
        AppTheme.dark(appearance.palette, fontFamily: appearance.fontFamily);
    final themeMode = AppTheme.themeMode(appearance.themeMode);
    final language = ref.watch(
      languageProvider.select(
        (state) => (
          active: state.active?.code,
          codes: state.languages.map((language) => language.code).toList(),
        ),
      ),
    );
    ref.listen(languageProvider.select((state) => state.active?.code), (
      previous,
      next,
    ) {
      if (previous != null && previous != next) _rebuildForLanguage();
    });
    final locale = _locale(language.active);
    final supportedLocales = language.codes.isEmpty
        ? const [Locale('en', 'US')]
        : [for (final code in language.codes) ?_locale(code)];

    // Handle Rust Initialization Errors
    if (_rustError != null) {
      return MaterialApp(
        title: 'DigiDAW',
        theme: lightTheme,
        darkTheme: darkTheme,
        themeMode: themeMode,
        debugShowCheckedModeBanner: false,
        locale: locale,
        supportedLocales: supportedLocales,
        localizationsDelegates: GlobalMaterialLocalizations.delegates,
        builder: _notificationBuilder,
        home: ErrorInitScreen(err: _rustError!, stack: _rustStackTrace!),
      );
    }

    // Show Loading Screen while Rust boots up
    if (!_isRustInitialized) {
      return MaterialApp(
        title: 'DigiDAW',
        theme: lightTheme,
        darkTheme: darkTheme,
        themeMode: themeMode,
        debugShowCheckedModeBanner: false,
        locale: locale,
        supportedLocales: supportedLocales,
        localizationsDelegates: GlobalMaterialLocalizations.delegates,
        builder: _notificationBuilder,
        home: const LoadingScreen(),
      );
    }

    // Only the load phase picks the home screen; watching the whole project
    // would rebuild the app shell on every project publish.
    final projectPhase = ref.watch(
      projectProvider.select(
        (s) => s.when<({bool ready, Object? error, StackTrace? stack})>(
          data: (_) => (ready: true, error: null, stack: null),
          loading: () => (ready: false, error: null, stack: null),
          error: (err, stack) => (ready: false, error: err, stack: stack),
        ),
      ),
    );
    // The setter only notifies when the map actually changes
    _shortcutManager.shortcuts = ref.watch(activeShortcutMapProvider);

    return Shortcuts.manager(
      manager: _shortcutManager,
      child: MaterialApp(
        navigatorKey: filePickerNavigatorKey,
        title: 'DigiDAW',
        theme: lightTheme,
        darkTheme: darkTheme,
        themeMode: themeMode,
        debugShowCheckedModeBanner: false,
        locale: locale,
        supportedLocales: supportedLocales,
        localizationsDelegates: GlobalMaterialLocalizations.delegates,
        builder: _notificationBuilder,
        home: switch (projectPhase) {
          (error: final err?, stack: final stack, ready: _) => ErrorInitScreen(
            err: err,
            stack: stack,
          ),
          (ready: true, error: _, stack: _) => const MainScreen(),
          _ => const LoadingScreen(),
        },
      ),
    );
  }

  /// The Flutter locale of a language code such as `zh-CN`.
  static Locale? _locale(String? code) {
    if (code == null) return null;
    final parts = code.split('-');
    return Locale.fromSubtags(
      languageCode: parts.first,
      countryCode: parts.skip(1).firstOrNull,
    );
  }

  Widget _notificationBuilder(BuildContext context, Widget? child) {
    // Notifications stay above the blocking barrier so timeouts and failures
    // remain visible while the UI is blocked.
    return NotificationOverlay(
      child: BlockingTaskOverlay(child: child ?? const SizedBox.shrink()),
    );
  }
}
