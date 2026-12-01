import pytest
from lab_04_02_async_context import AsyncConnection, collect_lines

@pytest.mark.asyncio
async def test_connection_and_lines():
    async with AsyncConnection("db") as c:
        assert await c.ping() == "pong:db"
        assert c.open
    assert not c.open
    assert await collect_lines("a\n\nb\n") == ["a", "b"]
