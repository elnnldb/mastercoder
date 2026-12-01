"""Lab 04-02 — URL-safe secret

WHY: Tokens often appear in URLs/headers; use token_urlsafe.

WORKED EXAMPLE: generate and validate charset/length.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import re
import secrets

_URLSAFE = re.compile(r"^[A-Za-z0-9_-]+$")


def urlsafe_secret(nbytes: int = 32) -> str:
    if nbytes < 16:
        raise ValueError("refusing short secrets")
    return secrets.token_urlsafe(nbytes)


def looks_urlsafe(s: str) -> bool:
    return bool(s) and bool(_URLSAFE.match(s))
