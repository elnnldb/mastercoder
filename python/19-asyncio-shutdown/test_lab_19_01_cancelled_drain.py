import asyncio
import pytest
from lab_19_01_cancelled_drain import drain_tasks, worker


@pytest.mark.asyncio
async def test_drain_cancels_slow():
    cleanup: list[str] = []
    fast = asyncio.create_task(worker("fast", 0.01, cleanup))
    slow = asyncio.create_task(worker("slow", 2.0, cleanup))
    await asyncio.sleep(0.05)
    stats = await drain_tasks([fast, slow], cancel=True)
    assert stats["completed"] == 1
    assert stats["cancelled"] == 1
    assert cleanup == ["slow"]


@pytest.mark.asyncio
async def test_drain_without_cancel_waits():
    cleanup: list[str] = []
    t1 = asyncio.create_task(worker("a", 0.02, cleanup))
    t2 = asyncio.create_task(worker("b", 0.02, cleanup))
    stats = await drain_tasks([t1, t2], cancel=False)
    assert stats == {"completed": 2, "cancelled": 0, "failed": 0}
    assert cleanup == []
