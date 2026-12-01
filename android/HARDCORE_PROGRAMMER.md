# Hardcore programmer alignment (Android)

Not “learn Compose syntax.” **Become dangerous with native Android app engineering.**

```
READ → RUN green → STUDY → WIPE → REIMPLEMENT → TEACH → 48h HARD MODE
```

```
          XP fakes (12)
            │
00 mindset ──► 01 lifecycle SM ──► 02 Compose holders ──► 03 nav graph
   │
04 ViewModel+UseCase ──► 05 Flow ──► 06 fake HTTP ──► 07 persistence repo
   │
08 background ──► 09 notifications ──► 10 permissions/privacy
   │
11 Clean+MVI ◄──► 12 testing ──► 13 keystore ──► 14 ANR/crash ──► 15 Play
```

## Capstones

`process-kit` · `nav-graph` · `clean-transfer` · `work-scheduler` · `fcm-router` · `play-rollout`

## Host rule

Labs are pure Kotlin ViewModel / UseCase / Repository with fakes.
Lifecycle is a state machine. `make test` never needs the Android SDK.
