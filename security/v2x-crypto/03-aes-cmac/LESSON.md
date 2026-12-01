# 03 — AES-CMAC

Message authentication without confidentiality. Truncation must be explicit
and verified with constant-time compare semantics (via `Mac::verify`).
