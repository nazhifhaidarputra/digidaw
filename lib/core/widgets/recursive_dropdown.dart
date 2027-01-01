import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

// =====================================
// Entries
// =====================================

/// One row of a [RecursiveDropdown].
sealed class DropdownEntry {
  const DropdownEntry();
}

/// A row that does something and closes the whole dropdown.
class DropdownItem extends DropdownEntry {
  const DropdownItem({
    this.key,
    required this.label,
    required this.onSelected,
    this.isChecked,
    this.leading,
    this.trailing,
  });

  final Key? key;
  final String label;

  /// Runs after the dropdown has closed. Null disables the row.
  final VoidCallback? onSelected;

  /// Marks the chosen row. Null leaves no room for the mark.
  final bool? isChecked;
  final Widget? leading;
  final Widget? trailing;
}

/// A row that opens more rows beside it.
class DropdownSubmenu extends DropdownEntry {
  const DropdownSubmenu({
    this.key,
    required this.label,
    required this.entries,
    this.isChecked,
    this.leading,
  });

  final Key? key;
  final String label;
  final DropdownEntriesBuilder entries;

  /// Marks the row that holds the chosen one. Null leaves no room for the mark.
  final bool? isChecked;
  final Widget? leading;
}

/// A line between rows.
class DropdownDivider extends DropdownEntry {
  const DropdownDivider();
}

/// Builds the rows when the dropdown opens, and again when what it watches
/// changes.
typedef DropdownEntriesBuilder = List<DropdownEntry> Function(WidgetRef ref);

/// Builds the button of a dropdown. Calling [toggle] opens or closes it.
typedef DropdownButtonBuilder =
    Widget Function(BuildContext context, VoidCallback toggle);

// =====================================
// Dropdown
// =====================================

/// A dropdown whose rows can open dropdowns of their own, to any depth.
///
/// What is open follows the pointer and not the keyboard focus. A submenu of
/// Flutter's `SubmenuButton` closes as soon as something else takes the focus,
/// which the workspace does for its shortcuts. It also closes when the pointer
/// crosses another row on the way to it; here another row has to be pointed at
/// for a moment first.
class RecursiveDropdown extends StatefulWidget {
  const RecursiveDropdown({
    super.key,
    required this.entries,
    required this.builder,
    this.opensOnHover = false,
    this.opensBeside = false,
    this.offset = Offset.zero,
  });

  final DropdownEntriesBuilder entries;
  final DropdownButtonBuilder builder;

  /// Whether pointing at the button opens the dropdown, and leaving both
  /// closes it.
  final bool opensOnHover;

  /// Whether the rows open at the end of the button instead of below it.
  final bool opensBeside;

  /// Moves the rows away from where they would open.
  final Offset offset;

  @override
  State<RecursiveDropdown> createState() => _RecursiveDropdownState();
}

class _RecursiveDropdownState extends State<RecursiveDropdown> {
  /// How long the pointer may be outside before a dropdown that opens on hover
  /// closes. It gives the pointer time to cross a gap.
  static const _closeDelay = Duration(milliseconds: 250);

  final _controller = MenuController();
  final _panelFocus = FocusNode(debugLabel: 'Dropdown', skipTraversal: true);
  Timer? _closeTimer;
  bool _isButtonHovered = false;

  /// Panels of this dropdown and its submenus that the pointer is over.
  int _hoveredPanels = 0;

  @override
  void dispose() {
    _closeTimer?.cancel();
    _panelFocus.dispose();
    super.dispose();
  }

  void _hoverButton(bool isHovered) {
    _isButtonHovered = isHovered;
    if (isHovered && !_controller.isOpen) _controller.open();
    _followPointer();
  }

  void _hoverPanel(bool isHovered) {
    _hoveredPanels += isHovered ? 1 : -1;
    _followPointer();
  }

  void _followPointer() {
    _closeTimer?.cancel();
    if (!widget.opensOnHover || !mounted || !_controller.isOpen) return;
    if (_isButtonHovered || _hoveredPanels > 0) return;
    _closeTimer = Timer(_closeDelay, _controller.close);
  }

  void _toggle() {
    if (!_controller.isOpen) {
      _controller.open();
    } else if (!_isButtonHovered) {
      // A click on a button that opened by itself must not undo that.
      _controller.close();
      return;
    }
    _panelFocus.focusAfterFrame();
  }

