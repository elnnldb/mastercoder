# 17 — Security (expert floor)

Untrusted input is hostile. Caps and redaction are defaults, not polish.

## Mental model

```
parse → validate + bound
size/time caps → DoS resistance
redact → logs aren't a secret store
```

## Do This

1. Read the mental model; name one DoS and one secret-leak failure mode.
2. Study labs `17-01` … `17-03` top-to-bottom (WHY → example → code).
3. `./scripts/run-lab.sh 17-01` (then `17-02`, `17-03`) — green on the reference.
4. On paper: where does `maxEntries` throw relative to insert? When does `readCapped` reject?
5. **HARD MODE:** delete bodies; re-implement blind; 48h redo of redaction.

## What You Should See

- Bad lines → `FormatException`; over-cap entries → `StateError`.
- Oversize stream → `StateError`; slow future → `TimeoutException`.
- Logs show `token=***` while keeping non-secret fields readable.

## Explanation (hardcore depth)

Every parser needs **limits** — format rejection and cardinality caps stop amplification. Size caps stop memory bombs; time caps stop hung peers from pinning isolates. Secret redaction is a boundary concern: key-name allowlists for sensitive fields, applied before any log sink. Debug-level logging of passwords still ships to aggregators — treat redaction as mandatory, not “prod only.”

## Common Mistakes

- Parsing first, capping later (you already allocated).
- Catching `TimeoutException` and retrying forever without a budget (see 15-03).
- Redacting values by substring search in messages instead of structured keys.
- Logging password *hashes* as if they were safe forever (offline crack risk).

## Extra Credit / Hard Mode

- Nested maps: recurse redaction into `Map` values.
- Cap *wall time* of a CPU-ish parse loop, not only `Future.timeout`.
- Deny-by-default unknown keys for a security-sensitive config parse.

## Checkpoint (answer aloud)

1. What attack does `maxEntries` mitigate?
2. Is logging a password hash OK? Why or why not?
3. Why redact by key name rather than by “looks secret” value heuristics alone?


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `17-01` — Untrusted parse
- `17-02` — Size / time caps
- `17-03` — No log secrets

```bash
./scripts/run-lab.sh 17-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
