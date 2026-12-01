# iOS Master — hardcore native iOS (Swift) track

Become an **expert production iOS engineer**: sandbox & entitlements, scene
lifecycle, SwiftUI state holders, UIKit coordinator sketches, navigation routers,
URLSession with URLProtocol mocks, Keychain/UserDefaults behind protocols,
actors & task cancellation, background refresh models, push payload routing,
accessibility & localization, MVVM (+ TCA sketch), logic/golden testing,
ATS/Keychain security awareness, crash breadcrumbs & perf percentiles,
and App Store / TestFlight delivery metadata.

**Learn-The-Hard-Way:** filled references → green → wipe → blind rebuild.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Apple HIG, App Store, ATS)

Language floor: sibling [`swift/`](../../languages/swift/). Cross-platform UI: [`flutter/`](../flutter/).

## Requirements

- macOS with Swift 5.9+ toolchain (`swift --version`)
- **No device / Simulator / Xcode UI** required for `make test` / `swift test`

```bash
cd ios
swift --version
./scripts/run-lab.sh 00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [iOS Mindset](./00-ios-mindset/) | sandbox paths, entitlements |
| 01 | [App Lifecycle](./01-app-lifecycle/) | scene phase SM, BG budget |
| 02 | [SwiftUI State](./02-swiftui-state/) | observable store, reducer |
| 03 | [UIKit Interop Sketch](./03-uikit-interop-sketch/) | coordinator, responder chain |
| 04 | [Navigation Coordination](./04-navigation-coordination/) | router stack, deep links |
| 05 | [Networking URLSession](./05-networking-urlsession/) | URLProtocol mock, retry/status |
| 06 | [Persistence Keychain/Defaults](./06-persistence-keychain-defaults/) | prefs store, Keychain fake |
| 07 | [Concurrency Actors](./07-concurrency-actors/) | actor mailbox, task cancel |
| 08 | [Background Refresh Sketch](./08-background-refresh-sketch/) | BG schedule, eligibility |
| 09 | [Push Payload Routing](./09-push-payload-routing/) | APS parse, destination route |
| 10 | [Accessibility & L10n](./10-accessibility-localization/) | a11y labels, catalog |
| 11 | [Architecture MVVM](./11-architecture-mvvm/) | ViewModel + TCA reducer sketch |
| 12 | [Testing Logic](./12-testing-logic/) | snapshot digest, golden strings |
| 13 | [Security ATS/Keychain](./13-security-ats-keychain/) | ATS policy, jailbreak risk signals |
| 14 | [Production Crash/Perf](./14-production-crash-perf/) | breadcrumbs, p50/p95 |
| 15 | [App Store Delivery](./15-appstore-delivery/) | version compare, privacy/TF |
| 16 | [Crash symbolicate façade](./16-crash-symbolicate-facade/) | dSYM-like address→symbol |

## Capstones

See [projects/](./projects/).
