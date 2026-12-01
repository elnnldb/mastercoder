# 11 — AEAD seal with key id; tag verify on open

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production DPI appliances, libpcap live capture, or TLS stacks unless a lab explicitly says otherwise.

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Egress AEAD sketch: seal with key id; verify tag on open.

## Diagram

```text
  plaintext + aad + key_id
       │
       ▼ teaching AEAD seal
  | key_id | nonce | ciphertext | tag |
       │
       ▼ open → tag OK? plaintext : AuthFail
```

## Labs

- `11-01` — Seal plaintext + key_id (`lab_11_01_seal_with_key_id`)
- `11-02` — Open with tag verify (`lab_11_02_tag_verify_open`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** NIST AEAD (AES-GCM mental model) — seal/open + tag verify
- See also track [REFERENCES.md](../REFERENCES.md)
