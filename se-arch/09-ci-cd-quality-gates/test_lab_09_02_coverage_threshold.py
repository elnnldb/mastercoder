from lab_09_02_coverage_threshold import coverage_pct, meets_threshold


def test_threshold():
    assert coverage_pct(82, 100) == 82.0
    assert meets_threshold(82, 100, 80)
    assert not meets_threshold(79, 100, 80)
