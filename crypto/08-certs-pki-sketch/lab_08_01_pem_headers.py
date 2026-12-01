"""Lab 08-01 — PEM header parse

WHY: Certificates and keys travel as PEM. Parsing labels is the first step;
use cryptography/pyOpenSSL for real X.509 — this lab only reads armor.

WORKED EXAMPLE: extract BEGIN/END labels and payload lines.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass
import re

_BEGIN = re.compile(r"^-----BEGIN ([^-]+)-----\s*$")
_END = re.compile(r"^-----END ([^-]+)-----\s*$")


@dataclass(frozen=True)
class PemBlock:
    label: str
    lines: tuple[str, ...]


def parse_pem(text: str) -> list[PemBlock]:
    blocks: list[PemBlock] = []
    label: str | None = None
    buf: list[str] = []
    for raw in text.splitlines():
        line = raw.strip()
        m = _BEGIN.match(line)
        if m:
            label = m.group(1)
            buf = []
            continue
        m = _END.match(line)
        if m:
            if label is None or m.group(1) != label:
                raise ValueError("PEM label mismatch")
            blocks.append(PemBlock(label=label, lines=tuple(buf)))
            label = None
            buf = []
            continue
        if label is not None and line:
            buf.append(line)
    if label is not None:
        raise ValueError("unterminated PEM")
    return blocks
