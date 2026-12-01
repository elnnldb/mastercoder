"""Lab 18-02 — feature flag evaluation

**WHY:** Shipping dark launches needs deterministic, testable flag
evaluation (percentage rollout + allowlists) — not ad-hoc ifs.

**WORKED EXAMPLE:** evaluate(flag, context) respects enabled/disabled,
user allowlist, then sticky percentage bucket.

**HARD MODE:** Add rule ordering + attribute matchers (plan=pro).
"""
from __future__ import annotations
from dataclasses import dataclass, field
from hashlib import sha256
from typing import Mapping


@dataclass(frozen=True)
class FlagDef:
    key: str
    enabled: bool = False
    allowlist: frozenset[str] = frozenset()
    percentage: int = 0  # 0–100 sticky rollout when enabled


@dataclass(frozen=True)
class EvalContext:
    user_id: str
    attrs: Mapping[str, str] = field(default_factory=dict)


class FlagRegistry:
    def __init__(self, flags: Mapping[str, FlagDef] | None = None):
        self._flags: dict[str, FlagDef] = dict(flags or {})

    def register(self, flag: FlagDef) -> None:
        self._flags[flag.key] = flag

    def evaluate(self, key: str, ctx: EvalContext) -> bool:
        flag = self._flags.get(key)
        if flag is None or not flag.enabled:
            return False
        if ctx.user_id in flag.allowlist:
            return True
        if flag.percentage <= 0:
            return False
        if flag.percentage >= 100:
            return True
        return _bucket(f"{flag.key}:{ctx.user_id}") < flag.percentage


def _bucket(seed: str) -> int:
    """Stable 0–99 bucket from seed (sticky per user+flag)."""
    digest = sha256(seed.encode("utf-8")).hexdigest()
    return int(digest[:8], 16) % 100
