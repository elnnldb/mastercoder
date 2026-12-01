# 10 — Design Patterns

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
Factory · Strategy · Observer · Decorator · Command
patterns = named solutions after second real use (YAGNI)
```

## Do This

1. Open each `src/lab_10_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 10-01
./scripts/run-lab.sh 10-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Patterns are vocabulary, not a checklist. Factory isolates construction. Strategy swaps algorithms. Observer decouples event producers. Decorator stacks behavior (see composition lab). Command packages actions for undo/queue. Introduce a pattern when duplication or change pain appears — not because a blog listed twenty.

## Common Mistakes

- Abstract factory for a single implementation.
- Observer without unsubscribe → leaks.
- God singleton for everything.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Strategy vs Decorator?
2. When is Observer the wrong tool?
3. What does Command enable beyond 'do thing'?


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `10-01` — Factory + strategy parse
- `10-02` — Observer event bus

```bash
./scripts/run-lab.sh 10-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
