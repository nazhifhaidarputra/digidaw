import 'package:flutter/material.dart';
import 'package:karbeat/app/theme/app_bar_colors.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/features/setting/models/app_color_theme.dart';
import 'package:karbeat/features/setting/models/appearance_settings_state.dart';

abstract final class AppTheme {
  static ThemeMode themeMode(AppThemeMode mode) => switch (mode) {
    AppThemeMode.system => ThemeMode.system,
    AppThemeMode.light => ThemeMode.light,
    AppThemeMode.dark => ThemeMode.dark,
  };

  static ThemeData light(AppColorPalette palette, {String? fontFamily}) {
    return _build(Brightness.light, palette, fontFamily: fontFamily);
  }

  static ThemeData dark(AppColorPalette palette, {String? fontFamily}) {
    return _build(Brightness.dark, palette, fontFamily: fontFamily);
  }

  static Color seedColor(AppColorPalette palette) => switch (palette) {
    AppColorPalette.purple => Colors.purple,
    AppColorPalette.blue => Colors.blue,
    AppColorPalette.teal => Colors.teal,
    AppColorPalette.orange => Colors.orange,
    AppColorPalette.red => Colors.red,
    AppColorPalette.green => Colors.green,
    AppColorPalette.pink => Colors.pink,
    AppColorPalette.cyan => Colors.cyan,
    AppColorPalette.indigo => Colors.indigo,
    AppColorPalette.amber => Colors.amber,
    AppColorPalette.lime => Colors.lime,
    AppColorPalette.magenta => const Color(0xFFD500F9),
    AppColorPalette.graphite => Colors.blueGrey,
  };

  /// Theme for a loaded colour theme, which sets its own brightness.
  static ThemeData custom(AppColorTheme theme, {String? fontFamily}) {
    return _fromColorScheme(
      ColorScheme(
        brightness: theme.brightness,
        primary: theme.primary,
        onPrimary: theme.onPrimary,
        primaryContainer: theme.primaryContainer,
        onPrimaryContainer: theme.onPrimaryContainer,
        secondary: theme.secondary,
        onSecondary: theme.onSecondary,
        secondaryContainer: theme.secondaryContainer,
        onSecondaryContainer: theme.onSecondaryContainer,
        tertiary: theme.tertiary,
        onTertiary: theme.onTertiary,
        tertiaryContainer: theme.tertiaryContainer,
        onTertiaryContainer: theme.onTertiaryContainer,
        error: theme.error,
        onError: theme.onError,
        errorContainer: theme.errorContainer,
        onErrorContainer: theme.onErrorContainer,
        surface: theme.surface,
        onSurface: theme.onSurface,
        onSurfaceVariant: theme.onSurfaceVariant,
        surfaceContainerLowest: theme.surfaceContainerLowest,
        surfaceContainerLow: theme.surfaceContainerLow,
        surfaceContainer: theme.surfaceContainer,
        surfaceContainerHigh: theme.surfaceContainerHigh,
        surfaceContainerHighest: theme.surfaceContainerHighest,
        outline: theme.outline,
        outlineVariant: theme.outlineVariant,
        inverseSurface: theme.inverseSurface,
        onInverseSurface: theme.onInverseSurface,
        inversePrimary: theme.inversePrimary,
      ),
      fontFamily: fontFamily,
      appBar: switch (theme.appBar) {
        final background? => AppBarColors.resolve(background, theme.onAppBar),
        null => null,
      },
    );
  }

  static ThemeData _build(
    Brightness brightness,
    AppColorPalette palette, {
    String? fontFamily,
  }) {
    return _fromColorScheme(
      ColorScheme.fromSeed(
        seedColor: seedColor(palette),
        brightness: brightness,
      ),
      fontFamily: fontFamily,
    );
  }

