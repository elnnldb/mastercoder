# 04 — MQTT packets

IoT brokers see CONNECT storms and PUBLISH floods; a bad remaining-length varint or wrong Clean Session / will flags leaves sessions stuck or retains stale state across reconnects. Bound the varint and validate CONNECT flags before allocating topic buffers.

## Mental model

Fixed header = type/flags byte + **remaining length** (base-128 varint). CONNECT’s variable header carries session/will/user/pass flags that change what fields follow.

## Diagram

```text
  Device                              Broker
    │                                    │
    │  CONNECT (clean, user, …)          │
    │───────────────────────────────────►│
    │  CONNACK                           │
    │◄───────────────────────────────────│
    │  PUBLISH / SUBSCRIBE …             │
    │◄──────────────────────────────────►│

  Fixed header:
  | type(4) flags(4) | remaining length (1–4 varint bytes) | …payload… |

  CONNECT flags (byte):
  | user | pass | will retain | will QoS | will | clean | 0 |
```

## Labs

- `04-01` — Fixed header (`lab_04_01_mqtt_fixed_header.c`)
- `04-02` — CONNECT flags (`lab_04_02_connect_flags_sketch.c`)

```bash
make lab ID=04-01
```

## Common Mistakes

Decoding remaining length without a 4-byte cap; ignoring reserved CONNECT flag bits; assuming Clean Session semantics without checking the flag bit.

## Checkpoint

1. How is remaining length encoded, and when must you stop reading?
2. What does Clean Session (Clean Start) change on reconnect?
3. Why can a malicious remaining-length varint cause a DoS?
4. Which CONNECT flags imply extra fields (will / user / password) must follow?

## Standards

- **PRIMARY:** OASIS MQTT v5.0 / MQTT 3.1.1
- See also track [REFERENCES.md](../REFERENCES.md)
