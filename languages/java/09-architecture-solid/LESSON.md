# 09 — Architecture & SOLID

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
SRP · OCP · LSP · ISP · DIP
ports at edges · pure domain core
```

## Do This

1. Open each `src/lab_09_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 09-01
./scripts/run-lab.sh 09-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

SOLID is about change control. SRP: one reason to change. DIP: depend on ports (interfaces), not adapters. Keep domain pure — IO at the edges. ISP: do not force clients to depend on methods they unused. Prefer small interfaces and strategy injection over god services.

## Common Mistakes

- God service that talks SQL + HTTP + email.
- Concrete repository types leaking into domain.
- Fat interfaces with unused methods.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is a port vs an adapter?
2. Give an OCP example with Strategy.
3. How does ISP reduce mock pain?


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `09-01` — DIP ports
- `09-02` — OCP pricing strategy

```bash
./scripts/run-lab.sh 09-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
