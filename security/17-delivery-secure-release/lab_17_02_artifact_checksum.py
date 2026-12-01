"""Lab 17-02 — Release artifact checksum

**WHY:** Verify integrity of release artifacts before promote.
**WORKED EXAMPLE:** sha256 match → ok; mismatch → reject.
**HARD MODE:** Rebuild verifier.
"""
from __future__ import annotations
import hashlib
from dataclasses import dataclass

@dataclass(frozen=True)
class Artifact:
    name: str
    content: bytes
    expected_sha256: str

def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def verify_artifact(art: Artifact) -> bool:
    return sha256_hex(art.content) == art.expected_sha256.lower()
