# 08 — Architecture & SOLID

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
SRP · DIP ports · strategy OCP · ISP
pure domain · adapters at edges
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 08-01
./scripts/run-lab.sh 08-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Same SOLID truths as JVM-wide: ports in domain, adapters outside. Kotlin's interfaces + default args make ISP and factories pleasant. Keep suspending IO behind ports so domain stays testable with fakes.

## Common Mistakes

- God ViewModel/Service.
- Concrete HTTP client in domain.
- Fat interfaces.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Port vs adapter?
2. How does Strategy enable OCP?
3. Why fake ports beat mocks?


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

- `08-01` — DIP transfer
- `08-02` — OCP discount

```bash
./scripts/run-lab.sh 08-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
