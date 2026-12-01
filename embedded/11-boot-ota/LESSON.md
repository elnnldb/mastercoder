# 11 — Boot & OTA

Reset → vector table → Reset_Handler → image. OTA adds A/B slots and integrity checks.

## Labs

- `11-01` — Vector table / reset mental model
- `11-02` — A/B slot sketch + CRC image check

```bash
make lab ID=11-01
```

## Standards

- **PRIMARY:** Industry practice (boot/OTA); vendor ROM boot
- See also track [REFERENCES.md](../REFERENCES.md)
