# 07 — TLS record layer

TLS is records first, crypto second: a bad type/version/length header means you decrypt the wrong bytes or buffer a multi-megabyte “record.” Prod stacks cap record payload (~16 KiB) and classify content type before policy or handshake logic.

## Mental model

Every TLS record: `type(1) + version(2) + length(2)` then `length` bytes of fragment. Content types (CCS/Alert/Handshake/AppData) drive demux; framing must succeed before any decrypt.

## Diagram

```text
  Client                              Server
    │                                    │
    │  Handshake records (type=22)       │
    │◄──────────────────────────────────►│
    │  ApplicationData (type=23)         │
    │◄──────────────────────────────────►│
    │  Alert (type=21) → close           │

  Record header (5 octets):
  | ContentType(1) | LegacyVersion(2) | Length(2) | fragment… |

  Types: 20=CCS  21=Alert  22=Handshake  23=ApplicationData
  Cap:   fragment length must be ≤ max record payload
```

## Labs

- `07-01` — Record header (`lab_07_01_tls_record_header.c`)
- `07-02` — Content type classify (`lab_07_02_tls_content_type_classify.c`)

```bash
make lab ID=07-01
```

## Common Mistakes

Decrypting before validating length; ignoring the 5-byte header truncate case; treating unknown content types as ApplicationData.

## Checkpoint

1. What is the max TLS record payload size you should enforce?
2. How do Handshake vs ApplicationData content types differ (numeric + role)?
3. Why must framing succeed before crypto on the fragment?
4. What do you do with a truncated 5-byte header vs an oversize length?

## Standards

- **PRIMARY:** RFC 8446 (TLS 1.3)
- See also track [REFERENCES.md](../REFERENCES.md)
