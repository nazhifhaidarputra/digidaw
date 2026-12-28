import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/automation_provider.dart';
import 'package:karbeat/app/providers/mixer_state.dart';
import 'package:karbeat/app/providers/project_provider.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/context_menu.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/parameter_knob.dart';
import 'package:karbeat/features/mixer/services/mixer_channel_targets.dart';
import 'package:karbeat/features/mixer/view/sidechain_input_dialog.dart';
import 'package:karbeat/features/plugins/services/plugin_ui_launcher.dart';
import 'package:karbeat/features/plugins/widgets/plugin_browser_dialog.dart';
import 'package:karbeat/features/track/view/plugin_automation_parameter_dialog.dart';
import 'package:karbeat/src/rust/api/mixer.dart';
import 'package:karbeat/src/rust/api/plugin.dart';

/// Opens the plugin browser and adds the picked effect to [target]'s rack.
Future<void> showAddEffectDialog({
  required BuildContext context,
  required WidgetRef ref,
  required UiMixerChannelTarget target,
}) {
  return showPluginBrowserDialog(
    context: context,
    pluginType: KarbeatPluginType.effect,
    onAdd: (plugin) => ref
        .read(mixerStateProvider.notifier)
        .addEffectToTarget(target, plugin.registryId),
  );
}

/// The effect rack of one mixer channel, titled with the channel's name.
class MixerEffectRack extends ConsumerWidget {
  final UiMixerChannelTarget target;

  const MixerEffectRack({super.key, required this.target});

  static const double _draggedElevation = 6;

  /// Raises the row being dragged above the others.
  static Widget _liftDraggedRow(
    Widget row,
    int index,
    Animation<double> animation,
  ) {
    return AnimatedBuilder(
      animation: animation,
      builder: (context, child) => Material(
        elevation:
            _draggedElevation * Curves.easeInOut.transform(animation.value),
        child: child,
      ),
      child: row,
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final colors = Theme.of(context).colorScheme;
    final rack = ref.watch(
      projectProvider.select((s) {
        final store = s.value;
        final channel = store == null ? null : target.channelIn(store.mixer);
        if (store == null || channel == null) return null;
        return (
          name: target.displayName(store.mixer, store.tracks),
          effects: channel.effects,
        );
      }),
    );
    if (rack == null) return const SizedBox.shrink();
    final effects = rack.effects;

    return Container(
      color: colors.surfaceContainerLow,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header
          Container(
            padding: const EdgeInsets.symmetric(vertical: 12, horizontal: 16),
            color: colors.surfaceContainer,
            child: Row(
              children: [
                Icon(Icons.blur_on, color: colors.primary, size: 18),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    tr('mixer-rack-effects', {'name': rack.name}),
                    style: TextStyle(
                      color: colors.onSurface,
                      fontWeight: FontWeight.bold,
                      backgroundColor: Colors.transparent,
                      fontSize: 14,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ),

          // Effects List
          Expanded(
            child: effects.isEmpty
                ? Center(
                    child: Text(
                      tr('mixer-no-effects'),
                      style: TextStyle(
                        color: colors.onSurfaceVariant,
                        fontStyle: FontStyle.italic,
                      ),
                    ),
                  )
                // Not a ReorderableListView: it moves the dragged row into the
                // overlay with a global key, and a tooltip still showing on
                // that row then breaks the layout of the split views.
                : ReorderableList(
                    padding: const EdgeInsets.all(8),
                    itemCount: effects.length,
                    proxyDecorator: _liftDraggedRow,
                    onReorderItem: (oldIndex, newIndex) {
                      ref
                          .read(mixerStateProvider.notifier)
                          .moveEffectOrder(
                            target: target,
                            effectId: effects[oldIndex].id,
                            newPosition: newIndex,
                          );
                    },
                    itemBuilder: (context, index) {
                      final effect = effects[index];
                      return Padding(
                        key: ValueKey(effect.id),
                        padding: const EdgeInsets.only(bottom: 8),
                        child: _EffectRackItem(
                          effect: effect,
                          index: index,
                          channelTarget: target,
                          pluginTarget: target.effectTarget(effect.id),
                        ),
                      );
                    },
                  ),
          ),

          // Add Effect Button
          Padding(
            padding: const EdgeInsets.all(8.0),
            child: ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: colors.secondaryContainer,
                foregroundColor: colors.onSecondaryContainer,
              ),
              onPressed: () => showAddEffectDialog(
                context: context,
                ref: ref,
                target: target,
              ),
              icon: const Icon(Icons.add, size: 16),
              label: Text(tr('mixer-add-effect-button')),
            ),
          ),
        ],
      ),
    );
  }
}

// =========================================================
// Effect Rack Item
// =========================================================

/// One effect slot in the rack: opens the plugin on tap, toggles bypass,
/// and offers slot actions from its context menu.
class _EffectRackItem extends ConsumerWidget {
  final UiEffectSummary effect;
  final int index;
  final UiMixerChannelTarget channelTarget;
  final UiPluginTarget pluginTarget;

  const _EffectRackItem({
    required this.effect,
    required this.index,
    required this.channelTarget,
    required this.pluginTarget,
  });

  Future<void> _openPlugin(BuildContext context, WidgetRef ref) {
    return openPluginInterface(
      context: context,
      ref: ref,
      target: pluginTarget,
      registryId: effect.registryId,
      instanceId: effect.id,
      pluginName: effect.name,
    );
  }

