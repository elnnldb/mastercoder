# 03 — OAuth 2.0 flows catalog

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

OAuth flows are state machines: advance only on valid transitions; never invent tokens out of band.

## Labs

- `03-01` — Auth code + client credentials SM (`lab_03_01_auth_code_client_creds`)
- `03-02` — Device flow states (`lab_03_02_device_flow_states`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** RFC 6749 OAuth 2.0 — authorization code, client credentials, device authorization
- See also track [REFERENCES.md](../REFERENCES.md)
