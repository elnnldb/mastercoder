/// Lab 14-02 — adaptive button chooser
///
/// **WHY:** Shipping Material buttons on iOS feels alien; Cupertino everywhere
/// breaks Android brand. Choose kit from platform with an escape hatch.
///
/// **WORKED EXAMPLE:** iOS/macOS → CupertinoButton; Android → ElevatedButton;
/// forceMaterial overrides to Material.
///
/// **HARD MODE:** Blank chooseKit/build; match finders blind.
import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';

enum UiKit { material, cupertino }

UiKit chooseKit({required TargetPlatform platform, required bool forceMaterial}) {
  if (forceMaterial) return UiKit.material;
  switch (platform) {
    case TargetPlatform.iOS:
    case TargetPlatform.macOS:
      return UiKit.cupertino;
    default:
      return UiKit.material;
  }
}

/// Renders ElevatedButton when material, CupertinoButton when cupertino.
class AdaptiveActionButton extends StatelessWidget {
  const AdaptiveActionButton({
    super.key,
    required this.platform,
    required this.forceMaterial,
    required this.label,
    required this.onPressed,
  });

  final TargetPlatform platform;
  final bool forceMaterial;
  final String label;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    switch (chooseKit(platform: platform, forceMaterial: forceMaterial)) {
      case UiKit.cupertino:
        return CupertinoButton(onPressed: onPressed, child: Text(label));
      case UiKit.material:
        return ElevatedButton(onPressed: onPressed, child: Text(label));
    }
  }
}
