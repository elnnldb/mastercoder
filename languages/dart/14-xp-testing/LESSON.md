# 14 — XP & Testing (expert floor)

XP: red → green → refactor. Tests are the license to change.

## Mental model

```
TDD kata → discipline reps
refactor under tests → behavior lock
YAGNI → delete speculative code
```

## Do This

1. Read `14-01` / `14-02` lab headers; skim `lab_14_03_yagni.md` answers.
2. Run `./scripts/run-lab.sh 14-01` then `14-02`, `14-03`.
3. Practice: blank `fizzBuzz`, re-TDD one assertion at a time.
4. HARD MODE: wipe Dart bodies; rewrite YAGNI answers from memory in 48h.

## What You Should See

```
All tests passed!
```

FizzBuzz rules + range; `messyTotal` sums / throws; markdown `## Answers` > 40 chars.

## Explanation (hardcore depth)

**TDD kata (14-01):** One failing test at a time when learning. Order `% 15`
before `% 3`/`% 5` or FizzBuzz never wins. The point is the loop, not the puzzle.

**Refactor under tests (14-02):** Keep the signature; clean the body. If a test
fails after a refactor, **revert first** — then decide if the test was wrong
(rare for characterization tests). Green bars are the license to restructure.

**YAGNI (14-03):** Written answers beat cargo-cult patterns. Second real use is
the extract signal. Delete tests that only mirror implementation; keep tests that
lock behavior callers care about.

## Common Mistakes

- Writing all FizzBuzz cases before any green (batching kills the discipline).
- Changing tests to make a "cleaner" API pass — that is not a safe refactor.
- Adding Observer/Strategy/DI containers for a single call site.
- Leaving `TODO` in `## Answers` and calling the written lab done.

## Extra Credit / Hard Mode

- Characterization-test a messy function you own at work before touching it.
- Delete one abstraction in a personal project; prove tests still pass.
- 48h: blind FizzBuzz + messyTotal + fresh YAGNI answers.

## Checkpoint (answer aloud)

1. What do you do when refactor breaks a test — revert or fix test?
2. Name a pattern you almost added too early.
3. What is the *second* real use signal for extracting a seam?


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `14-01` — TDD kata
- `14-02` — Refactor under tests
- `14-03` — YAGNI written

```bash
./scripts/run-lab.sh 14-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
