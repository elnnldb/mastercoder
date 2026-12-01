# Flutter — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| Track-wide language | [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf); [Effective Dart](https://dart.dev/effective-dart) | Flutter apps are Dart |
| 00–02 Widgets / state | [Flutter API docs](https://api.flutter.dev/); [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo) | Framework conventions |
| 01 Layout | Flutter rendering / constraints model (official docs) | Box constraints are framework law |
| 03 Navigation | Navigator 1.0 / 2.0 docs; go_router as popular package (not core RFC) | |
| 07 Testing | [flutter_test](https://api.flutter.dev/flutter/flutter_test/flutter_test-library.html) | Widget / golden tests |
| 13 Platform channels | [Platform channels](https://docs.flutter.dev/platform-integration/platform-channels); FFI docs | Host ↔ Dart boundary |
| 14 Adaptive | [Material Design](https://m3.material.io/); [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/) | Platform UI norms |
| 16 Build toolchain | [Flutter tools](https://docs.flutter.dev/reference/flutter-cli); Android / iOS build docs | |
| 17 Security | OWASP Mobile; secure storage plugins guidance; certificate pinning caveats | |
| 18 Plugin delivery | [Developing packages & plugins](https://docs.flutter.dev/packages-and-plugins/developing-packages); pub.dev | Federated plugins |
| 19 Platform deep | Platform-specific embedding docs (Android / iOS / web / desktop) | |
| Accessibility | [WCAG 2.2](https://www.w3.org/TR/WCAG22/); Flutter accessibility docs | Semantics tree |

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
