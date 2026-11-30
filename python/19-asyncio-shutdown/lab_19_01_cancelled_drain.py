"""Lab 19-01 — CancelledError drain

**WHY:** On shutdown you must cancel in-flight work, wait for it to finish
cleanup, and never leave orphaned tasks. Swallowing CancelledError hides
shutdown.

**WORKED EXAMPLE:** drain_tasks cancels pending, awaits settle, returns
(completed, cancelled) counts; workers run finally blocks.

**HARD MODE:** Add grace deadline; force-kill after timeout.
"""
from __future__ import annotations
import asyncio
from typing import Any, Awaitable, Sequence


async def drain_tasks(
    tasks: Sequence[asyncio.Task[Any]],
    *,
    cancel: bool = True,
) -> dict[str, int]:
    """Optionally cancel, then await all; count outcomes.

    Workers that catch CancelledError must re-raise after cleanup.
    """
    pending = [t for t in tasks if not t.done()]
    if cancel:
        for t in pending:
            t.cancel()
    results = await asyncio.gather(*tasks, return_exceptions=True)
    completed = 0
    cancelled = 0
    failed = 0
    for r in results:
        if isinstance(r, asyncio.CancelledError):
            cancelled += 1
        elif isinstance(r, BaseException):
            failed += 1
        else:
            completed += 1
    return {"completed": completed, "cancelled": cancelled, "failed": failed}


async def worker(name: str, work_s: float, cleanup: list[str]) -> str:
    """Simulated unit of work with cleanup on cancel."""
    try:
        await asyncio.sleep(work_s)
        return name
    except asyncio.CancelledError:
        cleanup.append(name)
        raise
