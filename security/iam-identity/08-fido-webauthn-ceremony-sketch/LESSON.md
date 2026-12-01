# 08 — FIDO / WebAuthn ceremony sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

Registration and authentication are ceremonies of *fields*: challenge, rpId, credential id, clientData — modeled as data, not hardware. Phishing resistance comes from origin binding; if challenge replay or rpId mismatch is ignored, the ceremony collapses into a password-shaped hole.

## Mental model

Registration and authentication are ceremonies of *fields*: challenge, rpId, credential id, clientData — modeled as data, not hardware.

## Diagram

```text
  Relying Party                 Authenticator / User
       │                                  │
       │  challenge + rpId + user         │
       │─────────────────────────────────►│
       │                                  │  create/get credential
       │                                  │  user presence / UV
       │  attestation / assertion         │
       │◄─────────────────────────────────│
       │                                  │
       │  verify: challenge, origin,      │
       │          signature, credId       │
       │  fail-closed on any mismatch     │
```

## Labs

- `08-01` — Registration ceremony fields (`lab_08_01_registration_fields`)
- `08-02` — Assertion ceremony fields (`lab_08_02_assertion_fields`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** W3C WebAuthn; FIDO2 — ceremony fields as data
- See also track [REFERENCES.md](../REFERENCES.md)
