/// Lab 18-01 — federated plugin layout
///
/// **WHY:** Monolithic plugins break when one platform lags. Federated layout
/// splits app-facing + platform_interface + per-platform impls.
///
/// **WORKED EXAMPLE:** battery → app, platform_interface, android, ios, web.
///
/// **HARD MODE:** Blank federatedPackages; recite package names blind.
List<String> federatedPackages(String name) => [
      name,
      '${name}_platform_interface',
      '${name}_android',
      '${name}_ios',
      '${name}_web',
    ];
