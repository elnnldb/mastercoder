"""Lab 11-01 — Property / invariant tests helpers

**WHY:** Example tests miss laws. Invariants (roundtrip, idempotence)
catch whole classes of bugs.

**WORKED EXAMPLE:** normalize_path idempotent; encode/decode roundtrip.

**HARD MODE:** Add commutative merge law for a CRDT-ish counter.
"""
from __future__ import annotations


def normalize_path(path: str) -> str:
    parts: list[str] = []
    for part in path.replace("\\", "/").split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if parts:
                parts.pop()
            continue
        parts.append(part)
    return "/" + "/".join(parts)


def encode_pairs(pairs: list[tuple[str, str]]) -> str:
    return "&".join(f"{k}={v}" for k, v in pairs)


def decode_pairs(text: str) -> list[tuple[str, str]]:
    if not text:
        return []
    out: list[tuple[str, str]] = []
    for chunk in text.split("&"):
        k, _, v = chunk.partition("=")
        out.append((k, v))
    return out
