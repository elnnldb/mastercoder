# Start here

Goal: **hardcore mastery** of native iOS app engineering in Swift —
sandbox through App Store delivery — host-testable on macOS via SPM.

**Learn-The-Hard-Way:** study filled labs → run green → wipe → rebuild blind.

Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Protocol

1. Read `LESSON.md`
2. `./scripts/run-lab.sh XX-YY` — expect green
3. Study WHY / WORKED EXAMPLE / comments
4. Wipe bodies; reimplement blind
5. Teach aloud; mark `progress/TRACK.md`
6. 48h HARD MODE

## Session 1

```bash
cd ios
./scripts/run-lab.sh 00-01
make test
# or: swift test
```

## Path

```
00–01   sandbox / entitlements / scene lifecycle / BG budget
02–03   SwiftUI stores / UIKit coordinator + responder sketches
04–06   router + deep links / URLProtocol mocks / Keychain+defaults
07–10   actors / BG refresh / push routing / a11y + L10n
11–12   MVVM (+ TCA sketch) / snapshot + golden logic tests
13–15   ATS + Keychain awareness / crash+perf / App Store delivery
projects/  proof
```

## Next action

Open `Sources/MasterCoderIOS/Lab0001Sandbox.swift` (study copy also under
`00-ios-mindset/`), run green, wipe, rebuild blind.

**No device / Xcode UI preview required for `make test`.** Framework types stay
behind ports and fakes. UIKit/SwiftUI wiring notes are comments only.
