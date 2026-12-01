# 06 — Multiplatform Sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
expect/actual · commonMain · platformSourceSets
share pure logic · actual for platform APIs
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 06-01
./scripts/run-lab.sh 06-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

KMP shares pure Kotlin in `commonMain` and provides `expect` declarations fulfilled by `actual` on each platform. Keep expect surface tiny. This module sketches the pattern in a single JVM module so you learn the mental model without a full multiplatform Gradle matrix — graduate to real KMP in module 12 / capstones.

## Common Mistakes

- expect APIs that drag platform types into common.
- Duplicating business logic per platform.
- Giant actual blocks with divergent behavior.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What belongs in common vs actual?
2. Why keep expect minimal?
3. How do you test common logic?


## Diagram

```text
commonMain ──▶ expect
     │
  androidMain / iosMain / jvmMain → actual
```

## Labs

- `06-01` — expect/actual clock sketch
- `06-02` — Shared pure domain

```bash
./scripts/run-lab.sh 06-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