  void _setBypass(WidgetRef ref, bool bypass) {
    ref
        .read(mixerStateProvider.notifier)
        .setEffectBypass(
          target: channelTarget,
          effectId: effect.id,
          bypass: bypass,
        );
  }

  void _setMix(WidgetRef ref, double mix) {
    ref
        .read(mixerStateProvider.notifier)
        .setEffectMix(target: channelTarget, effectId: effect.id, mix: mix);
  }

  void _remove(WidgetRef ref) {
    ref
        .read(mixerStateProvider.notifier)
        .removeEffectFromTargetMixerChannel(
          target: channelTarget,
          effectId: effect.id,
        );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final colors = Theme.of(context).colorScheme;
    final enabled = !effect.bypass;

    return ContextMenuWrapper(
      title: effect.name,
      actions: [
        DawContextAction(
          title: tr('mixer-open-plugin'),
          icon: Icons.open_in_new,
          onTap: () => _openPlugin(context, ref),
        ),
        DawContextAction(
          title: tr('mixer-sidechain-input'),
          icon: Icons.alt_route,
          onTap: () => showSidechainInputDialog(
            context: context,
            target: pluginTarget,
            registryId: effect.registryId,
            pluginName: effect.name,
          ),
        ),
        DawContextAction(
          title: tr('mixer-add-automation-on'),
          icon: Icons.timeline,
          onTap: () => showPluginAutomationParameterDialog(
            context: context,
            target: pluginTarget,
            ownerName: effect.name,
          ),
        ),
        DawContextAction(
          title: tr('mixer-automate-effect-mix'),
          icon: Icons.tune,
          onTap: () => ref
              .read(automationProvider.notifier)
              .handleAddEffectMixAutomation(
                target: pluginTarget,
                label: tr('mixer-effect-mix-lane', {'name': effect.name}),
                mix: effect.mix,
              ),
        ),
        DawContextAction(
          title: enabled
              ? tr('mixer-effect-bypass')
              : tr('mixer-effect-enable'),
          icon: enabled ? Icons.power_off : Icons.power_settings_new,
          onTap: () => _setBypass(ref, enabled),
        ),
        DawContextAction(
          title: tr('mixer-remove-effect'),
          icon: Icons.delete_outline,
          isDestructive: true,
          onTap: () => _remove(ref),
        ),
      ],
      child: Material(
        color: enabled
            ? colors.surfaceContainer
            : colors.surfaceContainerLowest,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.sm),
          side: BorderSide(color: colors.border),
        ),
        child: ListTile(
          dense: true,
          contentPadding: const EdgeInsets.only(left: 4, right: 4),
          leading: IconButton(
            tooltip: enabled
                ? tr('mixer-effect-bypass')
                : tr('mixer-effect-enable'),
            visualDensity: VisualDensity.compact,
            onPressed: () => _setBypass(ref, enabled),
            icon: Icon(
              Icons.power_settings_new,
              color: enabled ? colors.primary : colors.outline,
              size: 16,
            ),
          ),
          minLeadingWidth: 0,
          horizontalTitleGap: 0,
          title: Text(
            effect.name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: enabled ? colors.onSurface : colors.onSurfaceVariant,
            ),
          ),
          subtitle: Text(
            enabled
                ? tr('mixer-effect-id', {'id': effect.id})
                : tr('mixer-effect-bypassed-id', {'id': effect.id}),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: colors.onSurfaceVariant),
          ),
          trailing: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              _EffectMixKnob(
                mix: effect.mix,
                enabled: enabled,
                onChanged: (mix) => _setMix(ref, mix),
              ),
              IconButton(
                tooltip: tr('mixer-remove-effect'),
                visualDensity: VisualDensity.compact,
                onPressed: () => _remove(ref),
                icon: Icon(Icons.close, color: colors.error, size: 16),
              ),
              ReorderableDragStartListener(
                index: index,
                child: Padding(
                  padding: const EdgeInsets.all(8),
                  child: Icon(
                    Icons.drag_handle,
                    color: colors.onSurfaceVariant,
                    size: 18,
                  ),
                ),
              ),
            ],
          ),
          onTap: () => _openPlugin(context, ref),
        ),
      ),
    );
  }
}

/// The slot's host dry/wet mix: a small knob over its percentage. Works for
/// every effect, including plugins without a mix control of their own.
/// Double-click returns it to fully wet.
class _EffectMixKnob extends StatelessWidget {
  final double mix;
  final bool enabled;
  final ValueChanged<double> onChanged;

  const _EffectMixKnob({
    required this.mix,
    required this.enabled,
    required this.onChanged,
  });

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final percent = (mix * 100).round();
    return Tooltip(
      message: tr('mixer-effect-mix-tooltip', {'percent': percent}),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          DigidawParameterKnob(
            value: mix,
            min: 0,
            max: 1,
            defaultValue: 1,
            step: 0.01,
            diameter: 24,
            sensitivity: 120,
            activeColor: enabled ? colors.primary : colors.outline,
            onChanged: onChanged,
          ),
          Text(
            tr('mixer-effect-mix-percent', {'percent': percent}),
            style: TextStyle(color: colors.onSurfaceVariant, fontSize: 9),
          ),
        ],
      ),
    );
  }
}
