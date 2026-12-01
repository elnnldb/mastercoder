# 17 — TLS pin rotation drill

> **FIDELITY:** Teaching sketch / host façade — synthetic SPKI sha256 hex allowlists; **not** a real TLS handshake or certificate store.

Pinned clients break hard when certs rotate unless old+new pins overlap for a window — and unknown pins must always fail closed.

## Mental model

- Pin set = SPKI sha256 allowlist.
- Client-hello path checks the peer SPKI against the active set.
- Rotation window: accept old **or** new; after revoke, only new.

## Diagram

```text
  client hello path
         │
         ▼
     peer SPKI ──► pin check ──► allow / REJECT
                      │
                      ▼
              rotate window
              ┌─────┴─────┐
              old pin   new pin
                 │         │
                 └────┬────┘
                   (overlap)
                      │
                   revoke old
                      │
                   new only
```

## Labs

- `lab_17_01_pin_set_validate.c` — SPKI sha256 allowlist validate
- `lab_17_02_rotation_window.c` — old+new window; reject unknown; revoke old

```bash
make lab ID=17-01
```

## Checkpoint

1. What digest does the allowlist store, and why fixed length?
2. During the window, which peers must still succeed?
3. After revoke, what happens to a client still presenting the old pin?

## Standards

- **PRIMARY:** [RFC 7469](https://datatracker.ietf.org/doc/html/rfc7469) (HPKP / pin concepts, historical); [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) TLS 1.3
- See also track [REFERENCES.md](../REFERENCES.md)
