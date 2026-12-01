"""Lab 04-01 — gather, TaskGroup, cancellation

**WHY:** Unhandled task cancellation and gather(return_exceptions=False)
turn one failure into opaque cascading cancels.

**WORKED EXAMPLE:** run_all succeeds; run_all_settle returns exceptions;
cancel_sibling cancels peer on first failure.

**HARD MODE:** Rebuild with TaskGroup; explain shield vs cancel scope.
"""
from __future__ import annotations
import asyncio
from typing import Any, Awaitable, Sequence


async def run_all(coros: Sequence[Awaitable[Any]]) -> list[Any]:
    return list(await asyncio.gather(*coros))


async def run_all_settle(coros: Sequence[Awaitable[Any]]) -> list[Any | BaseException]:
    return list(await asyncio.gather(*coros, return_exceptions=True))


async def flaky(ok: bool, value: str = "ok", delay: float = 0.01) -> str:
    await asyncio.sleep(delay)
    if not ok:
        raise RuntimeError("flaky failed")
    return value


async def cancel_sibling() -> tuple[str | None, bool]:
    """Start two tasks; first failure cancels the slow sibling."""
    results: list[str | None] = [None]
    cancelled = False

    async def boom() -> None:
        await asyncio.sleep(0.01)
        raise ValueError("boom")

    async def slow() -> None:
        nonlocal cancelled
        try:
            await asyncio.sleep(1.0)
            results[0] = "done"
        except asyncio.CancelledError:
            cancelled = True
            raise

    t1 = asyncio.create_task(boom())
    t2 = asyncio.create_task(slow())
    done, pending = await asyncio.wait({t1, t2}, return_when=asyncio.FIRST_EXCEPTION)
    for t in pending:
        t.cancel()
    await asyncio.gather(*pending, return_exceptions=True)
    await asyncio.gather(*done, return_exceptions=True)
    return results[0], cancelled
