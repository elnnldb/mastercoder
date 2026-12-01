# 06 — Persistence Keychain/Defaults

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
prefs store · Keychain protocol · fake vault
```

## Do This

1. Open each lab. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the track root:

```bash
./scripts/run-lab.sh 06-01
./scripts/run-lab.sh 06-02
```

4. Wipe function bodies (keep signatures + tests). Reimplement blind until green.

## What You Should See

- Host tests pass without a device or IDE UI preview.
- Platform APIs are sketched behind protocols/interfaces with fakes.

## Explanation (hardcore depth)

UserDefaults is for preferences, not secrets. Keychain sits behind a protocol;
FakeKeychain keeps XCTest host-green without entitlements.

## Common Mistakes

- Storing tokens in UserDefaults.
- Coupling to SecItem* in ViewModels.
- Ignoring duplicate-account Keychain errors.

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

- `06-01` — Preferences store
- `06-02` — Keychain protocol + fake

```bash
./scripts/run-lab.sh 06-01
```

## Standards

**PRIMARY:** [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/) + [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
