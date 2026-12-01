# 03 — Navigation Graph Sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
destinations · edges · deep link URI → route args
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 03-01
./scripts/run-lab.sh 03-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Navigation is a directed graph plus a stack. Deep links are URI patterns that
resolve to a destination and args. Sketch the graph as data so routing and deep-link
match are host-testable before Navigation Compose wiring.

## Common Mistakes

- Hardcoding navigation strings in Composables only.
- Deep links that ignore arg parsing failures.
- Allowing navigation to destinations with no edge.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. How do you reject an illegal navigate()?
2. What does a deep link return when the path fails?
3. Where do route args live after a match?

## Diagram

```text
  Navigator / Router
       │ push / pop / deep link
       ▼
  stack: [A, B, C]  ← top visible
```

## Labs

- `03-01` — Nav graph
- `03-02` — Deep link match

```bash
./scripts/run-lab.sh 03-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
