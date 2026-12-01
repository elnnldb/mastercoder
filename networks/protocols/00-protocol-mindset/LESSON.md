# 00 — Protocol mindset

Unbounded length fields and illegal FSM transitions are how production parsers OOM or desync under a single crafted peer. Every later module assumes you treat the wire as untrusted bytes with hard caps and explicit states.

## Mental model

Binary protocols are almost always **length-prefix + payload**, then a **state machine** that rejects illegal events. Framing without a max size is a DoS; states without timeouts are hung sockets.

## Diagram

```text
  Peer A                         Peer B
    │                              │
    │  [u32be len][payload…]       │
    │─────────────────────────────►│
    │                              │  reject if len > MAX
    │                              │  reject if n < 4+len
    │                              │
  FSM:  INIT ──open──► OPEN ──close──► CLOSING ──► CLOSED
                 ▲               │
                 │               └── illegal: OPEN→OPEN, CLOSED→*
                 └── timeouts on every wait state
```

## Labs

- `00-01` — Length-prefix framing (`lab_00_01_length_prefix_frame.c`)
- `00-02` — State machine sketch (`lab_00_02_state_machine_sketch.c`)

```bash
make lab ID=00-01
```

## Common Mistakes

Trusting peer-supplied length before a MAX check; treating “need more bytes” as a hard error; allowing self-transitions that skip handshake.

## Checkpoint

1. Why bound frame size before allocating or copying payload?
2. When is `n < 4+len` a truncate vs an oversize reject?
3. Which FSM states need idle / handshake timeouts?
4. Why must illegal transitions fail closed rather than “best effort”?

## Standards

- **PRIMARY:** Industry practice (framing + FSM); see module RFCs in REFERENCES.md
- See also track [REFERENCES.md](../REFERENCES.md)
