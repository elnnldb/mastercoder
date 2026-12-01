# 13 — Security ATS/Keychain

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
ATS policy · Keychain awareness · jailbreak risk signals
```

## Do This

1. Open each lab. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the track root:

```bash
./scripts/run-lab.sh 13-01
./scripts/run-lab.sh 13-02
```

4. Wipe function bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- Host tests pass without a device or IDE UI preview.
- Platform APIs are sketched behind protocols/interfaces with fakes.

## Explanation (hardcore depth)

ATS denies cleartext unless exceptions are deliberate. Jailbreak heuristics are
risk signals — never your only security boundary. Keychain stays protocolized.

## Common Mistakes

- Blanket NSAllowsArbitraryLoads without review.
- Treating jailbreak detection as DRM.
- Logging Keychain secrets.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is host-testable vs device-only here?
2. Where would a real app inject the fake vs production adapter?
3. What fails in production if this module is wrong?

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `13-01` — ATS policy evaluator
- `13-02` — Jailbreak signal awareness

```bash
./scripts/run-lab.sh 13-01
```

## Standards

**PRIMARY:** [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/) + [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
