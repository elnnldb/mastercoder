# 05 — DSL & Inline

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
inline · reified · lambda with receiver
@type-safe builders · noinline/crossinline
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 05-01
./scripts/run-lab.sh 05-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Inline functions eliminate lambda allocations and enable `reified` type params. Lambdas with receivers power type-safe builders (`Html { body { ... } }`). `crossinline` forbids non-local returns into inlined lambdas passed to other APIs. DSLs should constrain scope (e.g. `@DslMarker`) to prevent leaking receivers.

## Common Mistakes

- Huge inline functions bloating bytecode.
- Public DSL without DslMarker → scope leaks.
- reified on non-inline.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What does reified buy you?
2. Lambda with receiver vs plain lambda?
3. Why DslMarker?


## Diagram

```text
receiver lambda: build {
  child { ... }   // this = builder
}
inline · noinline · crossinline · reified
```

## Labs

- `05-01` — Inline reified filterIs
- `05-02` — Type-safe builder sketch

```bash
./scripts/run-lab.sh 05-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
