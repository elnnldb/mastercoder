from lab_15_02_latency_regression import regression


def test_regression():
    base = [8, 9, 10, 10, 10]
    good = [9, 9, 10, 11, 12]
    bad = [9, 10, 20, 25, 30]
    assert not regression(base, good)
    assert regression(base, bad)
