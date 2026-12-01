from lab_12_02_rolling_zscore import RollingZ


def test_z():
    z = RollingZ(5)
    for v in [10, 10, 10, 10]:
        z.update(v)
    assert abs(z.update(10)) < 1
    assert z.update(30) > 3
