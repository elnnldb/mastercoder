# 11 — XP & Testing

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
red → green → refactor · fakes over mocks · characterization
YAGNI · tests lock behavior, not implementation
```

## Do This

1. Open each `src/lab_11_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 11-01
./scripts/run-lab.sh 11-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

XP testing is a design tool. Write the failing assertion first. Prefer fakes (in-memory ports) over brittle interaction mocks. Characterization tests lock legacy behavior before refactor. Delete speculative features (YAGNI). Tests should survive refactors that preserve behavior — avoid asserting private call order.

## Common Mistakes

- Mocking everything including value objects.
- Tests that mirror implementation line-by-line.
- Skipping red phase.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is a fake vs a mock?
2. When characterization tests?
3. State YAGNI in one line.


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `11-01` — TDD kata (complete)
- `11-02` — Fake port testing

```bash
./scripts/run-lab.sh 11-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
