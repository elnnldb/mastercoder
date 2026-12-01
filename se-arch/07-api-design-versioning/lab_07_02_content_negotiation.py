"""Lab 07-02 — Content negotiation sketch

WHY: Clients declare Accept; servers pick the best supported representation.

WORKED EXAMPLE: prefer application/json over text/plain.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


SUPPORTED = ("application/json", "application/xml", "text/plain")


def parse_accept(header: str) -> list[tuple[str, float]]:
    parts = []
    for raw in header.split(","):
        raw = raw.strip()
        if not raw:
            continue
        if ";q=" in raw:
            typ, q = raw.split(";q=", 1)
            parts.append((typ.strip().lower(), float(q)))
        else:
            parts.append((raw.lower(), 1.0))
    parts.sort(key=lambda x: -x[1])
    return parts


def negotiate(accept: str) -> str | None:
    for typ, q in parse_accept(accept):
        if q <= 0:
            continue
        if typ == "*/*":
            return SUPPORTED[0]
        if typ in SUPPORTED:
            return typ
        if typ.endswith("/*"):
            prefix = typ[:-1]
            for s in SUPPORTED:
                if s.startswith(prefix):
                    return s
    return None
