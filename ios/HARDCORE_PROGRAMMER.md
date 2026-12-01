# Hardcore programmer alignment (iOS platform)

Not “learn SwiftUI syntax.” **Become dangerous with native iOS app engineering.**

```
READ → RUN green → STUDY → WIPE → REIMPLEMENT → TEACH → 48h HARD MODE
```

```
          XP logic tests (12)
            │
00 mindset ──► 01 lifecycle ──► 02 SwiftUI state ──► 03 UIKit interop
   │
04 navigation ──► 05 URLSession+URLProtocol ──► 06 Keychain/Defaults
   │
07 actors ──► 08 BG refresh ──► 09 push routing ──► 10 a11y/L10n
   │
11 MVVM ◄──► 12 testing ──► 13 ATS/Keychain ──► 14 crash/perf ──► 15 App Store
```

## Capstones

`sandbox-kit` · `nav-router` · `net-client` · `push-router` · `mvvm-feed` · `ship-checklist`

## Host rule

Labs are pure Swift ViewModels / routers / validators with fakes.
URLSession is stubbed via `URLProtocol`. Keychain sits behind a protocol + fake.
`swift test` / `make test` never needs a device or Simulator.
