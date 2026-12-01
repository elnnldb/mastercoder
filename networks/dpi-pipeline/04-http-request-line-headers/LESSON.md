# 04 — parse request-line/headers without mutating original bytes

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Parse HTTP request-line + headers; borrow slices until rewrite stage.

## Diagram

```text
  original bytes (immutable until rewrite)
       │
       ▼
  parse → RequestLine{method, target, version} + Header{name, value} slices
       │
       └─ no in-place mutation at this stage
```

## Labs

- `04-01` — Request-line parse (borrow) (`lab_04_01_request_line_parse`)
- `04-02` — Header name/value slices (`lab_04_02_headers_borrow_slices`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 2616 / RFC 9110 — HTTP request-line and header fields
- See also track [REFERENCES.md](../REFERENCES.md)
