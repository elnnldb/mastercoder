# 09 — Notifications Payload

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
FCM data map → typed payload · channel id by type/priority
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 09-01
./scripts/run-lab.sh 09-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Push payloads are string maps until you parse them. Fail closed on missing
required keys. Channel routing decides which notification channel (and importance)
shows the message — wrong channel means silent or spammy UX.

## Common Mistakes

- Assuming every key is present.
- Routing high-priority alerts to a low-importance channel.
- Parsing on the main thread for large payloads on device.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What happens when 'type' is missing?
2. How do you pick a channel for a given payload?
3. Why keep parse pure (no Context)?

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

- `09-01` — FCM payload parse
- `09-02` — Channel routing

```bash
./scripts/run-lab.sh 09-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
