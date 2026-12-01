"""Lab 00-01 — assets & attackers

WHY: Crypto without a threat model is cargo-cult. Name assets and who can touch them.

WORKED EXAMPLE: password verifier vs session token vs data-at-rest key.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class AssetKind(str, Enum):
    PASSWORD_VERIFIER = "password_verifier"
    SESSION_TOKEN = "session_token"
    DATA_KEY = "data_key"
    PUBLIC_CONFIG = "public_config"


class Attacker(str, Enum):
    NETWORK_EAVESDROPPER = "network_eavesdropper"
    ACTIVE_MITM = "active_mitm"
    OFFLINE_DB_THIEF = "offline_db_thief"
    MALICIOUS_INSIDER = "malicious_insider"


@dataclass(frozen=True)
class Asset:
    name: str
    kind: AssetKind
    confidentiality: bool
    integrity: bool
    authenticity: bool


def default_assets() -> list[Asset]:
    return [
        Asset("pw_hash", AssetKind.PASSWORD_VERIFIER, True, True, True),
        Asset("session", AssetKind.SESSION_TOKEN, True, True, True),
        Asset("dek", AssetKind.DATA_KEY, True, True, True),
        Asset("feature_flags", AssetKind.PUBLIC_CONFIG, False, True, True),
    ]


def relevant_attackers(asset: Asset) -> set[Attacker]:
    out: set[Attacker] = set()
    if asset.confidentiality:
        out.add(Attacker.NETWORK_EAVESDROPPER)
        out.add(Attacker.OFFLINE_DB_THIEF)
        out.add(Attacker.MALICIOUS_INSIDER)
    if asset.authenticity or asset.integrity:
        out.add(Attacker.ACTIVE_MITM)
        out.add(Attacker.MALICIOUS_INSIDER)
    if asset.kind == AssetKind.PASSWORD_VERIFIER:
        out.add(Attacker.OFFLINE_DB_THIEF)
    return out
