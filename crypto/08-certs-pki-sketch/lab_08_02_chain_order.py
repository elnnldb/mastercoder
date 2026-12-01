"""Lab 08-02 — chain order mental model

WHY: TLS presents leaf first, then intermediates. Trust anchors stay in the
store. This lab checks a simple name-chain without crypto validation.

WORKED EXAMPLE: leaf→int→root names; detect wrong order.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class CertName:
    subject: str
    issuer: str


def chain_ok(certs: list[CertName], trust_anchor_subject: str) -> bool:
    if not certs:
        return False
    for i in range(len(certs) - 1):
        if certs[i].issuer != certs[i + 1].subject:
            return False
    return certs[-1].issuer == trust_anchor_subject or certs[-1].subject == trust_anchor_subject
