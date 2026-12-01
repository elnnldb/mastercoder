# 10 — SFU forward sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

An SFU forwards media to subscribers and may rewrite SSRC on egress.

## Mental model

ssrc rewrite mental

## Diagram

```text
  publisher ──► SFU ──► subscribers (except self)
                    │
                    ▼
              ssrc_in → ssrc_out map
```

## Labs

- `10-01` — Forward targets (`lab_10_01_sfu_forward`)
- `10-02` — SSRC rewrite (`lab_10_02_ssrc_rewrite`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** SFU forwarding architecture (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
