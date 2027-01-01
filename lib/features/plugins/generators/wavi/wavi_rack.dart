import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/widgets/recursive_dropdown.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_editing.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_formats.dart';
import 'package:karbeat/features/plugins/generators/wavi/wavi_oscillators.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_menu.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/src/rust/api/wavi.dart' as wavi_api;

/// The effect rack: the main chain and two buses.
mixin WaviRack<T extends AbstractPluginScreen>
    on WaviEditing<T>, WaviOscillators<T> {
  static const int _slots = 8;

  int _shownChain = 0;

  Widget buildRack(BuildContext context) {
    final chain = patch?.rack[_shownChain];
    if (chain == null) return const SizedBox.shrink();
    final colors = Theme.of(context).colorScheme;

    // Places of the playing order that hold an effect.
    final used = [
      for (final (place, slot) in chain.order.indexed)
        if (chain.effects[slot].kind != 0) place,
    ];

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: 16,
      children: [
        Wrap(
          spacing: 24,
          runSpacing: 16,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            PluginSegments(
              labels: [
                tr('plugins-wavi-main-chain'),
                tr('plugins-wavi-bus', {'number': 1}),
                tr('plugins-wavi-bus', {'number': 2}),
              ],
              selected: _shownChain,
              onSelected: (index) => setState(() => _shownChain = index),
            ),
            if (_shownChain > 0)
              waviKnob('master/bus${_shownChain}_send', format: formatLevel),
          ],
        ),
        if (used.isEmpty)
          Text(
            tr('plugins-wavi-rack-empty'),
            style: TextStyle(color: colors.onSurfaceVariant),
          ),
        ReorderableList(
          shrinkWrap: true,
          physics: const NeverScrollableScrollPhysics(),
          itemCount: used.length,
          onReorderItem: (from, to) => _move(used[from], used[to]),
          itemBuilder: (context, index) {
            final slot = chain.order[used[index]];
            return Padding(
              key: ValueKey((_shownChain, slot)),
              padding: const EdgeInsets.only(bottom: 12),
              child: _buildEffect(
                context,
                chain.effects[slot],
                slot,
                index: index,
                splitAbove: _splitAbove(chain, used, index),
                onUp: index == 0
                    ? null
                    : () => _move(used[index], used[index - 1]),
                onDown: index == used.length - 1
                    ? null
                    : () => _move(used[index], used[index + 1]),
              ),
            );
          },
        ),
        Align(
          alignment: Alignment.centerLeft,
          child: _buildAdd(isFull: used.length == _slots),
        ),
      ],
    );
  }

  /// The split whose parts the effect at [index] can choose from.
  wavi_api.UiWaviEffectKind? _splitAbove(
    wavi_api.UiWaviChain chain,
    List<int> used,
    int index,
  ) {
    for (final place in used.take(index).toList().reversed) {
      final kind = catalog.effects[chain.effects[chain.order[place]].kind];
      if (kind.parts.isNotEmpty) return kind;
    }
    return null;
  }

  Future<void> _move(int from, int to) => editPatch(
    () => wavi_api.moveWaviEffect(
      ctx: ctx,
      generatorId: generatorId,
      chain: _shownChain,
      from: from,
      to: to,
    ),
  );

  Future<void> _setKind(int slot, int kind) {
    final chain = _shownChain;
    return editPatch(
      () => wavi_api.setWaviEffect(
        ctx: ctx,
        generatorId: generatorId,
        chain: chain,
        slot: slot,
        kind: kind,
      ),
    );
  }

  Future<void> _setOptions(int slot, wavi_api.UiWaviEffect options) {
    final chain = _shownChain;
    return editPatch(
      () => wavi_api.setWaviEffectOptions(
        ctx: ctx,
        generatorId: generatorId,
        chain: chain,
        slot: slot,
        options: options,
      ),
    );
  }

  Widget _buildAdd({required bool isFull}) {
    final chain = _shownChain;
    return RecursiveDropdown(
      entries: (_) => [
        for (final (kind, effect) in catalog.effects.indexed.skip(1))
          DropdownItem(
            label: effect.name,
            onSelected: () => editPatch(
              () => wavi_api.addWaviEffect(
                ctx: ctx,
                generatorId: generatorId,
                chain: chain,
                kind: kind,
              ),
            ),
          ),
      ],
      builder: (context, toggle) => OutlinedButton.icon(
        onPressed: isFull ? null : toggle,
        icon: const Icon(Icons.add, size: 16),
        label: Text(
          isFull ? tr('plugins-wavi-rack-full') : tr('plugins-wavi-add-effect'),
        ),
      ),
    );
  }

  Widget _buildEffect(
    BuildContext context,
    wavi_api.UiWaviEffect effect,
    int slot, {
    required int index,
    required wavi_api.UiWaviEffectKind? splitAbove,
    required VoidCallback? onUp,
    required VoidCallback? onDown,
  }) {
    final colors = Theme.of(context).colorScheme;
    final kind = catalog.effects[effect.kind];
    final path = 'fx${_shownChain * _slots + slot}';

    return Container(
      padding: const EdgeInsets.fromLTRB(8, 4, 12, 12),
      decoration: BoxDecoration(
        color: colors.surfaceContainerLow,
        border: Border.all(color: colors.border),
        borderRadius: AppRadius.circular(AppRadius.sm),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 8,
        children: [
          Row(
            children: [
              ReorderableDragStartListener(
                index: index,
                child: MouseRegion(
                  cursor: SystemMouseCursors.grab,
                  child: Padding(
                    padding: const EdgeInsets.all(8),
                    child: Icon(
                      Icons.drag_indicator,
                      size: 18,
                      color: colors.onSurfaceVariant,
                    ),
                  ),
                ),
              ),
              Expanded(
                child: Text(
                  kind.name,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: colors.onSurface,
                    fontSize: 13,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
              headerSwitch(spec('$path/on')),
              IconButton(
                onPressed: onUp,
                tooltip: tr('plugins-wavi-move-up'),
                icon: const Icon(Icons.arrow_upward, size: 18),
              ),
              IconButton(
                onPressed: onDown,
                tooltip: tr('plugins-wavi-move-down'),
                icon: const Icon(Icons.arrow_downward, size: 18),
              ),
              IconButton(
                onPressed: () => _setKind(slot, 0),
                tooltip: tr('plugins-wavi-remove-effect', {'name': kind.name}),
                icon: const Icon(Icons.close, size: 18),
              ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.only(left: 8),
            child: Wrap(
              spacing: 8,
              runSpacing: 12,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                if (effect.kind == _convolution) _buildImpulse(effect, slot),
                for (final (number, knob) in kind.knobs.indexed)
                  _buildKnob(path, number + 1, knob),
                if (kind.parts.isEmpty)
                  waviKnob('$path/mix', format: formatPercent),
                if (splitAbove != null && kind.parts.isEmpty)
                  PluginMenu(
                    label: splitAbove.name,
                    options: [tr('plugins-wavi-whole'), ...splitAbove.parts],
                    selected: effect.splitPart,
                    onSelected: (part) =>
                        _setOptions(slot, effect.copyWith(splitPart: part)),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  /// Place of the convolution in the catalog.
  late final int _convolution = catalog.effects.indexWhere(
    (effect) => effect.name == 'Convolution',
  );

  Widget _buildKnob(String path, int number, wavi_api.UiWaviKnob knob) {
    final parameter = spec('$path/p$number');
    if (knob.scale case wavi_api.UiWaviScale_Choice(:final names)) {
      final last = names.length - 1;
      return PluginMenu(
        label: knob.name,
        options: names,
        selected: effectValue(knob.scale, valueOf(parameter)).round(),
        width: 124,
        onSelected: (index) => setOnce(parameter, index / last),
      );
    }
    return waviKnob(
      '$path/p$number',
      label: knob.name,
      format: (turn) => formatEffect(knob, turn),
    );
  }

  Widget _buildImpulse(wavi_api.UiWaviEffect effect, int slot) {
    final source = effect.impulseSource;
    return buildSourceMenu(
      label: tr('plugins-wavi-impulse'),
      chosen: source,
      none: catalog.impulses[effect.impulse],
      onChosen: (chosen) =>
          _setOptions(slot, effect.copyWith(impulseSource: chosen)),
      before: [
        for (final (index, name) in catalog.impulses.indexed)
          DropdownItem(
            label: name,
            isChecked: source == null && index == effect.impulse,
            onSelected: () => _setOptions(
              slot,
              effect.copyWith(impulse: index, impulseSource: null),
            ),
          ),
        const DropdownDivider(),
      ],
    );
  }
}
