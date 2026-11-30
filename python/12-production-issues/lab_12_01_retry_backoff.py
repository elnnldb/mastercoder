"""Lab 12-01 — Retry with jitter backoff

**WHY:** Naive retries amplify outages. Bounded attempts + backoff + jitter
are production hygiene.

**WORKED EXAMPLE:** succeeds on 3rd try; raises after max attempts.

**HARD MODE:** Add retry-after header respect; classify retryable errors.
"""
from __future__ import annotations
from typing import Callable, TypeVar

T = TypeVar("T")


def retry(
    fn: Callable[[], T],
    *,
    attempts: int = 3,
    base_delay: float = 0.01,
    sleep: Callable[[float], None] | None = None,
    clock: Callable[[], float] | None = None,
) -> T:
    """Retry fn up to attempts. sleep/clock injectable for tests."""
    if sleep is None:
        import time
        sleep = time.sleep
    last: BaseException | None = None
    for i in range(attempts):
        try:
            return fn()
        except Exception as exc:  # noqa: BLE001 — boundary retry
            last = exc
            if i == attempts - 1:
                break
            # Deterministic "jitter" from attempt index for tests
            delay = base_delay * (2 ** i) * (0.5 + (i % 2) * 0.5)
            sleep(delay)
    assert last is not None
    raise last
