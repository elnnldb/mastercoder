# 16 — Delivery

## Mental model

```
Libraries need semver + manpages; ABI is a product.
```

## Rules that matter

1. MAJOR.MINOR.PATCH rules.
2. SYNOPSIS is a contract.
3. Don't break SONAME casually.

## Diagram

```text
  user request
       │
       ▼
  syscall
       │
       ▼
  kernel resource
```

## Labs

- `16-01` — Semver compare
- `16-02` — Manpage SYNOPSIS parse

```bash
make lab ID=16-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. When bump MAJOR?
2. What belongs in SYNOPSIS?
3. Header vs .so version?

## Standards

- **PRIMARY:** Industry practice (service packaging/delivery)
- See also track [REFERENCES.md](../REFERENCES.md)
