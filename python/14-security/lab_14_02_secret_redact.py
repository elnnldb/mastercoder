"""Lab 14-02 — Secret redaction

**WHY:** Secrets in logs are incidents. Redact by key before emit.

**WORKED EXAMPLE:** password/token fields become *** .

**HARD MODE:** Redact JWTs by shape even without known keys.
"""
from __future__ import annotations
from typing import Any

SECRET_KEYS = {"password", "token", "secret", "authorization", "api_key"}


def redact(data: dict[str, Any], secret_keys: set[str] | None = None) -> dict[str, Any]:
    keys = {k.lower() for k in (secret_keys or SECRET_KEYS)}
    out: dict[str, Any] = {}
    for k, v in data.items():
        if k.lower() in keys:
            out[k] = "***"
        elif isinstance(v, dict):
            out[k] = redact(v, keys)
        else:
            out[k] = v
    return out
