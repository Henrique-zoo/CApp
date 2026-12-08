/// Símbolo Anel usado na área autenticada do CApp.
library;

import 'dart:math' as math;

import 'package:flutter/material.dart';

import 'theme.dart';

class CappMark extends StatelessWidget {
  const CappMark({super.key, this.size = 30, this.ringColor});

  final double size;
  final Color? ringColor;

  @override
  Widget build(BuildContext context) => CustomPaint(
    size: Size.square(size),
    painter: _RingPainter(ringColor ?? Theme.of(context).colorScheme.primary),
  );
}

class _RingPainter extends CustomPainter {
  const _RingPainter(this.ringColor);

  final Color ringColor;

  @override
  void paint(Canvas canvas, Size size) {
    final unit = size.width;
    canvas.drawArc(
      Rect.fromCircle(
        center: Offset(unit * .43, unit * .5),
        radius: unit * .33,
      ),
      math.pi / 3,
      4 * math.pi / 3,
      false,
      Paint()
        ..color = ringColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = unit * .145
        ..strokeCap = StrokeCap.round,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        Rect.fromLTWH(unit * .71, unit * .385, unit * .23, unit * .23),
        Radius.circular(unit * .055),
      ),
      Paint()..color = cappOrange,
    );
  }

  @override
  bool shouldRepaint(covariant _RingPainter oldDelegate) =>
      ringColor != oldDelegate.ringColor;
}