  @override
  Widget build(BuildContext context) {
    final button = MenuAnchor(
      controller: _controller,
      style: widget.opensBeside
          ? const MenuStyle(alignment: AlignmentDirectional.topEnd)
          : null,
      alignmentOffset: widget.offset,
      menuChildren: [
        _DropdownPanel(
          entries: widget.entries,
          focusNode: _panelFocus,
          onHover: _hoverPanel,
        ),
      ],
      builder: (context, _, _) => widget.builder(context, _toggle),
    );
    if (!widget.opensOnHover) return button;
    return MouseRegion(
      onEnter: (_) => _hoverButton(true),
      onExit: (_) => _hoverButton(false),
      child: button,
    );
  }
}

extension on FocusNode {
  /// Takes the focus once the widgets that hold this node are built.
  void focusAfterFrame() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (context?.mounted ?? false) requestFocus();
    });
  }
}

// =====================================
// Rows
// =====================================

/// The rows of one level, and which of them has its submenu open.
class _DropdownPanel extends ConsumerStatefulWidget {
  const _DropdownPanel({
    required this.entries,
    required this.focusNode,
    required this.onHover,
    this.onBack,
  });

  final DropdownEntriesBuilder entries;

  /// Holds the focus until an arrow key moves it to a row.
  final FocusNode focusNode;

  /// Told when the pointer enters or leaves this panel or one below it.
  final ValueChanged<bool> onHover;

  /// Closes this level from the keyboard.
  final VoidCallback? onBack;

  @override
  ConsumerState<_DropdownPanel> createState() => _DropdownPanelState();
}

class _DropdownPanelState extends ConsumerState<_DropdownPanel> {
  /// How long the pointer has to stay on another row before that row replaces
  /// the open submenu.
  static const _switchDelay = Duration(milliseconds: 250);

  static const double _maxLabelWidth = 480;

  MenuController? _open;
  FocusNode? _openPanel;
  Timer? _switchTimer;
  bool _isHovered = false;

  @override
  void dispose() {
    _switchTimer?.cancel();
    // A region that goes away under the pointer does not report its exit.
    if (_isHovered) widget.onHover(false);
    super.dispose();
  }

  void _setHovered(bool isHovered) {
    _isHovered = isHovered;
    widget.onHover(isHovered);
  }

  void _openSubmenu(MenuController submenu, FocusNode panel) {
    _switchTimer?.cancel();
    _open = submenu;
    _openPanel = panel;
    if (!submenu.isOpen) submenu.open();
  }

  void _closeSubmenu() {
    _switchTimer?.cancel();
    _open?.close();
    _open = null;
    _openPanel = null;
  }

  /// The pointer is on a row without a submenu, or on the one of [submenu].
  void _pointAt(MenuController? submenu, FocusNode? panel) {
    void show() {
      if (submenu == null || panel == null) return _closeSubmenu();
      _openSubmenu(submenu, panel);
    }

    _switchTimer?.cancel();
    final isAnotherOpen = (_open?.isOpen ?? false) && _open != submenu;
    if (isAnotherOpen) {
      _switchTimer = Timer(_switchDelay, show);
    } else {
      show();
    }
  }

  /// Whether the pointer moves towards the open submenu, so that the rows on
  /// its way are not meant.
  bool _headsForSubmenu(PointerHoverEvent event) {
    final box = _openPanel?.context?.findRenderObject();
    if (box is! RenderBox || !box.hasSize) return false;
    final side = box.localToGlobal(box.size.center(Offset.zero)).dx;
    return (side - event.position.dx) * event.delta.dx > 0;
  }

  void _hoverSubmenu(bool isHovered) {
    if (isHovered) _switchTimer?.cancel();
    widget.onHover(isHovered);
  }

