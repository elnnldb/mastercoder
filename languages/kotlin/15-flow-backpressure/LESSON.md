# 15 — Flow / Channel Backpressure

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
Channel capacity · buffer · suspend on full
cancel producer when consumer cancels
```

## Do This

1. Open each `src/Lab15_*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 15-01
./scripts/run-lab.sh 15-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` + kotlinx-coroutines (Makefile fetches jar).

## Explanation (hardcore depth)

Unbounded queues hide overload until OOM. Bounded channels make producers suspend (backpressure). When a consumer cancels, producers must stop — cancel propagation prevents leaked work.

## Common Mistakes

- Unlimited buffer under spike traffic.
- Producer that ignores CancellationException.
- Confusing conflate with buffer (drop vs retain).

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What happens on send when capacity is full?
2. How does cancel reach the producer?
3. Rendezvous vs buffered channel?


## Diagram

```text
producer Flow ──▶ buffer/conflate ──▶ collector
  Channel: rendezvous / buffered / unlimited
  slow consumer → apply strategy
```

## Labs

- `15-01` — Channel capacity / buffer
- `15-02` — Cancel propagation

```bash
./scripts/run-lab.sh 15-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
