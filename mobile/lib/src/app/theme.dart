/// Configuração visual compartilhada pela aplicação.
///
/// Pertence à camada app porque define a identidade visual usada pelos
/// módulos. As telas consomem o tema sem precisar repetir sua paleta.
///
/// Esta biblioteca apenas constrói configurações; não executa I/O.
library;

import 'package:flutter/material.dart';

/// Cores extraídas da opção Anel da identidade visual do CApp.
const cappPurple = Color(0xFF4D1E76);
const cappOrange = Color(0xFFE6580E);
const _cappFontFamily = 'Rethink Sans';

/// Usa superfícies claras neutras com a cor do CApp nas ações e no foco.
ThemeData createLightTheme() => _createTheme(Brightness.light);

/// Usa superfícies escuras neutras com contraste para texto e controles.
ThemeData createDarkTheme() => _createTheme(Brightness.dark);

ThemeData _createTheme(Brightness brightness) {
  final dark = brightness == Brightness.dark;
  final scheme =
      ColorScheme.fromSeed(
        seedColor: cappPurple,
        brightness: brightness,
      ).copyWith(
        primary: dark ? const Color(0xFFDFB9FF) : cappPurple,
        onPrimary: dark ? const Color(0xFF301148) : Colors.white,
        primaryContainer: dark
            ? const Color(0xFF3E2157)
            : const Color(0xFFF0E1FC),
        onPrimaryContainer: dark ? const Color(0xFFF3DFFF) : cappPurple,
        secondary: dark ? const Color(0xFFFFB693) : const Color(0xFFA63807),
        onSecondary: dark ? const Color(0xFF4C1800) : Colors.white,
        secondaryContainer: dark
            ? const Color(0xFF57260F)
            : const Color(0xFFFFE5D7),
        onSecondaryContainer: dark
            ? const Color(0xFFFFDDCC)
            : const Color(0xFF702400),
        surface: dark ? const Color(0xFF17121C) : const Color(0xFFFBF8FC),
        surfaceContainerLowest: dark ? const Color(0xFF130E19) : Colors.white,
        surfaceContainerLow: dark
            ? const Color(0xFF211827)
            : const Color(0xFFF7F0FA),
        surfaceContainer: dark
            ? const Color(0xFF281D30)
            : const Color(0xFFF1E8F5),
        surfaceContainerHigh: dark
            ? const Color(0xFF32243B)
            : const Color(0xFFECE0F2),
        surfaceContainerHighest: dark
            ? const Color(0xFF3C2E45)
            : const Color(0xFFE5D7EE),
        onSurface: dark ? const Color(0xFFF6EFF8) : const Color(0xFF22172A),
        onSurfaceVariant: dark
            ? const Color(0xFFD2C3DB)
            : const Color(0xFF62536E),
        outline: dark ? const Color(0xFF9A89A4) : const Color(0xFF796687),
        outlineVariant: dark
            ? const Color(0xFF4B3A56)
            : const Color(0xFFE5DAEB),
      );
  final shape = BorderRadius.circular(16);

  return ThemeData(
    useMaterial3: true,
    fontFamily: _cappFontFamily,
    colorScheme: scheme,
    scaffoldBackgroundColor: scheme.surface,
    appBarTheme: AppBarTheme(
      backgroundColor: scheme.surface,
      surfaceTintColor: Colors.transparent,
      scrolledUnderElevation: 0,
      titleTextStyle: TextStyle(
        fontFamily: _cappFontFamily,
        fontSize: 21,
        fontWeight: FontWeight.w700,
        color: scheme.onSurface,
      ),
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: scheme.surfaceContainerLowest,
      indicatorColor: scheme.primaryContainer,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => TextStyle(
          fontSize: 11,
          fontWeight: states.contains(WidgetState.selected)
              ? FontWeight.w700
              : FontWeight.w500,
          color: states.contains(WidgetState.selected)
              ? scheme.primary
              : scheme.onSurfaceVariant,
        ),
      ),
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(
          size: 22,
          color: states.contains(WidgetState.selected)
              ? scheme.onPrimaryContainer
              : scheme.onSurfaceVariant,
        ),
      ),
    ),
    cardTheme: CardThemeData(
      color: scheme.surfaceContainerLowest,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(22),
        side: BorderSide(color: scheme.outlineVariant),
      ),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: scheme.surfaceContainerLowest,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
      ),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: scheme.surfaceContainerLow,
      border: OutlineInputBorder(borderRadius: shape),
      enabledBorder: OutlineInputBorder(
        borderRadius: shape,
        borderSide: BorderSide(color: scheme.outlineVariant),
      ),
    ),
  );
}
