"""Lab 01-01 — Device identity sketch

**WHY:** Devices need stable identities — serial + pubkey fingerprint, not IP.

**WORKED EXAMPLE:** register device; fingerprint derives from public key material.

**HARD MODE:** Wipe; rotate keys; teach bootstrap trust.
"""
from __future__ import annotations

import hashlib
from dataclasses import dataclass


@dataclass(frozen=True)
class DeviceId:
    serial: str
    fingerprint: str


def fingerprint(public_key_pem: str) -> str:
    return hashlib.sha256(public_key_pem.encode()).hexdigest()[:16]


def register(serial: str, public_key_pem: str) -> DeviceId:
    return DeviceId(serial=serial, fingerprint=fingerprint(public_key_pem))
