import pytest
from lab_01_02_async_queue_worker import run_worker


@pytest.mark.asyncio
async def test_worker_order():
    seen: list[int] = []

    async def handle(x: int) -> None:
        seen.append(x)

    out = await run_worker([1, 2, 3], handle)
    assert out == [1, 2, 3]
    assert seen == [1, 2, 3]
