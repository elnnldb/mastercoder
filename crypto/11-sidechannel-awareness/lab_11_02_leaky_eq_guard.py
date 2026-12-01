"""Lab 11-02 — leaky == demo guard

WHY: Show the *dangerous* pattern and provide a linter-style guard that flags
use of == on digest-sized values in a toy AST of operations.

WORKED EXAMPLE: classify compare ops as SAFE/UNSAFE.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from enum import Enum


class CompareKind(str, Enum):
    SAFE = "safe"
    UNSAFE = "unsafe"


def classify_compare(op: str, left_name: str, right_name: str) -> CompareKind:
    digestish = ("mac", "tag", "digest", "hash", "sig", "token")
    names = (left_name.lower(), right_name.lower())
    if op == "compare_digest":
        return CompareKind.SAFE
    if op == "==" and any(any(d in n for d in digestish) for n in names):
        return CompareKind.UNSAFE
    if op == "==":
        return CompareKind.UNSAFE  # default: prefer compare_digest for secrets
    return CompareKind.UNSAFE
