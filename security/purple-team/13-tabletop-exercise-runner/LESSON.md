# 13 — Tabletop exercise runner

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  Reader / Phone                 Tag / SE / Peer
       │                              │
       │  RF / ISO14443 / ATT         │
       │─────────────────────────────►│
       │  APDU / GATT response        │
       │◄─────────────────────────────│
```

## Labs

- `13-01` — Facilitator checklist (`lab_13_01_facilitator_checklist`)
- `13-02` — Tabletop inject timeline (`lab_13_02_inject_timeline`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** IR tabletop practice; NIST SP 800-61
- See also track [REFERENCES.md](../REFERENCES.md)
