import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/notification_provider.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/formatter.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/services/cache_service.dart';
import 'package:karbeat/features/setting/view/info_card.dart';
import 'package:karbeat/src/rust/api/cache.dart';

/// Shows the disk space the cache takes and clears it.
class CacheCard extends ConsumerStatefulWidget {
  const CacheCard({super.key});

  @override
  ConsumerState<CacheCard> createState() => _CacheCardState();
}

class _CacheCardState extends ConsumerState<CacheCard> {
  bool _clearing = false;

  @override
  Widget build(BuildContext context) {
    final usage = ref.watch(cacheUsageProvider);
    return InfoCard(
      title: tr('settings-info-cache'),
      child: switch (usage.value) {
        null => const LinearProgressIndicator(),
        Error() => Row(
          children: [
            Expanded(child: Text(tr('settings-info-cache-unavailable'))),
            TextButton(
              onPressed: () => ref.invalidate(cacheUsageProvider),
              child: Text(tr('common-retry')),
            ),
          ],
        ),
        Ok(:final value) => _buildUsage(context, value),
      },
    );
  }

  Widget _buildUsage(BuildContext context, UiCacheUsage usage) {
    final clearable = usage.clearableBytes;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        InfoRow(
          label: tr('settings-info-cache-size'),
          value: formatFileSize(usage.totalBytes),
        ),
        InfoRow(
          label: tr('settings-info-cache-clearable'),
          value: formatFileSize(clearable),
        ),
        const SizedBox(height: 12),
        Text(tr('settings-info-cache-help')),
        const SizedBox(height: 12),
        FilledButton.tonalIcon(
          key: const ValueKey('clear-cache'),
          onPressed: _clearing || clearable == 0 ? null : () => _clear(usage),
          icon: _clearing
              ? const SizedBox.square(
                  dimension: 16,
                  child: CircularProgressIndicator(strokeWidth: 2),
                )
              : const Icon(Icons.cleaning_services_outlined),
          label: Text(tr('settings-info-cache-clear')),
        ),
      ],
    );
  }

  Future<void> _clear(UiCacheUsage before) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: Text(tr('settings-info-cache-clear-title')),
        content: Text(
          tr('settings-info-cache-clear-message', {
            'size': formatFileSize(before.clearableBytes),
          }),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(dialogContext).pop(false),
            child: Text(tr('common-cancel')),
          ),
          FilledButton(
            key: const ValueKey('confirm-clear-cache'),
            onPressed: () => Navigator.of(dialogContext).pop(true),
            child: Text(tr('settings-info-cache-clear')),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;

    setState(() => _clearing = true);
    final notifications = ref.read(notificationProvider.notifier);
    final cleared = await ref.read(cacheServiceProvider).clear();
    switch (cleared) {
      case Ok(value: final after):
        final freed = before.totalBytes - after.totalBytes;
        notifications.info(
          tr('settings-info-cache-cleared', {
            'size': formatFileSize(freed < 0 ? 0 : freed),
          }),
        );
      case Error(:final error):
        notifications.error(
          error,
          title: tr('settings-info-cache-clear-failed'),
        );
    }
    if (!mounted) return;
    ref.invalidate(cacheUsageProvider);
    setState(() => _clearing = false);
  }
}
