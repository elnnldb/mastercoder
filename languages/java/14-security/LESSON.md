# 14 — Security

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
untrusted input · injection · path traversal · secrets
validate at edges · least privilege · no log secrets
```

## Do This

1. Open each `src/lab_14_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 14-01
./scripts/run-lab.sh 14-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Treat all external data as hostile. Parameterize queries; never concatenate SQL. Normalize and jail paths under a root. Cap sizes to prevent DoS. Never log tokens/passwords. Prefer constant-time compares for secrets. Deserialization of untrusted bytes is a classic RCE vector — avoid Java native serialization for untrusted data.

## Common Mistakes

- String-built SQL / shell.
- Logging Authorization headers.
- ObjectInputStream on untrusted bytes.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. How do you prevent path traversal?
2. Why constant-time secret compare?
3. What is a safe default for untrusted deserialize?


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `14-01` — Path jail
- `14-02` — Redact secrets

```bash
./scripts/run-lab.sh 14-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
