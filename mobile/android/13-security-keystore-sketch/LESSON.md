# 13 — Security Keystore Sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
integrity signals · SecureStore port · fake seal/unseal
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 13-01
./scripts/run-lab.sh 13-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Play Integrity / SafetyNet are remote attestations — model signals as data you
branch on. AndroidKeyStore is device-bound; tests use a FakeKeystore that XOR-seals
bytes. Never commit real key material; never skip the port.

## Common Mistakes

- Calling Keystore APIs from unit tests that need a device.
- Storing tokens in plaintext SharedPreferences forever.
- Ignoring failed integrity signals in high-risk flows.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What does seal/unseal round-trip prove?
2. Why is Keystore behind SecureStore?
3. What do you do when integrity fails?

## Diagram

```text
  kernel / peer ── signal ──► process
                                 │
                    blocked? ──yes──► pending queue
                       │ no
                       ▼
                    handler / default / ignore
```

## Labs

- `13-01` — Integrity signal model
- `13-02` — Keystore interface + fake

```bash
./scripts/run-lab.sh 13-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
