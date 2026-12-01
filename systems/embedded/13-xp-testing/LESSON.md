# 13 — XP & testing on host

If a driver cannot be exercised on the host, it will not be tested in CI. Field
bugs that only reproduce on one PCB revision are usually protocol edge cases —
golden frames and fake buses catch them before the truck roll.

## Mental model

Host unit tests inject bus transcripts; golden vectors lock framing/CRC/endian.
HIL still matters for timing/electricals, but logic belongs under `make test`
on every PR. Prefer small deterministic fixtures over flaky wall-clock sleeps.

## Diagram

```text
  CI (host)
  ┌──────────────────────────────┐
  │  test runner                 │
  │    Driver ← FakeBus / MMIO   │
  │    assert vs golden frames   │
  └──────────────────────────────┘
              │ same driver sources
              ▼
  Target (optional HIL)
  ┌──────────────────────────────┐
  │  Driver ← real HAL / silicon │
  │  smoke / soak                │
  └──────────────────────────────┘

  Golden UART frame:
    bytes on wire ──► parser ──► struct
    commit fixture; regression fails if framing drifts
```

## Labs

- `13-01` — Host unit test of a driver (`lab_13_01_host_driver_test.c`)
- `13-02` — Golden UART frames (`lab_13_02_golden_uart_frames.c`)

```bash
make lab ID=13-01
```

## Checkpoint

1. Why must driver logic be separable from MMIO for XP-style CI?
2. What does a golden frame fixture protect against over time?
3. What class of bugs still needs HIL despite strong host tests?
4. Why are wall-clock `sleep` assertions a poor default in unit tests?
5. How do fake bus scripts encode NACK/timeout paths without hardware?

## Standards

- **PRIMARY:** Industry practice (host mock / HIL)
- See also track [REFERENCES.md](../REFERENCES.md)
