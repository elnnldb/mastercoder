# 14 — JMS destination mapping

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

queue/topic abstract → broker destination.

## Diagram

```text
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Labs

- `14-01` — Queue/topic map (`lab_14_01_queue_topic_map`)
- `14-02` — Temp/durable (`lab_14_02_temp_durable`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** JMS API concepts → broker destinations
- See also track [REFERENCES.md](../REFERENCES.md)
