"""Lab 14-01 — Untrusted input bounds

**WHY:** Unbounded parse → DoS. Caps on size/depth are security controls.

**WORKED EXAMPLE:** parse_kv rejects huge bodies and bad keys.

**HARD MODE:** Add max depth for nested JSON-like structures.
"""
from __future__ import annotations


class PayloadTooLarge(ValueError):
    pass


class InvalidPayload(ValueError):
    pass


def parse_kv(raw: str, *, max_bytes: int = 256, max_pairs: int = 16) -> dict[str, str]:
    if len(raw.encode("utf-8")) > max_bytes:
        raise PayloadTooLarge("payload exceeds max_bytes")
    if not raw:
        return {}
    out: dict[str, str] = {}
    parts = raw.split("&")
    if len(parts) > max_pairs:
        raise PayloadTooLarge("too many pairs")
    for part in parts:
        if "=" not in part:
            raise InvalidPayload(f"missing = in {part!r}")
        k, _, v = part.partition("=")
        if not k or not k.isalnum():
            raise InvalidPayload(f"bad key: {k!r}")
        out[k] = v
    return out
