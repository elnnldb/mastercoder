# 01 — OOP Deep

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
class · interface · sealed · record · composition > inheritance
LSP: subtype usable wherever base is expected
```

## Do This

1. Open each `src/lab_01_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 01-01
./scripts/run-lab.sh 01-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Modern Java favors **composition**, **sealed hierarchies**, and **records** over deep inheritance. Interfaces define capabilities; default methods are extension points, not god APIs. Sealed types + pattern switches give exhaustiveness. Records are transparent carriers — do not stuff mutable state or business workflows into them. Liskov: if code needs to `instanceof` check every subtype, your abstraction leaked.

## Common Mistakes

- Deep inheritance for reuse instead of composition.
- Mutable records / leaking setters on value types.
- Open hierarchies that force instanceof ladders.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. When is a record the wrong tool?
2. What does `sealed` buy you at switch sites?
3. How does LSP fail with a Square extends Rectangle?


## Diagram

```text
class / interface / record / enum
  inheritance · default methods · sealed
  equals/hashCode/toString contracts
```

## Labs

- `01-01` — Sealed types + switch
- `01-02` — Composition over inheritance

```bash
./scripts/run-lab.sh 01-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
