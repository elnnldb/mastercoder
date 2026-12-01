# 11 — Session cookie binding

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Session ids need entropy; cookies need Secure/HttpOnly/SameSite-style binding flags modeled as data.

## Diagram

```text
  input symbols
       │ model (freq / dict / matches)
       ▼
  entropy / LZ coder ──► compact bitstream
       │
       ▼
  decoder reconstructs (lossless sketch)
```

## Labs

- `11-01` — Session id entropy gate (`lab_11_01_session_entropy`)
- `11-02` — Cookie binding flags (`lab_11_02_binding_flags`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** Session management industry; OWASP Session — entropy + binding flags
- See also track [REFERENCES.md](../REFERENCES.md)
