"""Lab 15-01 — Public API surface

**WHY:** Accidental exports become forever SemVer commitments.
__all__ + underscore privacy are delivery controls.

**WORKED EXAMPLE:** public_names filters; ensure_api locks surface.

**HARD MODE:** Fail CI if new public names appear without changelog.
"""
from __future__ import annotations
from typing import Iterable


def public_names(names: Iterable[str]) -> list[str]:
    return sorted(n for n in names if not n.startswith("_"))


def ensure_api(actual: Iterable[str], allowed: set[str]) -> list[str]:
    """Return unexpected public names (should be empty in CI)."""
    return sorted(set(public_names(actual)) - allowed)
