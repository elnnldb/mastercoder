# Android Master — hardcore native Android (Kotlin) track

Become an **expert production Android engineer**: process importance, lifecycle state
machines, Compose state holders, navigation graphs, ViewModel+UseCase, coroutines/Flow,
fake HTTP clients, persistence repositories, background work, notification payloads,
permissions/privacy, Clean+MVI, testing fakes, keystore sketches, ANR/crash fingerprints,
and Play staged delivery.

**Learn-The-Hard-Way:** filled references → green → wipe → blind rebuild.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Android CDD, Play, Jetpack)

Language floor: sibling [`kotlin/`](../../languages/kotlin/). Cross-platform UI: [`flutter/`](../flutter/).

## Requirements

- JDK 17+ and `kotlinc` / `kotlin` on PATH (Homebrew: `brew install kotlin`).
- Coroutines/Flow labs need `kotlinx-coroutines-core` on the classpath.
  The Makefile downloads it into `lib/` on first run.
- **No Android SDK / Android Studio / emulator** required for `make test`.

```bash
cd android
kotlinc -version
./scripts/run-lab.sh 00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Android Mindset](./00-android-mindset/) | process importance, task affinity |
| 01 | [Lifecycle State Machine](./01-lifecycle-state-machine/) | Activity/Fragment as SM |
| 02 | [Compose State Holders](./02-compose-state-holders/) | holders, derived state |
| 03 | [Navigation Graph Sketch](./03-navigation-graph-sketch/) | graph + deep links |
| 04 | [ViewModel + UseCase](./04-viewmodel-usecase/) | VM → UC → fake repo |
| 05 | [Coroutines Flow](./05-coroutines-flow/) | Flow reduce, SharedFlow events |
| 06 | [Networking Fake Client](./06-networking-fake-client/) | HttpClient port + errors |
| 07 | [Persistence Repo](./07-persistence-repo/) | in-memory repo + DAO query |
| 08 | [Background Work Sketch](./08-background-work-sketch/) | unique work, backoff |
| 09 | [Notifications Payload](./09-notifications-payload/) | FCM parse, channel route |
| 10 | [Permissions & Privacy](./10-permissions-privacy/) | gate + purpose strings |
| 11 | [Architecture Clean MVI](./11-architecture-clean-mvi/) | layers + pure reducer |
| 12 | [Testing Fakes](./12-testing-fakes/) | fake clock, spy logger |
| 13 | [Security Keystore Sketch](./13-security-keystore-sketch/) | integrity + seal/unseal |
| 14 | [Production ANR / Crash](./14-production-anr-crash/) | main budget, fingerprint |
| 15 | [Play Delivery](./15-play-delivery/) | versionCode, staged halt |
| 16 | [Crash symbolicate façade](./16-crash-symbolicate-facade/) | R8 map parse + retrace |

## Capstones

See [projects/](./projects/).
