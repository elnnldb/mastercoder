"""Lab 14-02 — Reject malformed inputs

**WHY:** Fuzz-style security tests prove parsers/validators fail closed.
**WORKED EXAMPLE:** overlong, null bytes, empty → reject.
**HARD MODE:** Rebuild validator suite.
"""
from __future__ import annotations

class ValidationError(ValueError):
    pass

def validate_username(name: str) -> str:
    if not name or len(name) > 32:
        raise ValidationError("length")
    if "\x00" in name or any(ord(c) < 32 for c in name):
        raise ValidationError("control")
    if not name.isalnum():
        raise ValidationError("charset")
    return name
