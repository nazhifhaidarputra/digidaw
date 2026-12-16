import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/models/app_distribution.dart';
import 'package:karbeat/features/setting/services/app_info_service.dart';

class InfoSettingsPage extends ConsumerWidget {
  const InfoSettingsPage({super.key});

  static const supportUrl =
      'https://github.com/nazhifhaidarputra/digidaw/issues';

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final infoState = ref.watch(infoSettingsProvider);
    final distribution = ref.watch(appDistributionProvider).value;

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
                tr('settings-menu-info'),
                key: const ValueKey('settings-page-info'),
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              const SizedBox(height: 8),
              Text(
                tr('settings-info-description'),
                style: Theme.of(context).textTheme.bodyLarge,
              ),
              const SizedBox(height: 24),
              _InfoCard(
                title: tr('settings-info-application'),
                child: infoState.isLoading
                    ? const LinearProgressIndicator()
                    : infoState.errorMessage != null
                    ? Row(
                        children: [
                          Expanded(
                            child: Text(
                              tr('settings-info-version-unavailable'),
                            ),
                          ),
                          TextButton(
                            onPressed: () => ref.invalidate(appVersionProvider),
                            child: Text(tr('common-retry')),
                          ),
                        ],
                      )
                    : Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          _InfoRow(
                            label: tr('settings-info-name'),
                            value: 'DigiDAW',
                          ),
                          _InfoRow(
                            label: tr('settings-info-version'),
                            value: infoState.version ?? tr('common-unknown'),
                          ),
                          if (distribution case final distribution?)
                            _InfoRow(
                              label: tr('settings-info-distribution'),
                              value: _distributionLabel(distribution),
                            ),
                        ],
                      ),
              ),
              const SizedBox(height: 16),
              _InfoCard(
                title: tr('settings-info-report-bug'),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(tr('settings-info-report-bug-help')),
                    const SizedBox(height: 12),
                    Row(
                      children: [
                        const Expanded(child: SelectableText(supportUrl)),
                        IconButton(
                          tooltip: tr('settings-info-copy-url'),
                          onPressed: () => _copySupportUrl(ref),
                          icon: const Icon(Icons.copy_outlined),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _copySupportUrl(WidgetRef ref) async {
    final result = await attemptAsync(
      () => Clipboard.setData(const ClipboardData(text: supportUrl)),
    );
    if (result.isErr()) {
      ref
          .read(notificationProvider.notifier)
          .error(result.err(), title: tr('settings-info-copy-url-failed'));
      return;
    }
    ref
        .read(notificationProvider.notifier)
        .info(tr('settings-info-url-copied'));
  }
}

class _InfoCard extends StatelessWidget {
  const _InfoCard({required this.title, required this.child});

  final String title;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: colors.surfaceContainerHigh,
        border: Border.all(color: colors.border),
        borderRadius: AppRadius.circular(AppRadius.sm),
      ),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(title, style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 12),
            child,
          ],
        ),
      ),
    );
  }
}

class _InfoRow extends StatelessWidget {
  const _InfoRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 3),
      child: Row(
        children: [
          SizedBox(
            width: 90,
            child: Text(
              label,
              style: Theme.of(
                context,
              ).textTheme.bodyMedium?.copyWith(color: colors.onSurfaceVariant),
            ),
          ),
          Expanded(child: SelectableText(value)),
        ],
      ),
    );
  }
}

/// The label of [distribution]; a marker this version does not know is shown
/// as written.
String _distributionLabel(AppDistributionInfo distribution) =>
    switch (distribution.kind) {
      AppDistribution.debian => tr('settings-info-distribution-debian'),
      AppDistribution.rpm => tr('settings-info-distribution-rpm'),
      AppDistribution.appImage => tr('settings-info-distribution-appimage'),
      AppDistribution.archive => tr('settings-info-distribution-archive'),
      AppDistribution.flatpak => tr('settings-info-distribution-flatpak'),
      AppDistribution.snap => tr('settings-info-distribution-snap'),
      AppDistribution.windowsInstaller => tr(
        'settings-info-distribution-windows-installer',
      ),
      AppDistribution.windowsPortable => tr(
        'settings-info-distribution-windows-portable',
      ),
      AppDistribution.chocolatey => tr('settings-info-distribution-chocolatey'),
      AppDistribution.scoop => tr('settings-info-distribution-scoop'),
      AppDistribution.winget => tr('settings-info-distribution-winget'),
      AppDistribution.source => tr('settings-info-distribution-source'),
      null => distribution.marker,
    };
