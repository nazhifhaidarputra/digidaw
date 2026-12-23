import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:karbeat/app/providers/app_update_provider.dart';
import 'package:karbeat/app/theme/app_bar_colors.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/core/widgets/background_jobs_indicator.dart';
import 'package:karbeat/features/track/view/performance_monitor.dart';
import 'package:karbeat/features/update/view/update_button.dart';
import 'package:karbeat/features/workspace/view/master_scope.dart';

/// Height of the information bar along the top of the workspace.
const double kWorkspaceInfoBarHeight = 30;

/// A thin bar along the top of the workspace that only shows information:
/// a newer release, the master output scope, running background jobs, and
/// the engine performance monitor. Controls live in the dock at the bottom.
///
/// Shown on large screens only; on phones the space goes to the editor.
class WorkspaceInfoBar extends StatelessWidget {
  const WorkspaceInfoBar({super.key});

  @override
  Widget build(BuildContext context) {
    return const _TopBar(
      children: [
        _OnBar(child: UpdateButton()),
        // The scope takes whatever width the indicators leave.
        Expanded(child: MasterScope()),
        SizedBox(width: 8),
        _OnBar(child: BackgroundJobsIndicator()),
        SizedBox(width: 8),
        // The fixed height decides how many label rows fit per column.
        DawPerformanceMonitor(),
      ],
    );
  }
}

/// The top bar on screens too small for [WorkspaceInfoBar]: shown only to
/// offer a newer release.
class WorkspaceUpdateBar extends ConsumerWidget {
  const WorkspaceUpdateBar({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final hasUpdate = ref.watch(
      appUpdateProvider.select((state) => state.release != null),
    );
    if (!hasUpdate) return const SizedBox.shrink();
    return const _TopBar(children: [_OnBar(child: UpdateButton())]);
  }
}

class _TopBar extends StatelessWidget {
  const _TopBar({required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final bar = AppBarColors.of(context);
    return Container(
      height: kWorkspaceInfoBarHeight,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 2),
      decoration: BoxDecoration(
        color: bar?.background ?? colors.surfaceContainerLow,
        border: Border(bottom: BorderSide(color: colors.border)),
      ),
      child: Row(children: children),
    );
  }
}

/// Draws [child], which sits directly on the bar, in the bar's text colour
/// when the theme colours the bar.
class _OnBar extends StatelessWidget {
  const _OnBar({required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    final bar = AppBarColors.of(context);
    if (bar == null) return child;
    return Theme(data: bar.onBar(Theme.of(context)), child: child);
  }
}
