"""Lab 01-02 — In-process async queue worker

**WHY:** Producers and consumers meet at a queue — the skeleton of every messaging system.

**WORKED EXAMPLE:** push 3 jobs; worker drains them in order via asyncio.Queue.

**HARD MODE:** Wipe; add graceful cancel drain; teach why unbounded queues hide backpressure.
"""
from __future__ import annotations

import asyncio
from collections.abc import Awaitable, Callable
from typing import TypeVar

T = TypeVar("T")


async def run_worker(
    jobs: list[T],
    handler: Callable[[T], Awaitable[None]],
    *,
    maxsize: int = 0,
) -> list[T]:
    """Push jobs, drain with one worker; return processed order."""
    q: asyncio.Queue[T | None] = asyncio.Queue(maxsize=maxsize)
    processed: list[T] = []

    async def worker() -> None:
        while True:
            item = await q.get()
            try:
                if item is None:
                    return
                await handler(item)
                processed.append(item)
            finally:
                q.task_done()

    task = asyncio.create_task(worker())
    for job in jobs:
        await q.put(job)
    await q.put(None)
    await q.join()
    await task
    return processed
