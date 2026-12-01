# 09 — AMQP framing sketch

Broker clients that miss the `0xCE` frame-end or swap class/method IDs hang channels and poison connection negotiation (e.g. Connection.Start). Frame size lies are a classic stream desync in RabbitMQ-style 0-9-1 stacks.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

AMQP 0-9-1 frame: `type(1) + channel(2) + size(4) + payload[size] + 0xCE`. Method frames start payload with `class-id(2) + method-id(2)`.

## Diagram

```text
  Client                              Broker
    │                                    │
    │  method: Connection.Start-Ok …     │
    │◄──────────────────────────────────►│
    │  content / heartbeat frames        │
    │◄──────────────────────────────────►│

  Frame:
  | type(1) | channel(2) | size(4) | payload… | end=0xCE |
     type 1 = method, 2 = header, 3 = body, 8 = heartbeat

  Method payload head:
  | class-id(2) | method-id(2) | arguments… |
     e.g. Connection.Start = class 10, method 10
```

## Labs

- `09-01` — Frame header (`lab_09_01_amqp_frame_header.c`)
- `09-02` — Method class/id (`lab_09_02_amqp_method_class_id.c`)

```bash
make lab ID=09-01
```

## Common Mistakes

Forgetting to verify frame-end `0xCE`; reading size without ensuring `n >= 7+size+1`; confusing class-id with method-id byte order.

## Checkpoint

1. What octet must terminate every AMQP 0-9-1 frame?
2. What is a method frame type value, and where do class/method IDs live?
3. How many header bytes precede the payload, and how does `size` relate to total length?
4. Why does a wrong frame-end force a hard connection close?

## Standards

- **PRIMARY:** OASIS AMQP 1.0; ISO/IEC 19464
- See also track [REFERENCES.md](../REFERENCES.md)
