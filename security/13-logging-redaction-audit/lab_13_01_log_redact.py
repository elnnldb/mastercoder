"""Lab 13-01 — Log line redaction

**WHY:** Structured logs still need field-level redaction.
**WORKED EXAMPLE:** {"password": "***", "user": "a"}.
**HARD MODE:** Rebuild recursive redactor.
"""
from __future__ import annotations
from typing import Any

SENSITIVE_KEYS = frozenset({"password", "token", "secret", "ssn", "authorization"})

def redact_obj(obj: Any) -> Any:
    if isinstance(obj, dict):
        out = {}
        for k, v in obj.items():
            if str(k).lower() in SENSITIVE_KEYS:
                out[k] = "***"
            else:
                out[k] = redact_obj(v)
        return out
    if isinstance(obj, list):
        return [redact_obj(x) for x in obj]
    return obj
