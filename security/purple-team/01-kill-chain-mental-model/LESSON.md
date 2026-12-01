# 01 — Kill-chain mental model

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  Recon → Weaponize → Deliver → Exploit → Install → C2 → Actions

  (teaching sketch — map each stage to ATT&CK + detection opportunity)
```

## Labs

- `01-01` — Kill-chain phase order (`lab_01_01_phase_order`)
- `01-02` — Kill-chain as state machine (`lab_01_02_state_machine`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Lockheed Martin Cyber Kill Chain — mental model only
- See also track [REFERENCES.md](../REFERENCES.md)
