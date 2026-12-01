"""Lab 17-02 — fuzz invariants

**WHY:** Sorting and parsing look trivial until adversarial inputs appear.
Property/fuzz invariants (permutation, roundtrip, fail-closed) catch them.

**WORKED EXAMPLE:** stable_sort preserves multiset; parse_kv roundtrips;
reject malformed without raising unexpected types.

**HARD MODE:** Add Unicode normalization fuzz; CRLF vs LF.
"""
from __future__ import annotations
from collections import Counter


def stable_sort(xs: list[int]) -> list[int]:
    """Return sorted copy; must be a permutation of input."""
    return sorted(xs)


def is_sorted(xs: list[int]) -> bool:
    return all(xs[i] <= xs[i + 1] for i in range(len(xs) - 1))


def same_multiset(a: list[int], b: list[int]) -> bool:
    return Counter(a) == Counter(b)


def encode_kv(pairs: list[tuple[str, str]]) -> str:
    """Encode key=value pairs; keys/values must not contain '=' or '&'."""
    for k, v in pairs:
        if "=" in k or "&" in k or "=" in v or "&" in v:
            raise ValueError("reserved character")
    return "&".join(f"{k}={v}" for k, v in pairs)


def parse_kv(text: str) -> list[tuple[str, str]]:
    """Parse key=value&... ; empty → []. Malformed segments raise ValueError."""
    if text == "":
        return []
    out: list[tuple[str, str]] = []
    for chunk in text.split("&"):
        if chunk.count("=") != 1:
            raise ValueError(f"malformed: {chunk!r}")
        k, _, v = chunk.partition("=")
        if not k:
            raise ValueError("empty key")
        out.append((k, v))
    return out
