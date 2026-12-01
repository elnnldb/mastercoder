# 03 — WebSocket frames

Browsers must mask client→server frames; servers that skip unmask or mis-handle extended length (126/127) corrupt chat/binary streams or amplify cache-poisoning attacks from intermediary confusion. Prod WS stacks fail on bad MASK/len before touching payload.

## Mental model

First two bytes: FIN+opcode, then MASK+payload length (with optional 2/8-byte extended length and 4-byte mask key). Clients always mask; servers never do (toward clients).

## Diagram

```text
  Browser (client)                    Server
    │                                    │
    │  masked text frame (MASK=1)        │
    │───────────────────────────────────►│  XOR unmask with 4-byte key
    │  unmasked text/binary (MASK=0)     │
    │◄───────────────────────────────────│

  Header sketch:
  | FIN RSV opcode | MASK len7 | [ext len] | [masking-key] | payload |
                     └── len7==126 → +2BE; 127 → +8BE
  Unmask: payload[i] ^= key[i % 4]
```

## Labs

- `03-01` — Frame header (`lab_03_01_ws_frame_header.c`)
- `03-02` — Mask / unmask (`lab_03_02_mask_unmask_payload.c`)

```bash
make lab ID=03-01
```

## Common Mistakes

Treating `len7` as final length when it is 126/127; forgetting the mask key is *after* extended length; applying mask on server→client frames.

## Checkpoint

1. When is the MASK bit set, and on which direction?
2. Why must clients mask (intermediary / cache poisoning rationale)?
3. How do you know when to read a 2-byte vs 8-byte extended length?
4. What is the XOR rule to unmask a payload with a 4-byte key?

## Standards

- **PRIMARY:** RFC 6455 (WebSocket)
- See also track [REFERENCES.md](../REFERENCES.md)