  static ThemeData _fromColorScheme(
    ColorScheme colorScheme, {
    String? fontFamily,
    AppBarColors? appBar,
  }) {
    final border = BorderSide(color: colorScheme.border);
    final controlShape = RoundedRectangleBorder(
      borderRadius: AppRadius.circular(AppRadius.sm),
    );
    // Menus keep their items inset by [menuInset], so an item's highlight
    // is concentric with the menu's corner.
    const menuInset = 4.0;
    final menuItemShape = RoundedRectangleBorder(
      borderRadius: AppRadius.inner(AppRadius.md, menuInset),
    );
    final menuStyle = MenuStyle(
      backgroundColor: WidgetStatePropertyAll(colorScheme.surfaceContainerHigh),
      surfaceTintColor: const WidgetStatePropertyAll(Colors.transparent),
      shadowColor: WidgetStatePropertyAll(colorScheme.depthShadow),
      padding: const WidgetStatePropertyAll(EdgeInsets.all(menuInset)),
      shape: WidgetStatePropertyAll(
        RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.md),
          side: border,
        ),
      ),
    );

    return ThemeData(
      useMaterial3: true,
      brightness: colorScheme.brightness,
      colorScheme: colorScheme,
      fontFamily: fontFamily,
      scaffoldBackgroundColor: colorScheme.surface,
      canvasColor: colorScheme.surface,
      dividerColor: colorScheme.borderSubtle,
      shadowColor: colorScheme.depthShadow,
      dividerTheme: DividerThemeData(color: colorScheme.borderSubtle),
      extensions: [?appBar],
      appBarTheme: AppBarTheme(
        backgroundColor: appBar?.background ?? colorScheme.surfaceContainer,
        foregroundColor: appBar?.foreground ?? colorScheme.onSurface,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: colorScheme.surfaceContainerHigh,
        surfaceTintColor: Colors.transparent,
        shadowColor: colorScheme.depthShadow,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.xl),
          side: border,
        ),
      ),
      popupMenuTheme: PopupMenuThemeData(
        color: colorScheme.surfaceContainerHigh,
        surfaceTintColor: Colors.transparent,
        shadowColor: colorScheme.depthShadow,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.md),
          side: border,
        ),
      ),
      menuTheme: MenuThemeData(style: menuStyle),
      dropdownMenuTheme: DropdownMenuThemeData(menuStyle: menuStyle),
      menuButtonTheme: MenuButtonThemeData(
        style: ButtonStyle(shape: WidgetStatePropertyAll(menuItemShape)),
      ),
      cardTheme: CardThemeData(
        color: colorScheme.surfaceContainerLow,
        surfaceTintColor: Colors.transparent,
        shadowColor: colorScheme.depthShadow,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.md),
          side: border,
        ),
      ),
      floatingActionButtonTheme: FloatingActionButtonThemeData(
        backgroundColor: colorScheme.primaryContainer,
        foregroundColor: colorScheme.onPrimaryContainer,
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.lg),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(shape: controlShape),
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          shape: controlShape,
          shadowColor: colorScheme.depthShadow,
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(shape: controlShape, side: border),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(shape: controlShape),
      ),
      segmentedButtonTheme: SegmentedButtonThemeData(
        style: SegmentedButton.styleFrom(shape: controlShape, side: border),
      ),
      chipTheme: ChipThemeData(shape: controlShape, side: border),
      tooltipTheme: TooltipThemeData(
        decoration: BoxDecoration(
          color: colorScheme.inverseSurface,
          borderRadius: AppRadius.circular(AppRadius.xs + 2),
        ),
      ),
      snackBarTheme: SnackBarThemeData(
        shape: RoundedRectangleBorder(
          borderRadius: AppRadius.circular(AppRadius.md),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        isDense: true,
        border: OutlineInputBorder(
          borderRadius: AppRadius.circular(AppRadius.sm),
        ),
        // Only colours the side of outlined fields; a field that asks for
        // no border keeps none.
        outlineBorder: WidgetStateBorderSide.resolveWith((states) {
          if (states.contains(WidgetState.disabled)) {
            return BorderSide(color: colorScheme.borderSubtle);
          }
          if (states.contains(WidgetState.error)) {
            return BorderSide(
              color: colorScheme.accentBorder(colorScheme.error, 0.8),
              width: states.contains(WidgetState.focused) ? 1.5 : 1,
            );
          }
          if (states.contains(WidgetState.focused)) {
            return BorderSide(
              color: colorScheme.accentBorder(colorScheme.primary, 0.8),
              width: 1.5,
            );
          }
          if (states.contains(WidgetState.hovered)) {
            return BorderSide(color: colorScheme.borderStrong);
          }
          return BorderSide(color: colorScheme.border);
        }),
      ),
      listTileTheme: const ListTileThemeData(dense: true),
    );
  }
}
