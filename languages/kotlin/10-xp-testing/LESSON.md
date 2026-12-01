# 10 — XP & Testing

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
red-green-refactor · fakes · YAGNI
tests lock behavior
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 10-01
./scripts/run-lab.sh 10-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

TDD drives design. Prefer fakes implementing ports. Characterization tests lock legacy behavior. Avoid over-mocking. Delete speculative features.

## Common Mistakes

- Mocks for pure functions.
- Skipping red.
- Tests coupled to private structure.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Fake vs mock?
2. YAGNI?
3. Characterization when?


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `10-01` — TDD FizzBuzz
- `10-02` — Fake mailer

```bash
./scripts/run-lab.sh 10-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
