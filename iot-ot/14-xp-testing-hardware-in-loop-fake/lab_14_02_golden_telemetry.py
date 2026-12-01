"""Lab 14-02 — Golden telemetry frames

**WHY:** Golden vectors lock parsers — regressions fail CI when framing drifts.

**WORKED EXAMPLE:** encode/decode round-trip matches golden dict.

**HARD MODE:** Wipe; add versioned goldens; teach corpus growth.
"""
from __future__ import annotations

import json


def encode_telemetry(sample: dict) -> bytes:
    return json.dumps(sample, sort_keys=True, separators=(",", ":")).encode()


def decode_telemetry(raw: bytes) -> dict:
    return json.loads(raw.decode())
