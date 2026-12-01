from lab_15_01_load_generator import run_load


def test_load():
    n = {"c": 0}

    def h() -> None:
        n["c"] += 1

    lats = run_load(10, h, clock=lambda: n["c"])  # crude but deterministic length
    assert len(lats) == 10
    assert n["c"] == 10
