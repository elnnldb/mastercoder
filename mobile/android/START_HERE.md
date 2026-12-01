# Start here

Goal: **hardcore mastery** of native Android app engineering in Kotlin —
process model through Play delivery — host-testable on macOS without Android Studio.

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
cd android
./scripts/run-lab.sh 00-01
make test
```

## Path

```
00–01   process / lifecycle as state machines
02–03   Compose holders / navigation graph
04–07   ViewModel+UseCase / Flow / fake HTTP / repo
08–10   background work / push payload / privacy
11–12   Clean+MVI / testing fakes
13–15   keystore sketch / ANR+crash / Play delivery
projects/  proof
```

## Next action

Open `00-android-mindset/src/Lab00_01_ProcessImportance.kt`, run green, wipe, rebuild blind.

**No device / Android SDK required for `make test`.** Framework types stay behind ports and fakes.
