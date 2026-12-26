import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/features/setting/services/midi_controllers_provider.dart';

/// Lists the hardware MIDI controllers with a switch to turn each on or off.
class MidiControllersSection extends ConsumerWidget {
  const MidiControllersSection({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final controllers = ref.watch(
      midiControllersProvider.select((state) => state.controllers),
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(tr('settings-host-midi'), style: theme.textTheme.titleMedium),
        const SizedBox(height: 8),
        Text(tr('settings-host-midi-help')),
        const SizedBox(height: 8),
        if (controllers.isEmpty)
          Text(
            tr('settings-host-midi-none'),
            style: TextStyle(color: theme.colorScheme.onSurfaceVariant),
          ),
        for (final controller in controllers)
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(controller.name),
            subtitle: controller.enabled && !controller.connected
                ? Text(
                    tr('settings-host-midi-unavailable'),
                    style: TextStyle(color: theme.colorScheme.error),
                  )
                : null,
            value: controller.enabled,
            onChanged: (enabled) => unawaited(
              ref
                  .read(midiControllersProvider.notifier)
                  .setEnabled(controller.name, enabled: enabled),
            ),
          ),
      ],
    );
  }
}
