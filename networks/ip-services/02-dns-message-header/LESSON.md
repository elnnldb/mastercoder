# 02 — DNS message header

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

DNS headers carry ID, flags, and section counts that frame every query and response. Trusting QDCOUNT/ANCOUNT without bounds checks is a classic parse DoS; QR and RCODE mismatches also break caching and client retry logic.

## Mental model

DNS message header.

## Diagram

```text
  Client                              Resolver / Auth
     │                                      │
     │  QUERY  (QR=0, RD=?, QDCOUNT=1)      │
     │  ID=0xABCD                           │
     │─────────────────────────────────────►│
     │                                      │
     │  RESPONSE (QR=1, same ID)            │
     │  ANCOUNT / NSCOUNT / ARCOUNT         │
     │◄─────────────────────────────────────│

  Header layout (12 octets):
  | ID | FLAGS | QDCOUNT | ANCOUNT | NSCOUNT | ARCOUNT |
         └── QR AA TC RD RA RCODE ...
```

## Labs

- `02-01` — ID and flags (`lab_02_01_id_flags`)
- `02-02` — QDCOUNT / ANCOUNT (`lab_02_02_qdcount_ancount`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 1035** DNS message header — ID/flags/counts
- See also track [REFERENCES.md](../REFERENCES.md)
