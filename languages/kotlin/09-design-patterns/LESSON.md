# 09 — Design Patterns

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
Factory · Observer · Decorator · Command
YAGNI — name the pain first
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 09-01
./scripts/run-lab.sh 09-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Patterns are shared vocabulary. Use factories for construction seams, observers for decoupled events (with unsubscribe), decorators for layered behavior. Introduce when change pain appears — not as decoration.

## Common Mistakes

- Singleton everything.
- Observer without unsubscribe.
- Abstract factory for one impl.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Decorator vs inheritance?
2. When Command?
3. Observer leak mode?


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `09-01` — Factory parsers
- `09-02` — Observer bus

```bash
./scripts/run-lab.sh 09-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
