from lab_05_02_ttl_stampede import TtlSingleflight


def test_ttl_and_singleflight():
    t = {"n": 0}
    clock = {"now": 0.0}

    def loader() -> str:
        t["n"] += 1
        return "v"

    c: TtlSingleflight[str, str] = TtlSingleflight(10, clock=lambda: clock["now"])
    assert c.get_or_load("k", loader) == "v"
    assert c.get_or_load("k", loader) == "v"
    assert c.loads == 1
    clock["now"] = 11
    assert c.get_or_load("k", loader) == "v"
    assert c.loads == 2
