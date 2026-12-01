# 10 — XP & Testing

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
assert harness · fixtures · fakes
```

## Do This

1. Open each `lab_*.pl`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the shell track root:

```bash
./scripts/run-lab.sh 10-01
./scripts/run-lab.sh 10-02
```

4. Wipe subroutine bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- the assert harness reports all tests passed.
- Requires `perl` and the assert harness on PATH.

## Explanation (hardcore depth)

Shell is testable. Deterministic clocks and temp fixtures are required.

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
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `10-01` — TDD\n- `10-02` — Fixtures

```bash
./scripts/run-lab.sh 10-01
```

## Standards

**PRIMARY:** [POSIX.1 Shell Command Language](https://pubs.opengroup.org/onlinepubs/9699919799/utilities/V3_chap02.html) + [Bash Reference Manual](https://www.gnu.org/software/bash/manual/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
