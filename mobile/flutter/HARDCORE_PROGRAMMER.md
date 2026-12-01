# Hardcore programmer alignment

**Become dangerous with Flutter in production** — widget pipeline, constraints, state,
adaptive web/desktop/mobile shipping, platform channels, failure modes, toolchain,
security, and plugin delivery. Dart language mastery lives in `../../languages/dart`.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md) — study filled example → HARD MODE wipe → re-solve until green blind.

## Map

```
00–01 tree/layout ──► 02 state ──► 09 architecture ──► 10 SOLID ──► 11 patterns
          │                │                              │
          └──── 05 keys ───┘                    XP (12) ──┘
                    │
          03 nav ──► 04 async UI ──► 06 perf ──► 07 tests ──► 08 expert UI
                    │
     13 channels/FFI ──► 14 adaptive (web/desktop/mobile)
                    │
               15 production (+ leaks)
                    │
     16 toolchain ◄──┼──────► 17 security
                    │
               18 plugin publish
                    │
               19 platform deep (renderers / windowing / lifecycle)
```

| Concern | Modules |
|---------|---------|
| Widget / Element / RenderObject | 00, 01, 05 |
| State & rebuild | 02, 06, 09 |
| Navigation / deep links | 03, 14, 17 |
| Async UI & cancellation | 04, 15 |
| Testing / XP | 07, 12 |
| SOLID / patterns / clean | 10–11 |
| Channels / FFI | 13, 18 |
| Adaptive multiplatform | 14, 16, 19 |
| Production failures | 15 |
| Security | 17 |
| Plugin delivery | 18 |

## Production ↔ labs

| Use case | Lab skill |
|----------|-----------|
| Route pops while fetch in flight | 15-01, 04-03, 03-01 |
| Offline queue with partial sync fail | 15-02, 11-01 |
| Flaky vendor API / MethodChannel | 15-03, 13-01 |
| Scroll jank / over-rebuild | 06-01, 06-03 |
| Federated plugin break across platforms | 18-01, 18-02, 13 |
| Wrong web renderer for target | 19-01, 16-02 |
| Desktop menus / shortcuts missing | 14-03, 19-02 |
| Mobile background kill mid-upload | 19-03, 15-01 |
| Deep link open → XSS / open redirect | 17-02, 17-03 |
| Accidental pub breaking change | 18-03 |

## LTHW protocol (every lab)

1. Read `LESSON.md` + lab **WHY / WORKED EXAMPLE**
2. Run reference → green
3. Trace the Flutter rule (`mounted`, keys, constraints, dispose, …)
4. **HARD MODE:** wipe bodies → re-implement blind (48h later for retention)
5. Teach aloud; mark `progress/TRACK.md`

## Tooling notes

- `./scripts/run-lab.sh XX-YY` requires exact id (`00-01`, not `1`)
- Detects Flutter vs Dart from module `pubspec.yaml`
- Written katas include `## Answers` — study, then rewrite blind
- Capstone briefs list module dependencies and acceptance checklists
- Do **not** skip 14/16/19 if you only ship mobile — web/desktop are first-class here
