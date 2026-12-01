# 11 — Boot & OTA

Reset → vector table → Reset_Handler → image. OTA adds A/B slots and integrity
checks. Field devices survive bad updates by booting the last-good slot when CRC
or trial-boot fails. Without a clear A/B state machine, a half-written image
bricks units — the classic OTA failure mode this module sketches in host tests.

## Mental model

Bootloader owns slot selection; application owns confirming a healthy trial boot.
Integrity (CRC/hash) rejects corruption; anti-rollback and signatures belong in
later security modules but the slot SM must already be fail-safe.

## Diagram

```text
  RESET
    │
    ▼
  bootloader: check slot A / slot B markers
    │
    ├── prefer ACTIVE slot (CRC OK)
    │         │
    │         ▼
    │      RUN image ── trial boot OK? ──yes──► CONFIRM active
    │                        │
    │                       no / CRC fail
    │                        ▼
    │                   FALLBACK to other slot
    │
    └── OTA write ──► stage INACTIVE slot
              │
              ▼
         mark PENDING / swap active pointer
              │
              ▼
            reboot → (back to RESET)

  Vector table @ image base: SP₀ | Reset | NMI | HardFault | …
```

## Labs

- `11-01` — Vector table / reset mental model (`lab_11_01_vector_reset.c`)
- `11-02` — A/B slot sketch + CRC image check (`lab_11_02_ab_crc_slots.c`)

```bash
make lab ID=11-01
```

## Checkpoint

1. What does the first word of a Cortex-M vector table typically hold?
2. Why stage OTA into the inactive slot instead of overwriting the running image?
3. What should happen if CRC fails on the preferred active slot at boot?
4. What is “trial boot” confirmation, and why delay marking a slot permanent?
5. How does a power loss mid-OTA write interact with A/B markers?

## Standards

- **PRIMARY:** Industry practice (boot/OTA); vendor ROM boot
- See also track [REFERENCES.md](../REFERENCES.md)
