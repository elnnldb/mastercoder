# 11 — Production Issues

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
retry budget · partial settle
```

## Do This

1. Open each `lab_*.pl`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the perl track root:

```bash
./scripts/run-lab.sh 11-01
./scripts/run-lab.sh 11-02
```

4. Wipe subroutine bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- `prove` reports all tests passed.
- Requires `perl` and `prove` on PATH.

## Explanation (hardcore depth)

Retries need caps. Batches must settle partial success and report failures.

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
Symptom → measure → hypothesize → fix → verify
  ┌─────────┐   ┌──────┐   ┌───────┐
  │ latency │   │ CPU  │   │ leaks │
  │ errors  │──▶│ heap │──▶│ races │
  └─────────┘   └──────┘   └───────┘
  Reproduce locally · add guardrails · ship
```

## Labs

- `11-01` — Retry backoff\n- `11-02` — Partial settle

```bash
./scripts/run-lab.sh 11-01
```

## Standards

**PRIMARY:** [perlpolicy](https://perldoc.perl.org/perlpolicy) + core [perldoc](https://perldoc.perl.org/) language pages.
Track catalog: [REFERENCES.md](../REFERENCES.md).
