# 15 — Security & safety

Compare secrets in constant-ish time. Verify images before boot. Never bake
secrets into flash comments/strings. Timing leaks on PIN/MAC compare and
unsigned OTA images are how “air-gapped” devices get owned or bricked in the wild.

## Mental model

Safety (IEC 61508 mindset): define failure modes and diagnostics.
Security: authenticity/integrity of code and secrets; minimize side channels.
Secure boot sketch: hash/signature check before vectoring to an image.

## Diagram

```text
  Constant-time-ish compare (sketch)
  acc = 0
  for i in 0..n-1: acc |= a[i] ^ b[i]
  return acc == 0
  (avoid early-exit on first mismatch)

  Secure boot path
  RESET → ROM/bootloader
            │
            ▼
         load image header + hash/sig
            │
            ├─ fail → stay in boot / fallback slot
            └─ ok  → set MSP, jump Reset_Handler

  Anti-patterns:
    strcmp(password)           ← timing oracle
    #define API_KEY "..."      ← recoverable from .bin / strings
```

## Labs

- `15-01` — Constant-time-ish compare (`lab_15_01_const_time_compare.c`)
- `15-02` — Secure boot hash check sketch (`lab_15_02_secure_boot_hash.c`)

```bash
make lab ID=15-01
```

## Checkpoint

1. Why is early-exit `memcmp` dangerous for secret equality checks?
2. What must succeed before the bootloader jumps to an application image?
3. Where should device secrets live instead of string literals in firmware?
4. How do safety diagnostics differ from security authenticity checks?
5. What happens on hash mismatch in a fail-safe secure boot policy?

## Standards

- **PRIMARY:** IEC 61508; MISRA C; PSA (industry/security)
- See also track [REFERENCES.md](../REFERENCES.md)
