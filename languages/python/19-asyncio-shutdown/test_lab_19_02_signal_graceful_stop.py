import asyncio
import pytest
from lab_19_02_signal_graceful_stop import GracefulRunner


@pytest.mark.asyncio
async def test_request_stop_runs_shutdown():
    runner = GracefulRunner()
    marks: list[str] = []

    async def tick() -> None:
        marks.append("tick")
        if len(marks) >= 2:
            runner.request_stop()

    async def hook() -> None:
        marks.append("down")

    runner.on_shutdown(hook)
    n = await runner.run(tick)
    assert n == 2
    assert runner.started and runner.stopped
    assert runner.shutdown_ran == 1
    assert marks == ["tick", "tick", "down"]


@pytest.mark.asyncio
async def test_simulate_signal():
    runner = GracefulRunner()

    async def tick() -> None:
        runner.simulate_signal(15)

    n = await runner.run(tick)
    assert n == 1
    assert runner.stopped
