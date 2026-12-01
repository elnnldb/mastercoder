# Hardcore Programmer — Embedded alignment map

This track maps bare-metal competence to production habits.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models over APIs | Flash/RAM/stack, MMIO classes, ISR vs main |
| Failure-first design | Overrun, NACK, WDT window, brownout, hardfault |
| Ownership discipline | DMA handoff, ring buffers, A/B slots |
| Testability | Host sim HAL; golden UART frames; driver DIP |
| Delivery | Map files, checksums, versioning, no secrets in flash |
| Security/safety | Const-time-ish compare, secure boot hash sketch |

## Non-goals of the host sim

- Cycle-accurate timing
- Real NVIC nesting / tail-chaining
- Errata, metastability, EMI
- Flash wear / ECC

Use silicon (or QEMU/vendor boards) after the mental models are solid.
