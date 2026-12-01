"""Lab 13-01 — redact secrets from logs

WHY: API keys and tokens in logs are a top incident class.

WORKED EXAMPLE: redact patterns in structured dicts.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from typing import Any

SENSITIVE = {"password", "token", "api_key", "secret", "authorization"}


def redact(obj: Any) -> Any:
    if isinstance(obj, dict):
        out = {}
        for k, v in obj.items():
            if str(k).lower() in SENSITIVE:
                out[k] = "***"
            else:
                out[k] = redact(v)
        return out
    if isinstance(obj, list):
        return [redact(x) for x in obj]
    return obj
