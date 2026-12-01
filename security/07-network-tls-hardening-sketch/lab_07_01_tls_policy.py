"""Lab 07-01 — TLS version/cipher policy

**WHY:** Harden TLS: minimum version + approved suites only.
**WORKED EXAMPLE:** TLS1.0 rejected; TLS1.3 + AES-GCM ok.
**HARD MODE:** Rebuild policy checker.
"""
from __future__ import annotations

MIN_VERSION = (1, 2)
APPROVED_SUITES = frozenset({
    "TLS_AES_128_GCM_SHA256",
    "TLS_AES_256_GCM_SHA384",
    "TLS_CHACHA20_POLY1305_SHA256",
    "ECDHE-RSA-AES128-GCM-SHA256",
    "ECDHE-RSA-AES256-GCM-SHA384",
})

def parse_version(s: str) -> tuple[int, int]:
    s = s.upper().replace("TLS", "").replace("V", "").strip()
    parts = s.split(".")
    return int(parts[0]), int(parts[1]) if len(parts) > 1 else 0

def tls_acceptable(version: str, suite: str) -> bool:
    return parse_version(version) >= MIN_VERSION and suite in APPROVED_SUITES
