"""Lab 15-01 — Incident severity triage

**WHY:** IR starts with consistent severity from scope + data class.
**WORKED EXAMPLE:** restricted + external = Sev1.
**HARD MODE:** Rebuild triage matrix.
"""
from __future__ import annotations
from enum import IntEnum
from lab_10_01_classify_label import Classification

class Sev(IntEnum):
    SEV4 = 4
    SEV3 = 3
    SEV2 = 2
    SEV1 = 1

def triage(*, classification: Classification, external: bool, confirmed: bool) -> Sev:
    if not confirmed:
        return Sev.SEV3 if classification in {Classification.CONFIDENTIAL, Classification.RESTRICTED} else Sev.SEV4
    if classification == Classification.RESTRICTED and external:
        return Sev.SEV1
    if classification in {Classification.CONFIDENTIAL, Classification.RESTRICTED}:
        return Sev.SEV2
    return Sev.SEV3
