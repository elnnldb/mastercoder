/// Lab 07-03 — tiny golden target widget
///
/// **WHY:** Goldens catch unintended visual drift (padding, color). Keep the
/// target tiny and deterministic — no time/locale noise.
///
/// **WORKED EXAMPLE:** 120×40 blue Container, centered white Text(label).
///
/// **HARD MODE:** Blank build; match golden dimensions/colors blind.
import 'package:flutter/material.dart';

class GoldenBadge extends StatelessWidget {
  const GoldenBadge({super.key, required this.label});
  final String label;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 120,
      height: 40,
      color: Colors.blue,
      alignment: Alignment.center,
      child: Text(label, style: const TextStyle(color: Colors.white)),
    );
  }
}
