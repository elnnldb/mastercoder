import pytest
from lab_01_01_future_callback import Future


def test_callback_and_result():
    f = Future()
    seen = []
    f.add_done_callback(lambda fut: seen.append(fut.result()))
    f.set_result("ok")
    assert seen == ["ok"]
    assert f.result() == "ok"


def test_late_callback_and_double_complete():
    f = Future()
    f.set_result(1)
    seen = []
    f.add_done_callback(lambda fut: seen.append(fut.result()))
    assert seen == [1]
    with pytest.raises(RuntimeError):
        f.set_result(2)
