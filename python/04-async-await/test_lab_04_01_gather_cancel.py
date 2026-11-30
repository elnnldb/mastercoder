import asyncio
import pytest
from lab_04_01_gather_cancel import run_all, run_all_settle, flaky, cancel_sibling

@pytest.mark.asyncio
async def test_gather_and_settle():
    assert await run_all([flaky(True, "a"), flaky(True, "b")]) == ["a", "b"]
    settled = await run_all_settle([flaky(True, "a"), flaky(False)])
    assert settled[0] == "a"
    assert isinstance(settled[1], RuntimeError)

@pytest.mark.asyncio
async def test_cancel_sibling():
    result, cancelled = await cancel_sibling()
    assert result is None
    assert cancelled is True
