/// Configuração visual compartilhada pela aplicação.
///
/// Pertence à camada app porque define a identidade visual usada pelos
/// módulos. As telas consomem o tema sem precisar repetir sua paleta.
///
/// Esta biblioteca apenas constrói configurações; não executa I/O.
library;

import 'package:flutter/material.dart';

/// Usa superfícies claras neutras com a cor do CApp nas ações e no foco.
ThemeData createLightTheme() => _createTheme(Brightness.light);

/// Usa superfícies escuras neutras com contraste para texto e controles.
ThemeData createDarkTheme() => _createTheme(Brightness.dark);

ThemeData _createTheme(Brightness brightness) {
  final dark = brightness == Brightness.dark;
  final scheme =
      ColorScheme.fromSeed(
        seedColor: const Color(0xFF7550DA),
        brightness: brightness,
      ).copyWith(
        surface: dark ? const Color(0xFF121316) : const Color(0xFFFAFAFB),
        surfaceContainerLowest: dark ? const Color(0xFF0E0F11) : Colors.white,
        surfaceContainerLow: dark
            ? const Color(0xFF18191D)
            : const Color(0xFFF4F4F5),
        surfaceContainer: dark
            ? const Color(0xFF1D1E22)
            : const Color(0xFFEFEFF1),
        surfaceContainerHigh: dark
            ? const Color(0xFF24252A)
            : const Color(0xFFE8E8EB),
        surfaceContainerHighest: dark
            ? const Color(0xFF2A2B31)
            : const Color(0xFFE1E1E5),
        onSurface: dark ? const Color(0xFFF3F3F5) : const Color(0xFF1B1B1F),
        onSurfaceVariant: dark
            ? const Color(0xFFC2C2CB)
            : const Color(0xFF56565E),
        outline: dark ? const Color(0xFF85858E) : const Color(0xFF74747D),
        outlineVariant: dark
            ? const Color(0xFF3B3C43)
            : const Color(0xFFD8D8DE),
      );
  final shape = BorderRadius.circular(12);

  return ThemeData(
    useMaterial3: true,
    fontFamily: 'Inter',
    colorScheme: scheme,
    scaffoldBackgroundColor: scheme.surface,
    appBarTheme: AppBarTheme(
      backgroundColor: scheme.surface,
      surfaceTintColor: Colors.transparent,
      scrolledUnderElevation: 0,
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: scheme.surface,
      indicatorColor: scheme.surfaceContainerHigh,
      surfaceTintColor: Colors.transparent,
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
