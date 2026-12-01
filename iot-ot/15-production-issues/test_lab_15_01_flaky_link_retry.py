import pytest
from lab_15_01_flaky_link_retry import retry_link


def test_retry():
    n = {"i": 0}

    def flaky() -> str:
        n["i"] += 1
        if n["i"] < 3:
            raise RuntimeError("down")
        return "ok"

    assert retry_link(flaky) == "ok"
    with pytest.raises(RuntimeError):
        retry_link(lambda: (_ for _ in ()).throw(RuntimeError("x")), attempts=2)
