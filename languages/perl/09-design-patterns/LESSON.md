# 09 — Design Patterns

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
factory · middleware chain
```

## Do This

1. Open each `lab_*.pl`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the perl track root:

```bash
./scripts/run-lab.sh 09-01
./scripts/run-lab.sh 09-02
```

4. Wipe subroutine bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- `prove` reports all tests passed.
- Requires `perl` and `prove` on PATH.

## Explanation (hardcore depth)

Factories isolate selection. Middleware composes cross-cuts without decorator explosion.

## Common Mistakes

- Ignoring context (list vs scalar).
- Two-arg open / unchecked syscalls.
- Swallowing `$@` without localizing.

## Extra Credit / Hard Mode

1. Delete every sub body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is the production failure mode this module prevents?
2. What invariant must hold after your wipe/rebuild?
3. How would you teach this in five minutes?


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `09-01` — Factory parsers\n- `09-02` — Middleware

```bash
./scripts/run-lab.sh 09-01
```

## Standards

**PRIMARY:** [perlpolicy](https://perldoc.perl.org/perlpolicy) + core [perldoc](https://perldoc.perl.org/) language pages.
Track catalog: [REFERENCES.md](../REFERENCES.md).
