# Flutter Master — hardcore Flutter programmer track

Expert **production** programmer path for Flutter across **web, desktop, and mobile**:
widget/element/render pipeline, layout constraints, state architecture, adaptive UI,
platform channels/FFI, production failure modes, toolchain, security, and plugin delivery.

**Learn the hard way:** labs ship as **complete worked examples**. Study → run green →
wipe → re-implement blind. See [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md).

Prerequisite: [`../../languages/dart`](../../languages/dart/) — Dart fluency is assumed. This track is
**Flutter framework + multi-platform shipping**, not language drills.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Protocol: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Flutter style guide, Dart spec)

```bash
cd mobile/flutter
# Optional monorepo helper (each module is also a standalone package):
# dart pub global activate melos && melos bootstrap
./scripts/run-lab.sh 00-01    # exact XX-YY id required — reference should be GREEN
make check                    # analyze when Flutter SDK present
make test                     # all labs
make progress
```

## LTHW lab shape

Every `lib/lab_*.dart` includes:

1. **WHY** — production stakes
2. **WORKED EXAMPLE** — concrete UI/behavior the tests expect
3. **HARD MODE** — wipe & re-solve blind in 48h
4. **Complete implementation** — no `UnimplementedError`
5. Inline comments for non-obvious Flutter rules (`mounted`, `const`, keys, `dispose`)

Every module `LESSON.md` uses: Do This → What You Should See → Explanation →
Common Mistakes → Extra Credit / Hard Mode → Checkpoint.

## Curriculum

### A — Flutter floor (widget → expert UI)

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Widget tree & elements](./00-widget-tree/) | Widget vs Element vs RenderObject; const; BuildContext |
| 01 | [Layout & constraints](./01-layout-constraints/) | Constraints pass-down; Flex; custom layout sketch |
| 02 | [State fundamentals](./02-state-fundamentals/) | setState; InheritedWidget; ValueNotifier |
| 03 | [Navigation & routing](./03-navigation/) | Navigator; Router; deep links |
| 04 | [Async UI](./04-async-ui/) | FutureBuilder/StreamBuilder pitfalls; cancel on dispose |
| 05 | [Keys & lifecycle](./05-keys-lifecycle/) | Key types; GlobalKey; dispose |
| 06 | [Performance](./06-performance/) | Rebuild scope; RepaintBoundary; list virtualization |
| 07 | [Testing](./07-testing/) | Widget tests; async UI; golden sketch |
| 08 | [Expert patterns](./08-expert-patterns/) | Composition; InheritedNotifier; Overlay |

### B — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 09 | [State architecture](./09-state-architecture/) | Controllers; selective rebuild; machine-ish state |
| 10 | [SOLID & clean arch](./10-solid-clean/) | Ports/adapters; feature modules; DI |
| 11 | [Design patterns](./11-design-patterns/) | Repository; platform adapter; command undo |
| 12 | [XP & engineering](./12-xp-engineering/) | TDD widget; refactor; YAGNI |

### C — Platform & production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 13 | [Platform channels & FFI](./13-platform-channels/) | MethodChannel; EventChannel; Dart FFI sketch |
| 14 | [Adaptive multiplatform](./14-adaptive-multiplatform/) | Breakpoints; Material/Cupertino; desktop shortcuts |
| 15 | [Production issues](./15-production-issues/) | Stale async; offline; retry budget; leak hunters |
| 16 | [Build & toolchain](./16-build-toolchain/) | Flavors; web/desktop/mobile targets; tree-shake |
| 17 | [Security](./17-security/) | Secure storage; deep-link validation; WebView hygiene |
| 18 | [Plugin & package delivery](./18-plugin-delivery/) | Federated plugins; platform interface; pub.dev |
| 19 | [Platform deep](./19-platform-deep/) | Web renderers; desktop windowing; mobile lifecycle |

## Capstones

See [projects/README.md](./projects/README.md) — briefs include dependency tables and acceptance checklists.

## Package layout

Each module is its own package (`publish_to: none`). Melos is optional — you can `cd 00-widget-tree && flutter pub get` per module.

```
XX-name/
  pubspec.yaml
  LESSON.md
  lib/lab_XX_YY_slug.dart   # filled LTHW reference
  test/lab_XX_YY_slug_test.dart
```

### Flutter vs Dart packages

| Kind | Modules | Run with |
|------|---------|----------|
| **Flutter packages** (`flutter:` + `flutter_test`) | **00–08**, **14**, **15** | `flutter test` — real widgets + `testWidgets` / `pumpWidget` |
| **Dart packages** (`package:test`) | 09–13, 16–19 | `dart test` — architecture / channels / toolchain / security logic |

## Rules

- Why > trivia. Profile before memoizing rebuild folklore.
- Constraints go **down**; sizes go **up**. Fight the framework and you lose.
- Effects (I/O, channels, timers) live at edges; dispose what you own.
- Expected fail → typed Result/domain error; bugs → assert/throw; logs structured + redacted.
- Ship **web + desktop + mobile** deliberately — one codebase is not one UX.
- Plugins: federated layout + platform interface + semver are product.
- **Do not weaken tests.** Earn green twice: reference + your blind rebuild.
