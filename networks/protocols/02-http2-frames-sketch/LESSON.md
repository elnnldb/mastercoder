# 02 — HTTP/2 frames sketch

H2 multiplexes streams on one TCP connection; a wrong 9-byte frame header length or SETTINGS parse can stall every stream or open a flow-control DoS. Prod proxies fail closed on truncated headers and unknown mandatory settings.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Everything is a **frame**: fixed 9-octet header, then `length` bytes of payload. SETTINGS (`type=0x04`) carries `(id:16, value:32)` pairs that tune the connection.

## Diagram

```text
  Client                              Server
    │                                    │
    │  SETTINGS (stream=0)               │
    │───────────────────────────────────►│
    │  SETTINGS ACK                      │
    │◄───────────────────────────────────│
    │  HEADERS / DATA (stream=1…)        │
    │◄──────────────────────────────────►│

  Frame header (9 octets):
  | Length(24) | Type(8) | Flags(8) | R+StreamID(31) |
       └── payload bytes follow; stream 0 = connection-level

  SETTINGS payload: | id:16 | value:32 | … repeated …
```

## Labs

- `02-01` — Frame header parse (`lab_02_01_frame_header_parse.c`)
- `02-02` — SETTINGS payload sketch (`lab_02_02_settings_payload_sketch.c`)

```bash
make lab ID=02-01
```

## Common Mistakes

Reading only 8 header bytes; forgetting Stream ID’s reserved high bit; treating SETTINGS on a non-zero stream as valid.

## Checkpoint

1. How many bytes is an HTTP/2 frame header, and what fields does it carry?
2. What is the SETTINGS frame type value?
3. Why must `n < 9` return need-more / error before touching type/flags?
4. How are SETTINGS parameters laid out in the payload?
5. Why is stream ID `0` special for connection control frames?

## Standards

- **PRIMARY:** RFC 9113 (HTTP/2); historically RFC 7540
- See also track [REFERENCES.md](../REFERENCES.md)
