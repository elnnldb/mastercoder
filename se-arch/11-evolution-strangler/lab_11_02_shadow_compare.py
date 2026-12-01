"""Lab 11-02 — Shadow compare

WHY: Shadow traffic compares old vs new without user impact.

WORKED EXAMPLE: mismatch counter when responses differ.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Callable


@dataclass
class ShadowRunner:
    mismatches: int = 0
    samples: int = 0
    diffs: list[tuple[Any, Any]] = field(default_factory=list)

    def compare(self, primary: Callable[[], Any], shadow: Callable[[], Any]) -> Any:
        a = primary()
        b = shadow()
        self.samples += 1
        if a != b:
            self.mismatches += 1
            self.diffs.append((a, b))
        return a  # always return primary

    @property
    def mismatch_rate(self) -> float:
        return 0.0 if self.samples == 0 else self.mismatches / self.samples
