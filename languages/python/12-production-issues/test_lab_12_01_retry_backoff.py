import pytest
from lab_12_01_retry_backoff import retry

def test_retry_succeeds():
    state = {"n": 0}
    def fn():
        state["n"] += 1
        if state["n"] < 3:
            raise RuntimeError("no")
        return "ok"
    sleeps: list[float] = []
    assert retry(fn, attempts=3, sleep=sleeps.append) == "ok"
    assert len(sleeps) == 2

def test_retry_exhausts():
    with pytest.raises(RuntimeError):
        retry(lambda: (_ for _ in ()).throw(RuntimeError("x")), attempts=2, sleep=lambda _: None)
