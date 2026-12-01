from lab_08_02_pyramid_counts import SuiteCounts, is_healthy, unit_ratio


def test_healthy():
    s = SuiteCounts(unit=80, integration=15, e2e=5)
    assert is_healthy(s)
    assert unit_ratio(s) == 0.8


def test_inverted():
    s = SuiteCounts(unit=10, integration=20, e2e=70)
    assert not is_healthy(s)
