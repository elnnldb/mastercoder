"""Lab 15-01 — Flaky link retry

**WHY:** Field links flap — bounded retries with backoff beat tight loops.

**WORKED EXAMPLE:** succeeds on 3rd attempt; records tries.

**HARD MODE:** Wipe; add jitter; teach offline buffer interaction.
"""
from __future__ import annotations

from typing import Callable, TypeVar

T = TypeVar("T")


def retry_link(fn: Callable[[], T], attempts: int = 3) -> T:
    last: BaseException | None = None
    for _ in range(attempts):
        try:
            return fn()
        except Exception as exc:  # noqa: BLE001
            last = exc
    assert last is not None
    raise last
