# 08 — TLS record framing sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

TLS middleboxes and DIY parsers that ignore record framing desync — one wrong length and the stream becomes ciphertext noise; handshake type mistakes abort “secure” connections before application data.

## Mental model

- TLS record header: **5 bytes** — content type (1) + legacy version (2) + length (2).
- Handshake messages nest *inside* handshake records; type byte selects ClientHello etc.
- Header-only labs: no crypto, no full TLS 1.3 state machine.

## Diagram

```text
  TLS record:
  | Type | LegacyVer | Length |  …… opaque fragment ……  |
  |  1B  |    2B     |   2B   |       Length bytes       |

  Type examples: 22=handshake, 23=app_data, 21=alert

  Handshake (inside type 22):
  | HS type | length(3) | … |
       ▲ e.g. 1=ClientHello, 2=ServerHello
```

## Labs

- `lab_08_01_tls_record_header.c` — parse 5-byte record header
- `lab_08_02_tls_handshake_type.c` — read handshake message type

```bash
make lab ID=08-01
```

## Explanation

- Length is BE and bounds the fragment; reject if buffer shorter than 5 + length.
- Version field is often legacy (0x0303) even in TLS 1.3 wire sketches.
- Do not treat this as a substitute for a real TLS stack.

## Common Mistakes

- Expecting cleartext HTTP inside app_data records.
- Forgetting the 3-byte handshake length after the type.
- Comparing sketch fixtures to live OpenSSL captures without the FIDELITY caveat.

## Checkpoint

1. TLS record header size?
2. Why header-only in this module?
3. Which content type value is handshake?
4. Where does the handshake type byte sit relative to the record header?
5. What fails if record length exceeds the remaining TCP stream chunk?

## Standards

- **PRIMARY:** RFC 8446 (TLS 1.3)
- See also track [REFERENCES.md](../REFERENCES.md)
