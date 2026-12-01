# 13 — Security

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
untrusted input · path jail · secrets redaction
validate edges · least privilege
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 13-01
./scripts/run-lab.sh 13-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Jail paths. Cap sizes. Redact secrets from logs. Never concatenate SQL/shell. Treat multiplatform expect crypto carefully — use platform-vetted APIs in actuals.

## Common Mistakes

- Logging tokens.
- Path traversal via resolve.
- Deserializing untrusted bytes blindly.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Path jail steps?
2. What keys to redact?
3. Injection prevention?


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `13-01` — Path jail
- `13-02` — Redact secrets

```bash
./scripts/run-lab.sh 13-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
