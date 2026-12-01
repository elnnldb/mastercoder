from lab_11_02_shadow_compare import ShadowRunner


def test_shadow():
    s = ShadowRunner()
    assert s.compare(lambda: 1, lambda: 1) == 1
    assert s.compare(lambda: 1, lambda: 2) == 1
    assert s.mismatches == 1 and s.samples == 2
    assert s.mismatch_rate == 0.5