  KeyEventResult _handleKey(FocusNode node, KeyEvent event) {
    if (event is KeyUpEvent) return KeyEventResult.ignored;
    final onBack = widget.onBack;
    switch (event.logicalKey) {
      case LogicalKeyboardKey.arrowLeft when onBack != null:
        onBack();
      case LogicalKeyboardKey.arrowDown when node.hasPrimaryFocus:
        node.nextFocus();
      case LogicalKeyboardKey.arrowUp when node.hasPrimaryFocus:
        node.previousFocus();
      default:
        return KeyEventResult.ignored;
    }
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) => MouseRegion(
    onEnter: (_) => _setHovered(true),
    onExit: (_) => _setHovered(false),
    child: Focus(
      focusNode: widget.focusNode,
      onKeyEvent: _handleKey,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final entry in widget.entries(ref))
            switch (entry) {
              DropdownDivider() => const Divider(height: 9),
              DropdownItem() => _pointable(null, null, _buildItem(entry)),
              DropdownSubmenu() => _SubmenuRow(key: entry.key, entry: entry),
            },
        ],
      ),
    ),
  );

  Widget _pointable(MenuController? submenu, FocusNode? panel, Widget row) =>
      MouseRegion(
        onEnter: (_) => _pointAt(submenu, panel),
        onHover: (event) {
          final isSwitching = _switchTimer?.isActive ?? false;
          if (isSwitching && _headsForSubmenu(event)) _pointAt(submenu, panel);
        },
        onExit: (_) => _switchTimer?.cancel(),
        child: row,
      );

  Widget _buildItem(DropdownItem entry) => MenuItemButton(
    key: entry.key,
    requestFocusOnHover: false,
    leadingIcon: _leadingOf(entry.isChecked, entry.leading),
    trailingIcon: entry.trailing,
    onPressed: entry.onSelected,
    child: _label(entry.label),
  );

  static Widget? _leadingOf(bool? isChecked, Widget? leading) =>
      switch (isChecked) {
        true => const Icon(Icons.check, size: 18),
        false => leading ?? const SizedBox(width: 18),
        null => leading,
      };

  static Widget _label(String label) => ConstrainedBox(
    constraints: const BoxConstraints(maxWidth: _maxLabelWidth),
    child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis),
  );
}

/// A row with a dropdown of its own beside it.
class _SubmenuRow extends StatefulWidget {
  const _SubmenuRow({super.key, required this.entry});

  final DropdownSubmenu entry;

  @override
  State<_SubmenuRow> createState() => _SubmenuRowState();
}

class _SubmenuRowState extends State<_SubmenuRow> {
  final _controller = MenuController();
  final _rowFocus = FocusNode(debugLabel: 'Dropdown row');
  final _panelFocus = FocusNode(debugLabel: 'Dropdown', skipTraversal: true);

  @override
  void dispose() {
    _rowFocus.dispose();
    _panelFocus.dispose();
    super.dispose();
  }

  _DropdownPanelState get _level =>
      context.findAncestorStateOfType<_DropdownPanelState>()!;

  void _enter() {
    _level._openSubmenu(_controller, _panelFocus);
    _panelFocus.focusAfterFrame();
  }

  void _leave() {
    _level._closeSubmenu();
    _rowFocus.requestFocus();
  }

  KeyEventResult _handleKey(FocusNode _, KeyEvent event) {
    final opens =
        event is KeyDownEvent &&
        event.logicalKey == LogicalKeyboardKey.arrowRight &&
        _rowFocus.hasPrimaryFocus;
    if (!opens) return KeyEventResult.ignored;
    _enter();
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    final entry = widget.entry;
    final level = _level;
    final colors = Theme.of(context).colorScheme;

    // The first row of the submenu lines up with this row.
    final padding = MenuTheme.of(context).style?.padding?.resolve(const {});
    final inset = padding?.resolve(Directionality.of(context)).top ?? 8;

    return level._pointable(
      _controller,
      _panelFocus,
      MenuAnchor(
        controller: _controller,
        style: const MenuStyle(alignment: AlignmentDirectional.topEnd),
        alignmentOffset: Offset(0, -inset),
        onOpen: () => setState(() {}),
        onClose: () {
          if (mounted) setState(() {});
        },
        menuChildren: [
          _DropdownPanel(
            entries: entry.entries,
            focusNode: _panelFocus,
            onHover: level._hoverSubmenu,
            onBack: _leave,
          ),
        ],
        // Inside the anchor, which moves the focus with the arrow keys itself.
        builder: (context, controller, _) => Focus(
          canRequestFocus: false,
          skipTraversal: true,
          onKeyEvent: _handleKey,
          child: Semantics(
            expanded: controller.isOpen,
            child: MenuItemButton(
              focusNode: _rowFocus,
              requestFocusOnHover: false,
              closeOnActivate: false,
              style: controller.isOpen
                  ? ButtonStyle(
                      backgroundColor: WidgetStatePropertyAll(
                        colors.onSurface.withValues(alpha: 0.08),
                      ),
                    )
                  : null,
              leadingIcon: _DropdownPanelState._leadingOf(
                entry.isChecked,
                entry.leading,
              ),
              trailingIcon: Icon(
                Icons.chevron_right,
                size: 18,
                color: colors.onSurfaceVariant,
              ),
              onPressed: _enter,
              child: _DropdownPanelState._label(entry.label),
            ),
          ),
        ),
      ),
    );
  }
}
