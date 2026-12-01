# 05 — Networking URLSession

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
URLProtocol mock · status map · retries
```

## Do This

1. Open each lab. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the track root:

```bash
./scripts/run-lab.sh 05-01
./scripts/run-lab.sh 05-02
```

4. Wipe function bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- Host tests pass without a device or IDE UI preview.
- Platform APIs are sketched behind protocols/interfaces with fakes.

## Explanation (hardcore depth)

URLProtocol is the Foundation test seam for URLSession. Inject stubs, never hit
the wire. Map status codes; retry only 429/5xx with a capped attempt budget.

## Common Mistakes

- Real network in unit tests.
- Retrying 4xx forever.
- Swallowing transport errors as empty UI.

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
  state change
       │
       ▼
  rebuild / diff widget|view tree
       │
       ▼
  render / commit
```

## Labs

- `05-01` — URLProtocol mock client
- `05-02` — Retry / status mapping

```bash
./scripts/run-lab.sh 05-01
```

## Standards

**PRIMARY:** [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/) + [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
