import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';

/// Shows [panel] next to a point of [child] and above the rest of the page,
/// so that a small [child] does not cut it off.
class AnchoredPanel extends StatefulWidget {
  const AnchoredPanel({
    super.key,
    required this.anchor,
    required this.panel,
    required this.child,
  });

  /// The point, as shares of the size of [child]. Null hides the panel.
  final Offset? anchor;
  final WidgetBuilder panel;
  final Widget child;

  @override
  State<AnchoredPanel> createState() => _AnchoredPanelState();
}

class _AnchoredPanelState extends State<AnchoredPanel> {
  /// Space kept between the panel and the edges of the page.
  static const double _margin = 8;

  final _overlay = OverlayPortalController()..show();

  @override
  Widget build(BuildContext context) => OverlayPortal.overlayChildLayoutBuilder(
    controller: _overlay,
    overlayChildBuilder: (context, info) {
      final anchor = widget.anchor;
      if (anchor == null) return const SizedBox.shrink();

      return CustomSingleChildLayout(
        delegate: _BesidePoint(
          point: MatrixUtils.transformPoint(
            info.childPaintTransform,
            Offset(
              anchor.dx * info.childSize.width,
              anchor.dy * info.childSize.height,
            ),
          ),
          margins:
              MediaQuery.paddingOf(context) + const EdgeInsets.all(_margin),
        ),
        child: _frame(context),
      );
    },
    child: widget.child,
  );

  Widget _frame(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        borderRadius: AppRadius.circular(AppRadius.md),
        boxShadow: AppDepth.shadows(colors),
      ),
      child: Material(
        color: colors.surfaceContainerHigh,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.md),
          side: BorderSide(color: colors.borderStrong),
        ),
        clipBehavior: Clip.antiAlias,
        child: SingleChildScrollView(child: widget.panel(context)),
      ),
    );
  }
}

/// Puts the panel on the first side of [point] that has room for all of it:
/// below, above, right, then left.
class _BesidePoint extends SingleChildLayoutDelegate {
  const _BesidePoint({required this.point, required this.margins});

  static const double _gap = 20;

  final Offset point;
  final EdgeInsets margins;

  @override
  BoxConstraints getConstraintsForChild(BoxConstraints constraints) =>
      constraints.loosen().deflate(margins);

  @override
  Offset getPositionForChild(Size size, Size panel) {
    final page = margins.deflateRect(Offset.zero & size);
    final lastX = math.max(page.left, page.right - panel.width);
    final lastY = math.max(page.top, page.bottom - panel.height);
    final x = (point.dx - panel.width / 2).clamp(page.left, lastX);
    final y = (point.dy - panel.height / 2).clamp(page.top, lastY);

    final below = point.dy + _gap;
    if (below <= lastY) return Offset(x, below);

    final above = point.dy - _gap - panel.height;
    if (above >= page.top) return Offset(x, above);

    final right = point.dx + _gap;
    if (right <= lastX) return Offset(right, y);

    final left = point.dx - _gap - panel.width;
    return Offset(left >= page.left ? left : lastX, y);
  }

  @override
  bool shouldRelayout(_BesidePoint old) =>
      old.point != point || old.margins != margins;
}
