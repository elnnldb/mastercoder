"""Lab 12-01 — Mask PII fields

**WHY:** Minimize exposure — show only what UX needs.
**WORKED EXAMPLE:** email a***@example.com; phone ***-***-1234.
**HARD MODE:** Rebuild maskers.
"""
from __future__ import annotations

def mask_email(email: str) -> str:
    if "@" not in email:
        return "***"
    local, domain = email.split("@", 1)
    if not local:
        return f"***@{domain}"
    return f"{local[0]}***@{domain}"

def mask_phone(phone: str) -> str:
    digits = "".join(c for c in phone if c.isdigit())
    last4 = digits[-4:] if len(digits) >= 4 else digits
    return f"***-***-{last4}"
